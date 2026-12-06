//! Affectation dédiée aux composantes bitmap (BL-502).
//!
//! Contrairement au vectoriel (`crate::assign::assign_artwork`, classification
//! par boîte englobante inchangée), la classification ici se fait par
//! **épaisseur locale et allongement mesurés** sur la composante :
//!
//! - trait fin (épaisseur ≤ 0,9 mm) → **run axial** le long du squelette
//!   (jamais le long du périmètre) ;
//! - bande (épaisseur ≤ `satin_limit_mm` et (allongement ≥ 1,2 ou épaisseur
//!   ≤ 2,2 mm)) → **satin** : rails = les deux moitiés du contour extérieur
//!   pour une forme pleine, ou contour extérieur + plus grand trou pour un
//!   anneau, appariés par longueur d'arc ;
//! - surface → **remplissage** tatami orienté sur l'angle principal, trous
//!   soustraits.
//!
//! Ordre final : par couleur (ordre de première apparition), passes
//! satin → fill → contour. Le contour (run sur le contour extérieur simplifié,
//! une passe, uniquement pour les composantes remplies) ferme chaque couleur.
//! Le plus proche voisin + 2-opt existant s'applique à l'intérieur de chaque
//! passe, jamais entre passes.

use crate::assign::{Assignment, GeneratedArtwork};
use crate::bitmap::{BitmapArtwork, BitmapComponent, THIN_MAX_MM};
use crate::fill::UnderlayMode;
use crate::geometry::distance;
use crate::model::{Point, StitchObject};
use crate::polygon::{fill_polygon_with_holes, polygon_area};
use crate::presets::FabricProfile;
use crate::run::generate_run;
use crate::satin::generate_satin;
use crate::sequencing::order_objects;

/// Allongement minimal pour préférer le satin à un remplissage.
pub const SATIN_ELONGATION_MIN: f64 = 1.2;
/// Épaisseur sous laquelle une bande est toujours en satin (mm).
pub const SATIN_THICKNESS_MAX_MM: f64 = 2.2;
/// Pas des points de liaison et du contour final (mm).
pub const RUN_SPACING_MM: f64 = 2.0;
const SATIN_POINT_SPACING_MM: f64 = 0.40;
/// Largeur minimale d'une colonne satin (mm), alignée sur la règle T2.
const SATIN_MIN_WIDTH_MM: f64 = 0.8;

/// Passe d'impression d'une couleur : satin, puis remplissage, puis contour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Pass {
    Satin = 0,
    Fill = 1,
    Outline = 2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Classification {
    Run,
    Satin,
    Fill,
}

fn classify(component: &BitmapComponent, satin_limit_mm: f64) -> Classification {
    if component.thickness_mm <= THIN_MAX_MM {
        return Classification::Run;
    }
    if component.thickness_mm <= satin_limit_mm
        && (!component.holes.is_empty()
            || component.elongation >= SATIN_ELONGATION_MIN
            || component.thickness_mm <= SATIN_THICKNESS_MAX_MM)
    {
        return Classification::Satin;
    }
    Classification::Fill
}

fn rgb_hex(color: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", color[0], color[1], color[2])
}

fn clean_closed(points: &[Point]) -> Vec<Point> {
    let mut out: Vec<Point> = Vec::with_capacity(points.len());
    for point in points {
        if out
            .last()
            .map(|last| distance(*last, *point) < 1e-9)
            .unwrap_or(false)
        {
            continue;
        }
        out.push(*point);
    }
    if out.len() > 1 && distance(out[0], out[out.len() - 1]) < 1e-9 {
        out.pop();
    }
    out
}

fn polyline_length(points: &[Point]) -> f64 {
    points.windows(2).map(|w| distance(w[0], w[1])).sum()
}

/// Ré-échantillonne une polyligne à `count` points régulièrement espacés.
fn resample_polyline(points: &[Point], count: usize) -> Vec<Point> {
    let cleaned: Vec<Point> = {
        let mut out: Vec<Point> = Vec::with_capacity(points.len());
        for point in points {
            if out
                .last()
                .map(|last| distance(*last, *point) < 1e-9)
                .unwrap_or(false)
            {
                continue;
            }
            out.push(*point);
        }
        out
    };
    let count = count.max(2);
    if cleaned.len() < 2 {
        return cleaned;
    }
    let total = polyline_length(&cleaned);
    if total <= 1e-9 {
        return vec![cleaned[0]; count];
    }
    let mut cumulative = Vec::with_capacity(cleaned.len());
    cumulative.push(0.0);
    for i in 0..cleaned.len() - 1 {
        let last = *cumulative.last().unwrap();
        cumulative.push(last + distance(cleaned[i], cleaned[i + 1]));
    }
    let mut out = Vec::with_capacity(count);
    let mut segment = 0usize;
    for index in 0..count {
        let target = total * index as f64 / (count - 1) as f64;
        while segment + 2 < cumulative.len() && cumulative[segment + 1] < target {
            segment += 1;
        }
        let length = cumulative[segment + 1] - cumulative[segment];
        let t = if length <= 0.0 {
            0.0
        } else {
            ((target - cumulative[segment]) / length).clamp(0.0, 1.0)
        };
        out.push((
            cleaned[segment].0 + (cleaned[segment + 1].0 - cleaned[segment].0) * t,
            cleaned[segment].1 + (cleaned[segment + 1].1 - cleaned[segment].1) * t,
        ));
    }
    out
}

/// Deux moitiés du contour extérieur (diamètre approché), appariées par arc.
fn split_rails(outer: &[Point]) -> Option<(Vec<Point>, Vec<Point>, bool)> {
    let contour = clean_closed(outer);
    if contour.len() < 3 {
        return None;
    }
    // Ré-échantillonnage systématique : un contour simplifié à 4 sommets doit
    // tout de même produire deux rails réguliers.
    let count = contour.len().clamp(64, 240);
    let mut closed = contour.clone();
    if let Some(first) = contour.first().copied() {
        closed.push(first);
    }
    let mut sampled = resample_polyline(&closed, count);
    if sampled.len() > 1 && distance(sampled[0], sampled[sampled.len() - 1]) < 1e-9 {
        sampled.pop();
    }
    let n = sampled.len();
    if n < 8 {
        return None;
    }

    // Extrémités de l'axe principal : les deux points de contour de projection
    // minimale et maximale. Pour une bande, cela donne les deux bouts du ruban
    // (les moitiés se font face le long de la largeur).
    let mean = (
        sampled.iter().map(|p| p.0).sum::<f64>() / n as f64,
        sampled.iter().map(|p| p.1).sum::<f64>() / n as f64,
    );
    let (mut cxx, mut cyy, mut cxy) = (0.0, 0.0, 0.0);
    for point in &sampled {
        let dx = point.0 - mean.0;
        let dy = point.1 - mean.1;
        cxx += dx * dx;
        cyy += dy * dy;
        cxy += dx * dy;
    }
    let theta = 0.5 * (2.0 * cxy).atan2(cxx - cyy);
    let (dx, dy) = (theta.cos(), theta.sin());
    let mut i = 0usize;
    let mut j = 0usize;
    let mut min_projection = f64::INFINITY;
    let mut max_projection = f64::NEG_INFINITY;
    for (index, point) in sampled.iter().enumerate() {
        let projection = point.0 * dx + point.1 * dy;
        if projection < min_projection {
            min_projection = projection;
            i = index;
        }
        if projection > max_projection {
            max_projection = projection;
            j = index;
        }
    }
    if i == j {
        return None;
    }
    let walk = |from: usize, to: usize| -> Vec<Point> {
        let mut points = Vec::new();
        let mut index = from;
        loop {
            points.push(sampled[index]);
            if index == to {
                break;
            }
            index = (index + 1) % n;
            if points.len() > n {
                break;
            }
        }
        points
    };
    let first = walk(i, j);
    let mut second = walk(j, i);
    second.reverse();

    let samples = (((polyline_length(&first) + polyline_length(&second)) / 2.0)
        / SATIN_POINT_SPACING_MM)
        .ceil()
        .clamp(8.0, 512.0) as usize;
    let rail_a = resample_polyline(&first, samples);
    let rail_b = resample_polyline(&second, samples);
    Some((rail_a, rail_b, false))
}

/// Rails d'un anneau : contour extérieur + plus grand trou, appariés par arc.
fn ring_rails(outer: &[Point], hole: &[Point]) -> Option<(Vec<Point>, Vec<Point>, bool)> {
    let outer = clean_closed(outer);
    let mut hole = clean_closed(hole);
    if outer.len() < 8 || hole.len() < 8 {
        return None;
    }
    if (polygon_area(&outer) > 0.0) != (polygon_area(&hole) > 0.0) {
        hole.reverse();
    }
    let count = (((polyline_length(&outer) + polyline_length(&hole)) / 2.0)
        / SATIN_POINT_SPACING_MM)
        .ceil()
        .clamp(16.0, 512.0) as usize;
    let outer = resample_polyline(&outer, count);
    let mut hole = resample_polyline(&hole, count);

    // Aligne le départ du trou sur le point du contour extérieur le plus proche.
    let mut best = 0usize;
    let mut best_distance = f64::INFINITY;
    for (index, point) in hole.iter().enumerate() {
        let d = distance(*point, outer[0]);
        if d < best_distance {
            best_distance = d;
            best = index;
        }
    }
    hole.rotate_left(best);
    Some((outer, hole, true))
}

/// Retire les extrémités où la colonne est plus étroite que 0,8 mm.
fn trim_rails(rail_a: &[Point], rail_b: &[Point]) -> Option<(Vec<Point>, Vec<Point>)> {
    let widths: Vec<f64> = rail_a
        .iter()
        .zip(rail_b.iter())
        .map(|(a, b)| distance(*a, *b))
        .collect();
    let first = widths.iter().position(|w| *w >= SATIN_MIN_WIDTH_MM)?;
    let last = widths.iter().rposition(|w| *w >= SATIN_MIN_WIDTH_MM)?;
    if last <= first + 1 {
        return None;
    }
    Some((rail_a[first..=last].to_vec(), rail_b[first..=last].to_vec()))
}

/// Ligne axiale de repli quand le squelette n'a produit aucune branche.
fn axis_fallback(outer: &[Point]) -> Vec<Point> {
    let contour = clean_closed(outer);
    if contour.len() < 2 {
        return Vec::new();
    }
    let count = contour.len() as f64;
    let centroid = (
        contour.iter().map(|p| p.0).sum::<f64>() / count,
        contour.iter().map(|p| p.1).sum::<f64>() / count,
    );
    let angle = {
        let mut cxx = 0.0;
        let mut cyy = 0.0;
        let mut cxy = 0.0;
        for point in &contour {
            let dx = point.0 - centroid.0;
            let dy = point.1 - centroid.1;
            cxx += dx * dx;
            cyy += dy * dy;
            cxy += dx * dy;
        }
        0.5 * (2.0 * cxy).atan2(cxx - cyy)
    };
    let (dx, dy) = (angle.cos(), angle.sin());
    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;
    for point in &contour {
        let projection = (point.0 - centroid.0) * dx + (point.1 - centroid.1) * dy;
        min = min.min(projection);
        max = max.max(projection);
    }
    vec![
        (centroid.0 + dx * min, centroid.1 + dy * min),
        (centroid.0 + dx * max, centroid.1 + dy * max),
    ]
}

fn largest_hole(component: &BitmapComponent) -> Option<&Vec<Point>> {
    component.holes.iter().max_by(|a, b| {
        polygon_area(a)
            .abs()
            .partial_cmp(&polygon_area(b).abs())
            .unwrap_or(std::cmp::Ordering::Equal)
    })
}

/// Génère les objets d'une composante et met à jour l'aire remplie.
fn assign_component(
    component: &BitmapComponent,
    color_index: u32,
    fabric: &FabricProfile,
    satin_limit_mm: f64,
    warnings: &mut Vec<String>,
    filled_area: &mut f64,
) -> (Classification, Vec<StitchObject>) {
    let mut objects = Vec::new();
    let classification = classify(component, satin_limit_mm);
    match classification {
        Classification::Run => {
            // Axe médian : plus stable que le maillage d'un amincissement sur
            // les traits courbes, il est obtenu en appariant les deux moitiés
            // du contour puis en prenant leurs milieux. Le squelette Zhang-Suen
            // reste le repli quand l'appariement échoue.
            let mut paths: Vec<Vec<Point>> = Vec::new();
            if let Some((rail_a, rail_b, _)) = split_rails(&component.outer) {
                let mut middle: Vec<Point> = rail_a
                    .iter()
                    .zip(rail_b.iter())
                    .map(|(a, b)| ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0))
                    .collect();
                // Les rails partagent leurs extrémités : on retire un demi-mm à
                // chaque bout pour que le run ne démarre pas sur le contour.
                if middle.len() > 4 {
                    let first = middle[0];
                    let last = middle[middle.len() - 1];
                    let trimmed: Vec<Point> = middle
                        .iter()
                        .copied()
                        .filter(|point| {
                            distance(*point, first) > 0.5 && distance(*point, last) > 0.5
                        })
                        .collect();
                    if trimmed.len() >= 2 {
                        middle = trimmed;
                    }
                }
                if polyline_length(&middle) >= 1.0 {
                    paths.push(middle);
                }
            }
            if paths.is_empty() {
                paths = component.skeleton.clone();
            }
            if paths.is_empty() {
                let fallback = axis_fallback(&component.outer);
                if fallback.len() >= 2 {
                    warnings.push(format!(
                        "Trait fin de {:.2} mm sans squelette exploitable : axe principal utilisé.",
                        component.thickness_mm
                    ));
                    paths.push(fallback);
                }
            }
            // Un seul objet par composante : les fragments du squelette sont
            // reliés par un saut déclaré, jamais par un trait hors du motif.
            let mut stitches: Vec<crate::model::Stitch> = Vec::new();
            for path in &paths {
                match generate_run(path, RUN_SPACING_MM, color_index) {
                    Ok(run) if !run.is_empty() => {
                        if let (Some(last), Some(first)) = (stitches.last(), run.first()) {
                            let gap = distance((last.x, last.y), (first.x, first.y));
                            if gap > 0.5 {
                                stitches.push(crate::model::Stitch {
                                    x: first.x,
                                    y: first.y,
                                    length: gap,
                                    jump: gap,
                                    stitch_type: crate::model::StitchType::Jump,
                                    color_index,
                                    ..crate::model::Stitch::default()
                                });
                            }
                        }
                        stitches.extend(run);
                    }
                    Ok(_) => {}
                    Err(err) => warnings.push(format!("Run de trait fin ignoré : {err}")),
                }
            }
            if !stitches.is_empty() {
                objects.push(StitchObject::new(stitches, color_index, "run-composante"));
            }
            if objects.is_empty() {
                warnings.push(
                    "Trait fin sans axe exploitable : composante ignorée (aucun point de run sur le périmètre)."
                        .to_string(),
                );
            }
        }
        Classification::Satin => {
            let rails = largest_hole(component)
                .and_then(|hole| ring_rails(&component.outer, hole))
                .or_else(|| split_rails(&component.outer));
            let produced = rails
                .and_then(|(rail_a, rail_b, _)| trim_rails(&rail_a, &rail_b))
                .map(|(rail_a, rail_b)| {
                    generate_satin(
                        &rail_a,
                        &rail_b,
                        Some(component.thickness_mm),
                        SATIN_POINT_SPACING_MM,
                        color_index,
                    )
                });
            match produced {
                Some(Ok(stitches)) if !stitches.is_empty() => {
                    objects.push(StitchObject::new(stitches, color_index, "satin-composante"));
                }
                Some(Ok(_)) => warnings.push(
                    "Colonne satin vide : rails trop courts, composante ignorée.".to_string(),
                ),
                Some(Err(err)) => warnings.push(format!("Colonne satin impossible : {err}")),
                None => warnings.push(
                    "Rails satin introuvables : composante ignorée (contour trop court ou colonne < 0,8 mm)."
                        .to_string(),
                ),
            }
        }
        Classification::Fill => {
            let underlay = UnderlayMode::from_str(fabric.underlay);
            match fill_polygon_with_holes(
                &component.outer,
                &component.holes,
                component.angle_deg,
                fabric.fill_spacing_mm,
                fabric.fill_stitch_length_mm,
                color_index,
                underlay,
            ) {
                Ok(stitches) if !stitches.is_empty() => {
                    *filled_area += component.area_mm2;
                    objects.push(StitchObject::new(stitches, color_index, "fill-composante"));
                }
                Ok(_) => {
                    warnings.push("Remplissage vide : composante ignorée.".to_string());
                    return (classification, objects);
                }
                Err(err) => {
                    warnings.push(format!("Remplissage impossible : {err}"));
                    return (classification, objects);
                }
            }
            // Contour final : une passe run sur le contour extérieur simplifié.
            let mut closed = clean_closed(&component.outer);
            if let Some(first) = closed.first().copied() {
                closed.push(first);
            }
            match generate_run(&closed, RUN_SPACING_MM, color_index) {
                Ok(stitches) if !stitches.is_empty() => {
                    objects.push(StitchObject::new(
                        stitches,
                        color_index,
                        "contour-composante",
                    ));
                }
                Ok(_) => {}
                Err(err) => warnings.push(format!("Contour ignoré : {err}")),
            }
        }
    }
    (classification, objects)
}

fn reason_for(
    classification: Classification,
    component: &BitmapComponent,
    has_hole: bool,
) -> String {
    match classification {
        Classification::Run => format!(
            "Trait fin de {:.2} mm d'épaisseur : point de liaison sur l'axe médian (squelette).",
            component.thickness_mm
        ),
        Classification::Satin => {
            if has_hole {
                format!(
                    "Anneau de {:.2} mm d'épaisseur (allongement {:.1}) : satin entre contour et trou.",
                    component.thickness_mm, component.elongation
                )
            } else {
                format!(
                    "Bande de {:.2} mm d'épaisseur (allongement {:.1}) : satin le long du contour.",
                    component.thickness_mm, component.elongation
                )
            }
        }
        Classification::Fill => format!(
            "Surface de {:.2} mm d'épaisseur (allongement {:.1}) : remplissage tatami à {:.0}°, trous soustraits.",
            component.thickness_mm, component.elongation, component.angle_deg
        ),
    }
}

/// Génère les objets de points d'un artwork bitmap déjà segmenté.
pub fn assign_bitmap(
    artwork: &BitmapArtwork,
    fabric: &FabricProfile,
    warnings: &mut Vec<String>,
    satin_limit_mm: f64,
) -> GeneratedArtwork {
    let satin_limit_mm = satin_limit_mm.clamp(3.0, 12.0);
    let mut objects_by_group: Vec<(u32, Pass, Vec<StitchObject>)> = Vec::new();
    let mut assignment = Vec::new();
    let mut color_order: Vec<String> = Vec::new();
    let mut color_indexes: Vec<(String, u32)> = Vec::new();
    let mut area_mm2 = 0.0f64;

    for (index, component) in artwork.components.iter().enumerate() {
        let key = rgb_hex(component.color);
        let color_index = match color_indexes.iter().find(|(k, _)| *k == key) {
            Some((_, idx)) => *idx,
            None => {
                let idx = color_indexes.len() as u32;
                color_indexes.push((key.clone(), idx));
                color_order.push(key.clone());
                idx
            }
        };

        let (classification, produced) = assign_component(
            component,
            color_index,
            fabric,
            satin_limit_mm,
            warnings,
            &mut area_mm2,
        );
        if produced.is_empty() {
            continue;
        }

        let pass = match classification {
            Classification::Satin => Pass::Satin,
            Classification::Fill => Pass::Fill,
            Classification::Run => Pass::Satin,
        };
        for object in produced {
            let is_outline = object.name.contains("contour");
            let group_pass = if is_outline { Pass::Outline } else { pass };
            match objects_by_group
                .iter_mut()
                .find(|(color, existing, _)| *color == color_index && *existing == group_pass)
            {
                Some((_, _, list)) => list.push(object),
                None => objects_by_group.push((color_index, group_pass, vec![object])),
            }
        }

        assignment.push(Assignment {
            element: format!("composante-{}", index + 1),
            stitch_type: match classification {
                Classification::Run => "run",
                Classification::Satin => "satin",
                Classification::Fill => "fill",
            }
            .to_string(),
            color_index,
            color: key,
            reason: reason_for(
                classification,
                component,
                classification == Classification::Satin && largest_hole(component).is_some(),
            ),
        });
    }

    // Couleur (ordre de première apparition), puis passe satin → fill → contour.
    objects_by_group.sort_by(|a, b| {
        let order_a = color_order
            .iter()
            .position(|key| color_indexes.iter().any(|(k, idx)| k == key && *idx == a.0))
            .unwrap_or(usize::MAX);
        let order_b = color_order
            .iter()
            .position(|key| color_indexes.iter().any(|(k, idx)| k == key && *idx == b.0))
            .unwrap_or(usize::MAX);
        order_a.cmp(&order_b).then_with(|| a.1.cmp(&b.1))
    });

    let mut ordered_objects: Vec<StitchObject> = Vec::new();
    for (_, _, group) in objects_by_group {
        ordered_objects.extend(order_objects(&group, true));
    }

    GeneratedArtwork {
        objects: ordered_objects,
        assignment,
        warnings: warnings.to_vec(),
        area_mm2,
    }
}

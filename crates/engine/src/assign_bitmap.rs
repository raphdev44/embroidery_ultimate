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
use crate::bitmap::{
    BitmapArtwork, BitmapComponent, DigitizeMode, MIXED_THIN_FRACTION, THIN_MAX_MM,
};
use crate::fill::UnderlayMode;
use crate::geometry::distance;
use crate::model::{Point, Stitch, StitchObject, StitchType};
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
    /// Forme mixte (bande + masse) : tronçons de squelette classés par
    /// épaisseur locale, sans remplissage de l'emprise globale.
    Segments,
}

/// Décide le traitement d'une composante.
///
/// - `lines` : jamais de fill global ; tronçons run/satin le long du
///   squelette, l'épaisseur locale bornant la largeur du satin.
/// - `zones` : trait fin → run, bande/anneau → satin, forme épaisse
///   **mixte** (allongée, avec au moins 25 % de pixels fins) → tronçons,
///   masse compacte ou homogène → fill.
fn classify(
    component: &BitmapComponent,
    satin_limit_mm: f64,
    mode: DigitizeMode,
) -> Classification {
    if mode == DigitizeMode::Lines {
        return if component.thickness_mm <= THIN_MAX_MM {
            Classification::Run
        } else {
            Classification::Segments
        };
    }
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
    if component.thickness_mm > satin_limit_mm
        && component.elongation >= SATIN_ELONGATION_MIN
        && component.thin_fraction >= MIXED_THIN_FRACTION
        && !component.skeleton.is_empty()
    {
        return Classification::Segments;
    }
    Classification::Fill
}

fn rgb_hex(color: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", color[0], color[1], color[2])
}

pub(crate) fn clean_closed(points: &[Point]) -> Vec<Point> {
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

pub(crate) fn polyline_length(points: &[Point]) -> f64 {
    points.windows(2).map(|w| distance(w[0], w[1])).sum()
}

/// Ré-échantillonne une polyligne à `count` points régulièrement espacés.
pub(crate) fn resample_polyline(points: &[Point], count: usize) -> Vec<Point> {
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
pub(crate) fn split_rails(outer: &[Point]) -> Option<(Vec<Point>, Vec<Point>, bool)> {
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
    let mut min_projection = f64::INFINITY;
    let mut max_projection = f64::NEG_INFINITY;
    for point in &sampled {
        let projection = point.0 * dx + point.1 * dy;
        min_projection = min_projection.min(projection);
        max_projection = max_projection.max(projection);
    }
    // Un bout droit a plusieurs sommets à la même projection (les deux coins
    // d'un rectangle). Choisir un seul coin couperait le ruban en diagonale et
    // produirait des rails très écartés aux extrémités : on prend le milieu du
    // segment d'extrémité.
    let epsilon = ((max_projection - min_projection) * 0.002).max(0.02);
    let mean_at = |limit: f64, maximum: bool| -> Option<usize> {
        let points: Vec<Point> = sampled
            .iter()
            .copied()
            .filter(|point| {
                let projection = point.0 * dx + point.1 * dy;
                if maximum {
                    projection >= limit - epsilon
                } else {
                    projection <= limit + epsilon
                }
            })
            .collect();
        if points.is_empty() {
            return None;
        }
        let center = (
            points.iter().map(|point| point.0).sum::<f64>() / points.len() as f64,
            points.iter().map(|point| point.1).sum::<f64>() / points.len() as f64,
        );
        sampled
            .iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| {
                distance(**a, center)
                    .partial_cmp(&distance(**b, center))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|(index, _)| index)
    };
    let Some(i) = mean_at(min_projection, false) else {
        return None;
    };
    let Some(j) = mean_at(max_projection, true) else {
        return None;
    };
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
pub(crate) fn ring_rails(
    outer: &[Point],
    hole: &[Point],
) -> Option<(Vec<Point>, Vec<Point>, bool)> {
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
    // Ferme explicitement les deux contours avant ré-échantillonnage : sans
    // l'arête de fermeture, les deux périmètres ne sont pas parcourus sur la
    // même fraction et les points ne se font plus face.
    let mut outer_closed = outer.clone();
    outer_closed.push(outer[0]);
    let mut hole_closed = hole.clone();
    hole_closed.push(hole[0]);
    let mut outer = resample_polyline(&outer_closed, count + 1);
    let mut hole = resample_polyline(&hole_closed, count + 1);
    outer.pop();
    hole.pop();

    // Aligne le trou sur le contour extérieur en cherchant l'offset d'indice
    // qui minimise la largeur moyenne : un décalage d'index est une rotation
    // angulaire constante, et la paire radiale est la plus étroite. Sans cette
    // recherche, un anneau peut être apparié en biais et produire des segments
    // satin en travers du trou.
    let mut best_offset = 0usize;
    let mut best_score = f64::INFINITY;
    for offset in 0..count {
        let score: f64 = (0..count)
            .map(|index| distance(outer[index], hole[(index + offset) % count]))
            .sum();
        if score < best_score {
            best_score = score;
            best_offset = offset;
        }
    }
    hole.rotate_left(best_offset);
    Some((outer, hole, true))
}

/// Retire les extrémités où la colonne est plus étroite que 0,8 mm.
pub(crate) fn trim_rails(rail_a: &[Point], rail_b: &[Point]) -> Option<(Vec<Point>, Vec<Point>)> {
    let widths: Vec<f64> = rail_a
        .iter()
        .zip(rail_b.iter())
        .map(|(a, b)| distance(*a, *b))
        .collect();
    let first = widths.iter().position(|w| *w >= SATIN_MIN_WIDTH_MM)?;
    let last = widths.iter().rposition(|w| *w >= SATIN_MIN_WIDTH_MM)?;
    if last < first + 1 {
        return None;
    }
    Some((rail_a[first..=last].to_vec(), rail_b[first..=last].to_vec()))
}

/// Retire un demi-millimètre aux deux extrémités d'un axe : les extrémités
/// du squelette touchent parfois le bord de la forme, et un run ne doit pas
/// démarrer sur le périmètre.
fn trim_axis_ends(points: &[Point], margin_mm: f64) -> Vec<Point> {
    let Some(first) = points.first().copied() else {
        return Vec::new();
    };
    let last = *points.last().expect("au moins un point");
    let trimmed: Vec<Point> = points
        .iter()
        .copied()
        .filter(|point| distance(*point, first) > margin_mm && distance(*point, last) > margin_mm)
        .collect();
    if trimmed.len() >= 2 {
        trimmed
    } else {
        points.to_vec()
    }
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

pub(crate) fn largest_hole(component: &BitmapComponent) -> Option<&Vec<Point>> {
    component.holes.iter().max_by(|a, b| {
        polygon_area(a)
            .abs()
            .partial_cmp(&polygon_area(b).abs())
            .unwrap_or(std::cmp::Ordering::Equal)
    })
}

/// Lisse l'épaisseur locale le long du squelette (moyenne glissante ±2 points).
fn smooth_thickness(values: &[f64]) -> Vec<f64> {
    if values.len() < 3 {
        return values.to_vec();
    }
    let mut out = vec![0.0; values.len()];
    for (index, slot) in out.iter_mut().enumerate() {
        let low = index.saturating_sub(2);
        let high = (index + 2).min(values.len() - 1);
        let sum: f64 = values[low..=high].iter().sum();
        *slot = sum / (high - low + 1) as f64;
    }
    out
}

/// Ré-échantillonne une polyligne à `step` mm en interpolant la mesure
/// (épaisseur) portée par ses sommets.
fn resample_measured_path(points: &[Point], values: &[f64], step: f64) -> (Vec<Point>, Vec<f64>) {
    let count = points.len().min(values.len());
    if count < 2 || step <= 0.0 {
        return (points[..count].to_vec(), values[..count].to_vec());
    }
    let points = &points[..count];
    let values = &values[..count];
    let total = polyline_length(points);
    if total <= 1e-9 {
        return (points.to_vec(), values.to_vec());
    }
    let mut cumulative = vec![0.0; points.len()];
    for index in 1..points.len() {
        cumulative[index] = cumulative[index - 1] + distance(points[index - 1], points[index]);
    }
    let samples = (total / step).ceil().max(1.0) as usize;
    let mut out_points = Vec::with_capacity(samples + 1);
    let mut out_values = Vec::with_capacity(samples + 1);
    let mut segment = 0usize;
    for index in 0..=samples {
        let target = total * index as f64 / samples as f64;
        while segment + 2 < cumulative.len() && cumulative[segment + 1] < target {
            segment += 1;
        }
        let length = cumulative[segment + 1] - cumulative[segment];
        let t = if length <= 0.0 {
            0.0
        } else {
            ((target - cumulative[segment]) / length).clamp(0.0, 1.0)
        };
        let a = points[segment];
        let b = points[segment + 1];
        out_points.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
        out_values.push(values[segment] + (values[segment + 1] - values[segment]) * t);
    }
    (out_points, out_values)
}

fn push_thickness_segment(
    segments: &mut Vec<(Vec<Point>, Vec<f64>)>,
    path: &[Point],
    thickness: &[f64],
    start: usize,
    end: usize,
) {
    if end <= start + 1 {
        return;
    }
    let points = path[start..end].to_vec();
    if polyline_length(&points) < 0.5 {
        return;
    }
    segments.push((points, thickness[start..end].to_vec()));
}

/// Découpe une branche de squelette en tronçons d'épaisseur homogène.
///
/// La classe est binaire : trait fin (≤ 0,9 mm) ou satin. L'épaisseur est
/// lissée par une fenêtre glissante de 5 points pour absorber les oscillations
/// de la transformée de distance ; un changement de classe ouvre un tronçon.
fn split_thickness_segments(path: &[Point], thickness: &[f64]) -> Vec<(Vec<Point>, Vec<f64>)> {
    // Ré-échantillonnage régulier à 0,4 mm : le profil d'épaisseur lu au pixel
    // du squelette est conservé, les changements de classe deviennent des
    // tronçons exploitables même sur un long tronc droit.
    let (resampled_path, resampled_thickness) = resample_measured_path(path, thickness, 0.4);
    let path = resampled_path.as_slice();
    let thickness = resampled_thickness.as_slice();
    let count = path.len().min(thickness.len());
    if count < 2 {
        return Vec::new();
    }
    let smoothed = smooth_thickness(&thickness[..count]);
    let mut segments = Vec::new();
    let mut start = 0usize;
    let mut thin = smoothed[0] <= THIN_MAX_MM;
    for index in 1..count {
        let is_thin = smoothed[index] <= THIN_MAX_MM;
        // Un virage très fermé (épine de squelette, fourche repliée) rompt le
        // tronçon : sans cela les rails satin se croisent et un segment peut
        // traverser toute la forme.
        let mut sharp_turn = false;
        if index + 1 < count {
            let (ax, ay) = (
                path[index].0 - path[index - 1].0,
                path[index].1 - path[index - 1].1,
            );
            let (bx, by) = (
                path[index + 1].0 - path[index].0,
                path[index + 1].1 - path[index].1,
            );
            let (na, nb) = (ax.hypot(ay), bx.hypot(by));
            if na > 1e-9 && nb > 1e-9 {
                let cosine = ((ax * bx + ay * by) / (na * nb)).clamp(-1.0, 1.0);
                sharp_turn = cosine.acos().to_degrees() > 80.0;
            }
        }
        if is_thin != thin || sharp_turn {
            push_thickness_segment(&mut segments, &path[..count], &smoothed, start, index);
            start = index;
            thin = is_thin;
        }
    }
    push_thickness_segment(&mut segments, &path[..count], &smoothed, start, count);
    segments
}

/// Rails satin d'un tronçon = décalage du squelette de ± épaisseur locale / 2,
/// borné à [0,4 ; satin_limit / 2] : la largeur ne dépasse jamais la limite
/// satin, et aucun rail ne provient de la boîte englobante.
pub(crate) fn skeleton_rails(
    points: &[Point],
    thickness: &[f64],
    satin_limit_mm: f64,
) -> Option<(Vec<Point>, Vec<Point>)> {
    if points.len() < 2 || points.len() != thickness.len() {
        return None;
    }
    let mut rail_a = Vec::with_capacity(points.len());
    let mut rail_b = Vec::with_capacity(points.len());
    for (index, point) in points.iter().enumerate() {
        let previous = points[index.saturating_sub(1)];
        let next = points[(index + 1).min(points.len() - 1)];
        // Lisse localement la direction (moyenne des voisins) : le squelette
        // au pas du pixel alterne les diagonales et ferait osciller la normale.
        let before = points[index.saturating_sub(2)];
        let after = points[(index + 2).min(points.len() - 1)];
        let smooth_previous = ((previous.0 + before.0) / 2.0, (previous.1 + before.1) / 2.0);
        let smooth_next = ((next.0 + after.0) / 2.0, (next.1 + after.1) / 2.0);
        let (dx, dy) = (
            smooth_next.0 - smooth_previous.0,
            smooth_next.1 - smooth_previous.1,
        );
        let norm = dx.hypot(dy);
        if norm <= 1e-9 {
            continue;
        }
        let (nx, ny) = (-dy / norm, dx / norm);
        let half = (thickness[index] / 2.0).clamp(0.4, satin_limit_mm / 2.0);
        rail_a.push((point.0 + nx * half, point.1 + ny * half));
        rail_b.push((point.0 - nx * half, point.1 - ny * half));
    }
    if rail_a.len() < 2 {
        None
    } else {
        Some((rail_a, rail_b))
    }
}

/// Génère les tronçons d'une forme mixte ou d'un réseau de traits.
fn assign_segments(
    component: &BitmapComponent,
    color_index: u32,
    satin_limit_mm: f64,
    warnings: &mut Vec<String>,
) -> Vec<StitchObject> {
    let mut run_stitches: Vec<Stitch> = Vec::new();
    let mut satin_objects: Vec<StitchObject> = Vec::new();
    let mut thick_warned = false;

    for (path, thickness) in component
        .skeleton
        .iter()
        .zip(component.skeleton_thickness.iter())
    {
        for (segment, segment_thickness) in split_thickness_segments(path, thickness) {
            let mean =
                segment_thickness.iter().sum::<f64>() / segment_thickness.len().max(1) as f64;
            if mean <= THIN_MAX_MM {
                match generate_run(&segment, RUN_SPACING_MM, color_index) {
                    Ok(run) if !run.is_empty() => {
                        if let (Some(last), Some(first)) = (run_stitches.last(), run.first()) {
                            let gap = distance((last.x, last.y), (first.x, first.y));
                            if gap > 0.5 {
                                run_stitches.push(Stitch {
                                    x: first.x,
                                    y: first.y,
                                    length: gap,
                                    jump: gap,
                                    stitch_type: crate::model::StitchType::Jump,
                                    color_index,
                                    ..Stitch::default()
                                });
                            }
                        }
                        run_stitches.extend(run);
                    }
                    Ok(_) => {}
                    Err(err) => warnings.push(format!("Run de tronçon ignoré : {err}")),
                }
                continue;
            }

            let peak = segment_thickness
                .iter()
                .fold(0.0f64, |accumulator, value| accumulator.max(*value));
            if peak > satin_limit_mm + 1e-6 && !thick_warned {
                warnings.push(format!(
                    "Zone locale de {peak:.1} mm supérieure à la limite satin ({satin_limit_mm:.1} mm) : satin borné, pas de remplissage local en v3."
                ));
                thick_warned = true;
            }
            let Some((rail_a, rail_b)) =
                skeleton_rails(&segment, &segment_thickness, satin_limit_mm)
            else {
                continue;
            };
            let Some((rail_a, rail_b)) = trim_rails(&rail_a, &rail_b) else {
                continue;
            };
            let width = mean.clamp(SATIN_MIN_WIDTH_MM, satin_limit_mm);
            match generate_satin(
                &rail_a,
                &rail_b,
                Some(width),
                SATIN_POINT_SPACING_MM,
                color_index,
            ) {
                Ok(stitches) if !stitches.is_empty() => {
                    satin_objects.push(StitchObject::new(stitches, color_index, "satin-troncon"))
                }
                Ok(_) => {}
                Err(err) => warnings.push(format!("Satin de tronçon impossible : {err}")),
            }
        }
    }

    let mut objects = Vec::new();
    if !run_stitches.is_empty() {
        objects.push(StitchObject::new(run_stitches, color_index, "run-troncon"));
    }
    objects.extend(satin_objects);
    objects
}

/// Génère les objets d'une composante et met à jour l'aire remplie.
fn assign_component(
    component: &BitmapComponent,
    color_index: u32,
    fabric: &FabricProfile,
    satin_limit_mm: f64,
    mode: DigitizeMode,
    warnings: &mut Vec<String>,
    filled_area: &mut f64,
) -> (Classification, Vec<StitchObject>) {
    let mut objects = Vec::new();
    let classification = classify(component, satin_limit_mm, mode);
    match classification {
        Classification::Run => {
            // Axe médian : le milieu des deux moitiés de contour appariées est
            // plus stable qu'un amincissement sur une bande de quelques pixels
            // (le run reste strictement intérieur, jamais sur le périmètre).
            // Le squelette Zhang-Suen sert de repli et aux tronçons en mode
            // lignes.
            let mut paths: Vec<Vec<Point>> = Vec::new();
            if let Some((rail_a, rail_b, _)) = split_rails(&component.outer) {
                let mut middle: Vec<Point> = rail_a
                    .iter()
                    .zip(rail_b.iter())
                    .map(|(a, b)| ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0))
                    .collect();
                // Les rails partagent leurs extrémités : on retire un
                // demi-mm à chaque bout pour ne pas démarrer sur le contour.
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
                let axis_owned = trim_axis_ends(path, 0.5);
                match generate_run(&axis_owned, RUN_SPACING_MM, color_index) {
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
        Classification::Segments => {
            let mut produced = assign_segments(component, color_index, satin_limit_mm, warnings);
            if produced.is_empty() {
                // Squelette dégénéré (masse compacte : un carré plein n'a pas
                // d'axe médian exploitable). Repli borné sur l'axe principal,
                // jamais un fill de toute l'emprise en mode lignes.
                let axis = axis_fallback(&component.outer);
                if axis.len() >= 2 {
                    let thickness = vec![component.thickness_mm; axis.len()];
                    if let Some((rail_a, rail_b)) =
                        skeleton_rails(&axis, &thickness, satin_limit_mm)
                            .and_then(|(a, b)| trim_rails(&a, &b))
                    {
                        let width = component
                            .thickness_mm
                            .clamp(SATIN_MIN_WIDTH_MM, satin_limit_mm);
                        if let Ok(stitches) = generate_satin(
                            &rail_a,
                            &rail_b,
                            Some(width),
                            SATIN_POINT_SPACING_MM,
                            color_index,
                        ) {
                            if !stitches.is_empty() {
                                produced.push(StitchObject::new(
                                    stitches,
                                    color_index,
                                    "satin-repli",
                                ));
                            }
                        }
                    }
                }
                warnings.push(
                    "Aucun tronçon de squelette exploitable : satin borné sur l'axe principal (repli, aucun fill de l'emprise globale)."
                        .to_string(),
                );
            }
            objects.extend(produced);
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
        Classification::Segments => format!(
            "Forme mixte de {:.2} mm au plus (allongement {:.1}, {:.0} % de pixels fins) : tronçons de squelette classés run/satin par épaisseur locale.",
            component.thickness_mm,
            component.elongation,
            component.thin_fraction * 100.0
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
            artwork.digitize_mode,
            warnings,
            &mut area_mm2,
        );
        if produced.is_empty() {
            continue;
        }

        for object in produced {
            // L'ordre est porté par le nom de l'objet : contour -> outline,
            // remplissage -> fill, tout le reste (satin et run) en premier.
            let group_pass = if object.name.contains("contour") {
                Pass::Outline
            } else if object.name.contains("fill") {
                Pass::Fill
            } else {
                Pass::Satin
            };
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
                Classification::Satin | Classification::Segments => "satin",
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

/// Vérifie l'invariant dur de génération bitmap, après assemblage.
///
/// Règles :
/// - tout segment consécutif hors saut/coupe mesure au plus
///   `max_stitch_mm + 0,5` ;
/// - tout segment satin mesure au plus `satin_limit_mm + compensation + 1,0`.
///
/// Réparation : seuls les segments consécutifs de même type run/fill trop
/// longs sont découpés en sous-points (aucune règle qualité n'est assouplie).
/// Si une violation subsiste (typiquement un satin plus large que la limite),
/// la génération échoue avec un message français chiffré.
pub fn enforce_stitch_invariant(
    stitches: &mut Vec<Stitch>,
    max_stitch_mm: f64,
    satin_limit_mm: f64,
) -> Result<usize, String> {
    if stitches.len() < 2 {
        return Ok(0);
    }
    let max_plain = max_stitch_mm + 0.5;
    let original = std::mem::take(stitches);
    let mut output: Vec<Stitch> = Vec::with_capacity(original.len());
    output.push(original[0].clone());
    let mut repaired = 0usize;
    for next in original.iter().skip(1) {
        let previous = output.last().expect("au moins un point").clone();
        let gap = distance((previous.x, previous.y), (next.x, next.y));
        let plain = previous.color_index == next.color_index
            && !matches!(previous.stitch_type, StitchType::Jump | StitchType::Trim)
            && !matches!(next.stitch_type, StitchType::Jump | StitchType::Trim);
        let splittable = plain
            && gap > max_plain
            && previous.stitch_type == next.stitch_type
            && matches!(previous.stitch_type, StitchType::Run | StitchType::Fill);
        if splittable {
            let count = (gap / max_stitch_mm).ceil() as usize;
            for step in 1..count {
                let t = step as f64 / count as f64;
                let mut inserted = previous.clone();
                inserted.x = previous.x + (next.x - previous.x) * t;
                inserted.y = previous.y + (next.y - previous.y) * t;
                inserted.length = gap / count as f64;
                output.push(inserted);
                repaired += 1;
            }
        }
        output.push(next.clone());
    }
    *stitches = output;

    let mut faulty = 0usize;
    let mut satin_faulty = 0usize;
    let mut max_measured = 0.0f64;
    for pair in stitches.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        // Un changement de couleur est un arrêt machine : ce n'est pas un
        // segment de couture continu.
        if a.color_index != b.color_index
            || matches!(a.stitch_type, StitchType::Jump | StitchType::Trim)
            || matches!(b.stitch_type, StitchType::Jump | StitchType::Trim)
        {
            continue;
        }
        let gap = distance((a.x, a.y), (b.x, b.y));
        let mut violated = gap > max_plain;
        if a.stitch_type == StitchType::Satin && b.stitch_type == StitchType::Satin {
            let compensation = a.pull_compensation_mm.max(b.pull_compensation_mm);
            if gap > satin_limit_mm + compensation + 1.0 {
                violated = true;
                satin_faulty += 1;
            }
        }
        if violated {
            faulty += 1;
            max_measured = max_measured.max(gap);
        }
    }
    if faulty > 0 {
        return Err(format!(
            "Génération refusée par l'invariant de points : {faulty} segment(s) hors saut/coupe dépassent la limite ({max_measured:.2} mm mesuré ; {max_plain:.2} mm autorisé hors satin, satin ≤ limite + compensation + 1 mm ; {satin_faulty} segment(s) satin fautif(s))."
        ));
    }
    Ok(repaired)
}

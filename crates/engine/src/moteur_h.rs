//! Moteur de digitalisation alternatif « Moteur H » : bordures satin, tatami
//! et sous-couches, sans modifier le moteur classique.
//!
//! Le fonctionnement est volontairement indépendant de `assign_bitmap` :
//! - une forme large reçoit un **remplissage tatami** à 45° de son axe
//!   principal, avec les trous soustraits et une sous-couche de tissu ;
//! - son pourtour reçoit une **bordure satin** (rail extérieur + rail intérieur
//!   érodé), ainsi que le pourtour des trous ;
//! - une forme étroite ou allongée est une **colonne satin** posée sur un run
//!   de sous-couche médian ;
//! - un trait très fin reste un **run** sur son axe médian.
//!
//! Ce module est une implémentation propre des principes décrits dans la
//! veille produit du projet.

use crate::assign::{Assignment, GeneratedArtwork};
use crate::assign_bitmap::{
    clean_closed, largest_hole, polyline_length, resample_polyline, ring_rails, skeleton_rails,
    split_rails, trim_rails,
};
use crate::bitmap::{BitmapArtwork, BitmapComponent};
use crate::fill::UnderlayMode;
use crate::geometry::distance;
use crate::model::{Point, Stitch, StitchObject, StitchType};
use crate::polygon::fill_polygon_with_holes;
use crate::presets::FabricProfile;
use crate::run::generate_run;
use crate::satin::generate_satin;
use crate::sequencing::order_objects;

/// Épaisseur maximale d'un trait traité en run (mm).
const MOTEUR_H_RUN_MAX_MM: f64 = 0.8;
/// Épaisseur sous laquelle une forme est toujours satin (mm).
const MOTEUR_H_SATIN_AUTO_MM: f64 = 3.2;
/// Largeur maximale d'une bordure satin (mm).
const MOTEUR_H_BORDER_MAX_MM: f64 = 2.4;
/// Largeur minimale d'une bordure satin (mm).
const MOTEUR_H_BORDER_MIN_MM: f64 = 1.0;
/// Décalage du tatami par rapport à l'axe principal (degrés).
const MOTEUR_H_FILL_ANGLE_OFFSET: f64 = 45.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MoteurHKind {
    Run,
    Satin,
    FillBorder,
}

/// Passe d'impression dans une couleur : sous-couche, remplissage, satin.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum MoteurHPass {
    Underlay = 0,
    Fill = 1,
    Satin = 2,
}

struct PendingObject {
    color_index: u32,
    pass: MoteurHPass,
    object: StitchObject,
}

fn moteur_h_kind(component: &BitmapComponent, satin_limit_mm: f64) -> MoteurHKind {
    if component.thickness_mm <= MOTEUR_H_RUN_MAX_MM {
        return MoteurHKind::Run;
    }
    // Un anneau mesure souvent une fraction de millimètre de plus que la
    // limite à cause de la transformée de distance : tolérance de 0,5 mm.
    let limit = satin_limit_mm + if component.holes.is_empty() { 0.0 } else { 0.5 };
    if component.thickness_mm <= limit
        && (component.thickness_mm <= MOTEUR_H_SATIN_AUTO_MM
            || component.elongation >= 2.0
            || !component.holes.is_empty())
    {
        return MoteurHKind::Satin;
    }
    MoteurHKind::FillBorder
}

fn signed_area(points: &[Point]) -> f64 {
    if points.len() < 3 {
        return 0.0;
    }
    let mut sum = 0.0;
    for index in 0..points.len() {
        let a = points[index];
        let b = points[(index + 1) % points.len()];
        sum += a.0 * b.1 - b.0 * a.1;
    }
    sum / 2.0
}

fn line_intersection(
    origin_a: Point,
    direction_a: Point,
    origin_b: Point,
    direction_b: Point,
) -> Option<Point> {
    let cross = direction_a.0 * direction_b.1 - direction_a.1 * direction_b.0;
    if cross.abs() < 1e-9 {
        return None;
    }
    let dx = origin_b.0 - origin_a.0;
    let dy = origin_b.1 - origin_a.1;
    let t = (dx * direction_b.1 - dy * direction_b.0) / cross;
    Some((
        origin_a.0 + direction_a.0 * t,
        origin_a.1 + direction_a.1 * t,
    ))
}

fn proper_cross(a: Point, b: Point, c: Point, d: Point) -> bool {
    let orient =
        |p: Point, q: Point, r: Point| (q.0 - p.0) * (r.1 - p.1) - (q.1 - p.1) * (r.0 - p.0);
    let o1 = orient(a, b, c);
    let o2 = orient(a, b, d);
    let o3 = orient(c, d, a);
    let o4 = orient(c, d, b);
    o1 * o2 < -1e-9 && o3 * o4 < -1e-9
}

fn is_simple(points: &[Point]) -> bool {
    let count = points.len();
    if count < 3 {
        return false;
    }
    for i in 0..count {
        let a = points[i];
        let b = points[(i + 1) % count];
        for j in (i + 1)..count {
            if j == i || j == (i + 1) % count || (j + 1) % count == i {
                continue;
            }
            let c = points[j];
            let d = points[(j + 1) % count];
            if proper_cross(a, b, c, d) {
                return false;
            }
        }
    }
    true
}

/// Érode (distance > 0) ou dilate (distance < 0) un contour fermé, par
/// intersection des arêtes décalées. Les auto-intersections sont rejetées et
/// la distance est réduite par essais successifs.
fn offset_polygon(points: &[Point], distance_mm: f64) -> Option<Vec<Point>> {
    let poly = clean_closed(points);
    if poly.len() < 3 || !distance_mm.is_finite() || distance_mm.abs() < 1e-9 {
        return None;
    }
    let area = signed_area(&poly);
    if area.abs() < 1e-9 {
        return None;
    }
    let orientation = if area > 0.0 { 1.0 } else { -1.0 };
    let mut attempt = distance_mm;
    for _ in 0..4 {
        if let Some(result) = offset_once(&poly, attempt, orientation) {
            let new_area = signed_area(&result);
            if new_area * area > 0.0 && new_area.abs() >= area.abs() * 0.02 && is_simple(&result) {
                return Some(result);
            }
        }
        attempt *= 0.7;
    }
    None
}

fn offset_once(poly: &[Point], distance_mm: f64, orientation: f64) -> Option<Vec<Point>> {
    let count = poly.len();
    let mut inward = Vec::with_capacity(count);
    let mut directions = Vec::with_capacity(count);
    for index in 0..count {
        let a = poly[index];
        let b = poly[(index + 1) % count];
        let dx = b.0 - a.0;
        let dy = b.1 - a.1;
        let length = dx.hypot(dy);
        if length < 1e-9 {
            return None;
        }
        inward.push((
            orientation * (-dy / length) * distance_mm,
            orientation * (dx / length) * distance_mm,
        ));
        directions.push((dx, dy));
    }

    let mut result = Vec::with_capacity(count);
    for index in 0..count {
        let previous = (index + count - 1) % count;
        let origin_a = (
            poly[previous].0 + inward[previous].0,
            poly[previous].1 + inward[previous].1,
        );
        let origin_b = (
            poly[index].0 + inward[index].0,
            poly[index].1 + inward[index].1,
        );
        let point = line_intersection(origin_a, directions[previous], origin_b, directions[index])
            .unwrap_or(origin_b);
        result.push(point);
    }

    let mut cleaned: Vec<Point> = Vec::with_capacity(result.len());
    for point in result {
        if cleaned
            .last()
            .map(|last| distance(*last, point) < 1e-9)
            .unwrap_or(false)
        {
            continue;
        }
        cleaned.push(point);
    }
    if cleaned.len() < 3 {
        return None;
    }
    if distance(cleaned[0], cleaned[cleaned.len() - 1]) < 1e-9 {
        cleaned.pop();
    }
    (cleaned.len() >= 3).then_some(cleaned)
}

fn resample_closed_contour(points: &[Point], minimum: usize) -> Vec<Point> {
    let cleaned = clean_closed(points);
    if cleaned.len() < 3 {
        return cleaned;
    }
    let count = cleaned.len().max(minimum).min(512);
    let mut closed = cleaned;
    let first = closed[0];
    closed.push(first);
    let mut sampled = resample_polyline(&closed, count + 1);
    sampled.pop();
    sampled
}

fn join_points(a: &[Point], b: &[Point]) -> Vec<Point> {
    a.iter()
        .zip(b.iter())
        .map(|(left, right)| ((left.0 + right.0) / 2.0, (left.1 + right.1) / 2.0))
        .collect()
}

/// Ramène chaque paire de rails sous `max_width` en rapprochant le second rail
/// du premier. Les rails issus d'un contour irrégulier ou d'un anneau mal
/// apparié peuvent se retrouver à 11 mm l'un de l'autre : sans ce garde-fou,
/// `generate_satin` produit une barre transversale que l'invariant de points
/// refuse ensuite pour tout le motif.
fn clamp_satin_width(rail_a: &[Point], rail_b: &mut [Point], max_width: f64) {
    if !max_width.is_finite() || max_width <= 0.0 {
        return;
    }
    for (a, b) in rail_a.iter().zip(rail_b.iter_mut()) {
        let gap = distance(*a, *b);
        if gap > max_width {
            let ratio = max_width / gap;
            *b = (a.0 + (b.0 - a.0) * ratio, a.1 + (b.1 - a.1) * ratio);
        }
    }
}

fn closest_on_segment(point: Point, a: Point, b: Point) -> (Point, f64) {
    let dx = b.0 - a.0;
    let dy = b.1 - a.1;
    let length_sq = dx * dx + dy * dy;
    if length_sq <= 1e-12 {
        return (a, distance(point, a));
    }
    let t = (((point.0 - a.0) * dx + (point.1 - a.1) * dy) / length_sq).clamp(0.0, 1.0);
    let projected = (a.0 + dx * t, a.1 + dy * t);
    (projected, distance(point, projected))
}

/// Apparie deux rails ouverts par projection locale, en avançant uniquement
/// dans le même sens. Un simple appariement au prorata des longueurs relie mal
/// les deux rives d'une bande courbe (spirale, U, lettre) et produit des points
/// satin en travers du vide : ici chaque point du rail A cherche le point le
/// plus proche sur la portion encore disponible du rail B.
fn pair_rails_monotonic(rail_a: &[Point], rail_b: &[Point]) -> Option<(Vec<Point>, Vec<Point>)> {
    if rail_a.len() < 2 || rail_b.len() < 2 {
        return None;
    }
    let mut paired_a = Vec::with_capacity(rail_a.len());
    let mut paired_b = Vec::with_capacity(rail_a.len());
    let mut segment = 0usize;
    for point in rail_a {
        let mut best: Option<(Point, f64, usize)> = None;
        for index in segment..rail_b.len() - 1 {
            let (projected, gap) = closest_on_segment(*point, rail_b[index], rail_b[index + 1]);
            if best.map(|(_, current, _)| gap < current).unwrap_or(true) {
                best = Some((projected, gap, index));
            }
        }
        let Some((projected, _, index)) = best else {
            break;
        };
        paired_a.push(*point);
        paired_b.push(projected);
        segment = index;
    }
    (paired_a.len() >= 2).then_some((paired_a, paired_b))
}

fn closed(mut points: Vec<Point>) -> Vec<Point> {
    if let Some(first) = points.first().copied() {
        points.push(first);
    }
    points
}

fn underlay_run(points: &[Point], color_index: u32, close: bool) -> Option<StitchObject> {
    if points.len() < 2 {
        return None;
    }
    let path = if close {
        closed(points.to_vec())
    } else {
        points.to_vec()
    };
    generate_run(&path, 2.0, color_index)
        .ok()
        .filter(|stitches| !stitches.is_empty())
        .map(|stitches| StitchObject::new(stitches, color_index, "sous-couche"))
}

fn push_run(component: &BitmapComponent, color_index: u32, pending: &mut Vec<PendingObject>) {
    let paths: Vec<Vec<Point>> = component
        .skeleton
        .iter()
        .filter(|path| polyline_length(path) >= 0.8)
        .cloned()
        .collect();
    if paths.is_empty() {
        return;
    }
    let mut stitches: Vec<Stitch> = Vec::new();
    for path in paths {
        match generate_run(&path, 2.0, color_index) {
            Ok(run) if !run.is_empty() => {
                if let (Some(last), Some(first)) = (stitches.last(), run.first()) {
                    let gap = distance((last.x, last.y), (first.x, first.y));
                    if gap > 0.5 {
                        stitches.push(Stitch {
                            x: first.x,
                            y: first.y,
                            length: gap,
                            jump: gap,
                            stitch_type: StitchType::Jump,
                            color_index,
                            ..Stitch::default()
                        });
                    }
                }
                stitches.extend(run);
            }
            _ => {}
        }
    }
    if !stitches.is_empty() {
        pending.push(PendingObject {
            color_index,
            pass: MoteurHPass::Satin,
            object: StitchObject::new(stitches, color_index, "run"),
        });
    }
}

/// Colonne satin : rails décalés du squelette pour une bande courbe, rails de
/// contour pour un anneau. Dans les deux cas, sous-couche médiane puis satin.
fn push_satin(
    component: &BitmapComponent,
    color_index: u32,
    satin_limit_mm: f64,
    pending: &mut Vec<PendingObject>,
) -> bool {
    // Une bande ouverte (U, S, spirale, lettre) suit son axe médian : découper
    // son contour en deux moitiés donne de bons rails sur un rectangle, mais
    // relie les deux rives d'un virage sur une forme courbe. Un anneau avec
    // une queue (lasso) souffre du même défaut : le squelette reste la source
    // de rails la plus fidèle dès qu'il existe.
    if !component.skeleton.is_empty() {
        let mut produced = false;
        for (path, thickness) in component
            .skeleton
            .iter()
            .zip(component.skeleton_thickness.iter())
        {
            if path.len() < 2 || thickness.len() != path.len() {
                continue;
            }
            let Some((rail_a, rail_b)) = skeleton_rails(path, thickness, satin_limit_mm) else {
                continue;
            };
            let Some((rail_a, mut rail_b)) = trim_rails(&rail_a, &rail_b) else {
                continue;
            };
            let mean = thickness.iter().sum::<f64>() / thickness.len() as f64;
            let width = mean.clamp(0.8, satin_limit_mm.max(0.8));
            clamp_satin_width(&rail_a, &mut rail_b, satin_limit_mm.max(0.8));
            let Ok(stitches) = generate_satin(&rail_a, &rail_b, Some(width), 0.4, color_index)
            else {
                continue;
            };
            if stitches.is_empty() {
                continue;
            }
            if let Some(object) = underlay_run(&join_points(&rail_a, &rail_b), color_index, false) {
                pending.push(PendingObject {
                    color_index,
                    pass: MoteurHPass::Underlay,
                    object,
                });
            }
            pending.push(PendingObject {
                color_index,
                pass: MoteurHPass::Satin,
                object: StitchObject::new(stitches, color_index, "satin-composante"),
            });
            produced = true;
        }
        if produced {
            return true;
        }
    }

    // Anneau, ou squelette indisponible : rails appariés sur le contour.
    let outer = resample_closed_contour(&component.outer, 96);
    let rails = largest_hole(component)
        .map(|hole| resample_closed_contour(hole, 96))
        .and_then(|hole| ring_rails(&outer, &hole))
        .or_else(|| split_rails(&outer));
    let Some((rail_a, rail_b, ring)) = rails else {
        return false;
    };
    let (rail_a, rail_b) = if ring {
        (rail_a, rail_b)
    } else {
        pair_rails_monotonic(&rail_a, &rail_b).unwrap_or((rail_a, rail_b))
    };
    let Some((rail_a, mut rail_b)) = trim_rails(&rail_a, &rail_b) else {
        return false;
    };

    let width = component.thickness_mm.clamp(0.8, satin_limit_mm.max(0.8));
    clamp_satin_width(&rail_a, &mut rail_b, satin_limit_mm.max(0.8));
    let Ok(stitches) = generate_satin(&rail_a, &rail_b, Some(width), 0.4, color_index) else {
        return false;
    };
    if stitches.is_empty() {
        return false;
    }
    if let Some(object) = underlay_run(&join_points(&rail_a, &rail_b), color_index, ring) {
        pending.push(PendingObject {
            color_index,
            pass: MoteurHPass::Underlay,
            object,
        });
    }
    pending.push(PendingObject {
        color_index,
        pass: MoteurHPass::Satin,
        object: StitchObject::new(stitches, color_index, "satin-composante"),
    });
    true
}

fn border_satin(
    outer: &[Point],
    inner: &[Point],
    border_mm: f64,
    color_index: u32,
    pending: &mut Vec<PendingObject>,
) -> bool {
    let outer = resample_closed_contour(outer, 96);
    let inner = resample_closed_contour(inner, 96);
    let Some((rail_a, rail_b, _)) = ring_rails(&outer, &inner) else {
        return false;
    };
    let Some((rail_a, mut rail_b)) = trim_rails(&rail_a, &rail_b) else {
        return false;
    };
    clamp_satin_width(&rail_a, &mut rail_b, border_mm.max(0.8));
    if let Some(object) = underlay_run(&join_points(&rail_a, &rail_b), color_index, true) {
        pending.push(PendingObject {
            color_index,
            pass: MoteurHPass::Underlay,
            object,
        });
    }
    match generate_satin(&rail_a, &rail_b, Some(border_mm.max(0.8)), 0.4, color_index) {
        Ok(stitches) if !stitches.is_empty() => {
            pending.push(PendingObject {
                color_index,
                pass: MoteurHPass::Satin,
                object: StitchObject::new(stitches, color_index, "bordure-satin"),
            });
            true
        }
        _ => false,
    }
}

/// Remplissage tatami + bordures satin extérieure et de trous.
fn push_fill_border(
    component: &BitmapComponent,
    color_index: u32,
    fabric: &FabricProfile,
    satin_limit_mm: f64,
    pending: &mut Vec<PendingObject>,
    filled_area: &mut f64,
    warnings: &mut Vec<String>,
) -> bool {
    let border = (component.thickness_mm * 0.22)
        .clamp(MOTEUR_H_BORDER_MIN_MM, MOTEUR_H_BORDER_MAX_MM)
        .min(component.thickness_mm * 0.35);
    let outer = clean_closed(&component.outer);
    let inner = offset_polygon(&outer, border);
    let fill_outer = inner.clone().unwrap_or_else(|| outer.clone());

    let mut fill_holes: Vec<Vec<Point>> = Vec::new();
    let mut hole_rails: Vec<Vec<Point>> = Vec::new();
    for hole in &component.holes {
        let cleaned = clean_closed(hole);
        if cleaned.len() < 3 {
            continue;
        }
        match offset_polygon(&cleaned, -border) {
            Some(expanded) => {
                fill_holes.push(expanded);
                hole_rails.push(cleaned);
            }
            None => fill_holes.push(cleaned),
        }
    }

    let angle = (component.angle_deg + MOTEUR_H_FILL_ANGLE_OFFSET).rem_euclid(180.0);
    let fill = fill_polygon_with_holes(
        &fill_outer,
        &fill_holes,
        angle,
        fabric.fill_spacing_mm,
        fabric.fill_stitch_length_mm,
        color_index,
        UnderlayMode::from_str(fabric.underlay),
    );
    let mut produced = false;
    if let Ok(stitches) = fill {
        if !stitches.is_empty() {
            *filled_area += component.area_mm2;
            pending.push(PendingObject {
                color_index,
                pass: MoteurHPass::Fill,
                object: StitchObject::new(stitches, color_index, "fill-composante"),
            });
            produced = true;
        }
    }

    if let Some(inner) = inner {
        if border_satin(&outer, &inner, border, color_index, pending) {
            produced = true;
        }
        // Bordures des trous : la matière entre le trou et son expansion.
        for hole in &hole_rails {
            if let Some(expanded) = offset_polygon(hole, -border) {
                border_satin(
                    &expanded,
                    hole,
                    border.min(satin_limit_mm),
                    color_index,
                    pending,
                );
            }
        }
    } else {
        warnings.push(format!(
            "moteur H : bordure satin impossible sur une forme de {:.1} mm (décalage interne trop étroit) ; tatami seul.",
            component.thickness_mm
        ));
    }
    produced
}

/// Affectation « Moteur H » d'un artwork bitmap déjà segmenté.
pub fn assign_moteur_h(
    artwork: &BitmapArtwork,
    fabric: &FabricProfile,
    warnings: &mut Vec<String>,
    satin_limit_mm: f64,
) -> GeneratedArtwork {
    let satin_limit_mm = satin_limit_mm.clamp(3.0, 12.0);
    let mut pending: Vec<PendingObject> = Vec::new();
    let mut assignment = Vec::new();
    let mut color_keys: Vec<String> = Vec::new();
    let mut area_mm2 = 0.0f64;

    for (index, component) in artwork.components.iter().enumerate() {
        let key = format!(
            "#{:02x}{:02x}{:02x}",
            component.color[0], component.color[1], component.color[2]
        );
        let color_index = match color_keys.iter().position(|existing| *existing == key) {
            Some(position) => position as u32,
            None => {
                color_keys.push(key.clone());
                (color_keys.len() - 1) as u32
            }
        };

        let kind = moteur_h_kind(component, satin_limit_mm);
        let before = pending.len();
        let produced = match kind {
            MoteurHKind::Run => {
                push_run(component, color_index, &mut pending);
                pending.len() > before
            }
            MoteurHKind::Satin => push_satin(component, color_index, satin_limit_mm, &mut pending),
            MoteurHKind::FillBorder => push_fill_border(
                component,
                color_index,
                fabric,
                satin_limit_mm,
                &mut pending,
                &mut area_mm2,
                warnings,
            ),
        };

        if !produced {
            warnings.push(format!(
                "moteur H : composante {} ignorée (géométrie trop fine pour une bordure ou un satin).",
                index + 1
            ));
            continue;
        }

        let (stitch_type, reason) = match kind {
            MoteurHKind::Run => (
                "run",
                format!(
                    "Trait de {:.2} mm : run axial (squelette), sans bordure.",
                    component.thickness_mm
                ),
            ),
            MoteurHKind::Satin => (
                "satin",
                format!(
                    "Forme étroite de {:.2} mm (allongement {:.1}) : colonne satin sur rails de contour, sous-couche médiane.",
                    component.thickness_mm, component.elongation
                ),
            ),
            MoteurHKind::FillBorder => (
                "fill+satin",
                format!(
                    "Surface de {:.2} mm (allongement {:.1}) : tatami à {:.0}° avec bordure satin, trous et sous-couches.",
                    component.thickness_mm,
                    component.elongation,
                    (component.angle_deg + MOTEUR_H_FILL_ANGLE_OFFSET).rem_euclid(180.0)
                ),
            ),
        };
        assignment.push(Assignment {
            element: format!("composante-{}", index + 1),
            stitch_type: stitch_type.to_string(),
            color_index,
            color: key,
            reason,
        });
    }

    // Ordre couleur, puis sous-couche → remplissage → satin, avec le plus
    // proche voisin à l'intérieur de chaque passe seulement.
    let mut ordered_objects: Vec<StitchObject> = Vec::new();
    for color_index in 0..color_keys.len() as u32 {
        for pass in [MoteurHPass::Underlay, MoteurHPass::Fill, MoteurHPass::Satin] {
            let group: Vec<StitchObject> = pending
                .iter()
                .filter(|entry| entry.color_index == color_index && entry.pass == pass)
                .map(|entry| entry.object.clone())
                .collect();
            if group.is_empty() {
                continue;
            }
            ordered_objects.extend(order_objects(&group, true));
        }
    }

    GeneratedArtwork {
        objects: ordered_objects,
        assignment,
        warnings: Vec::new(),
        area_mm2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_paires_satin_ne_depassent_pas_la_largeur_max() {
        let rail_a = [(0.0, 0.0), (10.0, 0.0), (20.0, 0.0)];
        let mut rail_b = [(0.0, 11.5), (10.0, 11.5), (20.0, 11.5)];
        clamp_satin_width(&rail_a, &mut rail_b, 5.5);

        for (a, b) in rail_a.iter().zip(rail_b.iter()) {
            assert!(
                distance(*a, *b) <= 5.5 + 1e-9,
                "paire satin à {:.2} mm",
                distance(*a, *b)
            );
        }

        let stitches = generate_satin(&rail_a, &rail_b, Some(5.5), 0.4, 0).expect("satin");
        for pair in stitches.windows(2) {
            let (left, right) = (&pair[0], &pair[1]);
            if left.stitch_type == StitchType::Satin && right.stitch_type == StitchType::Satin {
                let allowed = 5.5 + left.pull_compensation_mm.max(right.pull_compensation_mm) + 1.0;
                assert!(distance((left.x, left.y), (right.x, right.y)) <= allowed);
            }
        }
    }
}

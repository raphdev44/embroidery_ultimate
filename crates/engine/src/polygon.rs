//! Fill polygonal par scanline sur polygones simples (concaves inclus).
//!
//! Limitation documentée : le polygone est balayé dans son repère tourné de
//! `-angle`, les intersections sont appariées, puis les points sont ramenés
//! dans le repère du motif. Il n'y a pas de vrai « inset » : la sous-couche
//! edge run suit le contour d'origine (sans marge intérieure), contrairement
//! aux rectangles qui utilisent une marge de 0,4 mm.

use crate::fill::UnderlayMode;
use crate::geometry::{bounds, distance, lerp, rotate};
use crate::model::{Point, Stitch, StitchType};
use crate::underlay::{UNDERLAY_EDGE_STITCH_MM, needs_underlay, underlay_angle};

/// Aire signée d'un polygone (repère image, Y vers le bas).
pub fn polygon_area(polygon: &[Point]) -> f64 {
    if polygon.len() < 3 {
        return 0.0;
    }
    let mut sum = 0.0;
    for index in 0..polygon.len() {
        let (x1, y1) = polygon[index];
        let (x2, y2) = polygon[(index + 1) % polygon.len()];
        sum += x1 * y2 - x2 * y1;
    }
    sum / 2.0
}

fn clean_polygon(polygon: &[Point]) -> Vec<Point> {
    let mut pts: Vec<Point> = Vec::with_capacity(polygon.len());
    for p in polygon {
        if let Some(last) = pts.last() {
            if distance(*last, *p) < 1e-9 {
                continue;
            }
        }
        pts.push(*p);
    }
    if pts.len() > 1 && distance(pts[0], pts[pts.len() - 1]) < 1e-9 {
        pts.pop();
    }
    pts
}

fn scanline_cover(
    polygon: &[Point],
    angle_deg: f64,
    spacing: f64,
    stitch_length: f64,
) -> Vec<Point> {
    let (min_x, min_y, max_x, max_y) = bounds(polygon);
    let center = ((min_x + max_x) / 2.0, (min_y + max_y) / 2.0);
    let rot: Vec<Point> = polygon
        .iter()
        .map(|p| rotate(*p, -angle_deg, center))
        .collect();
    let (_rmin_x, rmin_y, _rmax_x, rmax_y) = bounds(&rot);

    let mut points: Vec<Point> = Vec::new();
    let mut row: usize = 0;
    let mut v = rmin_y;
    while v <= rmax_y + 1e-9 {
        let mut xs: Vec<f64> = Vec::new();
        let n = rot.len();
        for i in 0..n {
            let a = rot[i];
            let b = rot[(i + 1) % n];
            let crosses = (a.1 <= v) != (b.1 <= v);
            if crosses {
                let t = (v - a.1) / (b.1 - a.1);
                xs.push(a.0 + t * (b.0 - a.0));
            }
        }
        xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

        let offset = (row % 2) as f64 * (stitch_length / 2.0);
        let mut row_points: Vec<Point> = Vec::new();
        for pair in xs.chunks_exact(2) {
            let (x0, x1) = (pair[0], pair[1]);
            if x1 - x0 < 1e-9 {
                continue;
            }
            let mut u = x0 + offset;
            if u > x1 + 1e-9 {
                u = x0;
            }
            while u <= x1 + 1e-9 {
                row_points.push((u, v));
                u += stitch_length;
            }
        }
        if row % 2 == 1 {
            row_points.reverse();
        }
        points.extend(row_points);
        v += spacing;
        row += 1;
    }

    points
        .into_iter()
        .map(|p| rotate(p, angle_deg, center))
        .collect()
}

fn outline_underlay(polygon: &[Point], color_index: u32) -> Vec<Stitch> {
    let mut pts: Vec<Point> = vec![polygon[0]];
    for i in 0..polygon.len() {
        let a = polygon[i];
        let b = polygon[(i + 1) % polygon.len()];
        let seg = distance(a, b);
        if seg <= 1e-12 {
            continue;
        }
        let steps = ((seg / UNDERLAY_EDGE_STITCH_MM).ceil() as usize).max(1);
        for k in 1..=steps {
            pts.push(lerp(a, b, k as f64 / steps as f64));
        }
    }
    if pts.len() > 1 && distance(pts[pts.len() - 1], pts[0]) < 1e-9 {
        pts.pop();
    }
    let mut stitches: Vec<Stitch> = pts
        .iter()
        .map(|p| {
            let mut s = Stitch::new(p.0, p.1, StitchType::Run, color_index);
            s.underlayer = true;
            s
        })
        .collect();
    let n = stitches.len();
    for i in 0..n {
        let (nx, ny) = {
            let next = &stitches[(i + 1) % n];
            (next.x, next.y)
        };
        let (x, y) = (stitches[i].x, stitches[i].y);
        stitches[i].length = distance((x, y), (nx, ny));
    }
    stitches
}

fn append_connector(stitches: &mut Vec<Stitch>, start: Point, end: Point, color_index: u32) {
    let gap = distance(start, end);
    if gap < 0.5 {
        return;
    }
    if gap <= 2.0 {
        stitches.push(Stitch {
            x: end.0,
            y: end.1,
            length: gap,
            stitch_type: StitchType::Run,
            color_index,
            ..Stitch::default()
        });
        return;
    }
    let count = ((gap / 12.0).ceil() as usize).max(1);
    let segment = gap / count as f64;
    for k in 1..=count {
        let p = lerp(start, end, k as f64 / count as f64);
        stitches.push(Stitch {
            x: p.0,
            y: p.1,
            length: segment,
            jump: segment,
            stitch_type: StitchType::Jump,
            color_index,
            ..Stitch::default()
        });
    }
}

/// Remplit un polygone simple. Renvoie `Err` si le polygone est dégénéré.
pub fn fill_polygon(
    polygon: &[Point],
    angle_deg: f64,
    spacing: f64,
    stitch_length: f64,
    color_index: u32,
    underlay: UnderlayMode,
) -> Result<Vec<Stitch>, String> {
    let poly = clean_polygon(polygon);
    if poly.len() < 3 {
        return Err("un polygone de remplissage doit avoir au moins 3 sommets".to_string());
    }
    if spacing <= 0.0 || stitch_length <= 0.0 {
        return Err("longueur de point et espacement doivent être > 0".to_string());
    }

    let (min_x, min_y, max_x, max_y) = bounds(&poly);
    let cover_points = scanline_cover(&poly, angle_deg, spacing, stitch_length);

    let present = underlay != UnderlayMode::None && needs_underlay(max_x - min_x, max_y - min_y);

    let mut stitches: Vec<Stitch> = Vec::new();
    if present {
        let underlay_stitches = if underlay == UnderlayMode::Fill {
            let u = scanline_cover(
                &poly,
                underlay_angle(angle_deg),
                2.0,
                crate::underlay::UNDERLAY_FILL_LENGTH_MM,
            )
            .into_iter()
            .map(|p| {
                let mut s = Stitch::new(p.0, p.1, StitchType::Fill, color_index);
                s.length = crate::underlay::UNDERLAY_FILL_LENGTH_MM;
                s.spacing = 2.0;
                s.density = 2.0;
                s.underlayer = true;
                s
            })
            .collect::<Vec<_>>();
            u
        } else {
            outline_underlay(&poly, color_index)
        };

        if let (Some(last), Some(first)) = (underlay_stitches.last(), cover_points.first()) {
            let last_point = (last.x, last.y);
            stitches.extend(underlay_stitches.iter().cloned());
            append_connector(&mut stitches, last_point, *first, color_index);
        } else {
            stitches.extend(underlay_stitches);
        }
    }

    for p in &cover_points {
        stitches.push(Stitch {
            x: p.0,
            y: p.1,
            length: stitch_length,
            spacing,
            density: spacing,
            stitch_type: StitchType::Fill,
            underlayer: present,
            color_index,
            ..Stitch::default()
        });
    }
    Ok(stitches)
}

/// Remplissage tatami d'un polygone extérieur avec des trous soustraits.
///
/// Les contours sont balayés ensemble : les intersections de tous les
/// polygones sont triées puis appariées deux à deux (règle pair-impair), ce
/// qui exclut naturellement l'intérieur des trous. Le comportement de
/// `fill_polygon` (SVG) reste inchangé.
pub fn fill_polygon_with_holes(
    outer: &[Point],
    holes: &[Vec<Point>],
    angle_deg: f64,
    spacing: f64,
    stitch_length: f64,
    color_index: u32,
    underlay: UnderlayMode,
) -> Result<Vec<Stitch>, String> {
    let poly = clean_polygon(outer);
    if poly.len() < 3 {
        return Err("un polygone de remplissage doit avoir au moins 3 sommets".to_string());
    }
    if spacing <= 0.0 || stitch_length <= 0.0 {
        return Err("longueur de point et espacement doivent être > 0".to_string());
    }

    let mut contours: Vec<Vec<Point>> = vec![poly.clone()];
    for hole in holes {
        let cleaned = clean_polygon(hole);
        if cleaned.len() >= 3 {
            contours.push(cleaned);
        }
    }

    let (min_x, min_y, max_x, max_y) = bounds(&poly);
    let cover_points = scanline_cover_multi(&contours, angle_deg, spacing, stitch_length);
    let present = underlay != UnderlayMode::None && needs_underlay(max_x - min_x, max_y - min_y);

    let mut stitches: Vec<Stitch> = Vec::new();
    if present {
        let underlay_stitches = if underlay == UnderlayMode::Fill {
            scanline_cover(
                &poly,
                underlay_angle(angle_deg),
                2.0,
                crate::underlay::UNDERLAY_FILL_LENGTH_MM,
            )
            .into_iter()
            .map(|p| {
                let mut s = Stitch::new(p.0, p.1, StitchType::Fill, color_index);
                s.length = crate::underlay::UNDERLAY_FILL_LENGTH_MM;
                s.spacing = 2.0;
                s.density = 2.0;
                s.underlayer = true;
                s
            })
            .collect::<Vec<_>>()
        } else {
            outline_underlay(&poly, color_index)
        };

        if let (Some(last), Some(first)) = (underlay_stitches.last(), cover_points.first()) {
            let last_point = (last.x, last.y);
            stitches.extend(underlay_stitches.iter().cloned());
            append_connector(&mut stitches, last_point, *first, color_index);
        } else {
            stitches.extend(underlay_stitches);
        }
    }

    for p in &cover_points {
        stitches.push(Stitch {
            x: p.0,
            y: p.1,
            length: stitch_length,
            spacing,
            density: spacing,
            stitch_type: StitchType::Fill,
            underlayer: present,
            color_index,
            ..Stitch::default()
        });
    }
    Ok(stitches)
}

/// Balayage pair-impair de plusieurs contours (extérieur + trous).
fn scanline_cover_multi(
    contours: &[Vec<Point>],
    angle_deg: f64,
    spacing: f64,
    stitch_length: f64,
) -> Vec<Point> {
    if contours.is_empty() || spacing <= 0.0 || stitch_length <= 0.0 {
        return Vec::new();
    }
    let (min_x, min_y, max_x, max_y) = bounds(&contours[0]);
    let center = ((min_x + max_x) / 2.0, (min_y + max_y) / 2.0);
    let rotated: Vec<Vec<Point>> = contours
        .iter()
        .map(|contour| {
            contour
                .iter()
                .map(|p| rotate(*p, -angle_deg, center))
                .collect()
        })
        .collect();
    let mut rmin_y = f64::INFINITY;
    let mut rmax_y = f64::NEG_INFINITY;
    for contour in &rotated {
        let (_x0, y0, _x1, y1) = bounds(contour);
        rmin_y = rmin_y.min(y0);
        rmax_y = rmax_y.max(y1);
    }

    let mut points: Vec<Point> = Vec::new();
    let mut row = 0usize;
    let mut v = rmin_y;
    while v <= rmax_y + 1e-9 {
        let mut xs: Vec<f64> = Vec::new();
        for contour in &rotated {
            let n = contour.len();
            for i in 0..n {
                let a = contour[i];
                let b = contour[(i + 1) % n];
                if (a.1 <= v) != (b.1 <= v) {
                    let t = (v - a.1) / (b.1 - a.1);
                    xs.push(a.0 + t * (b.0 - a.0));
                }
            }
        }
        xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

        let offset = (row % 2) as f64 * (stitch_length / 2.0);
        let mut row_points: Vec<Point> = Vec::new();
        for pair in xs.chunks_exact(2) {
            let (x0, x1) = (pair[0], pair[1]);
            if x1 - x0 < 1e-9 {
                continue;
            }
            let mut u = x0 + offset;
            if u > x1 + 1e-9 {
                u = x0;
            }
            while u <= x1 + 1e-9 {
                row_points.push((u, v));
                u += stitch_length;
            }
        }
        if row % 2 == 1 {
            row_points.reverse();
        }
        points.extend(row_points);
        v += spacing;
        row += 1;
    }

    points
        .into_iter()
        .map(|p| rotate(p, angle_deg, center))
        .collect()
}

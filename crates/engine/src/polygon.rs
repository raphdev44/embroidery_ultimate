//! Fill polygonal par scanline sur polygones simples (concaves inclus).
//!
//! Limitation documentée : le polygone est balayé dans son repère tourné de
//! `-angle`, les intersections sont appariées, puis les points sont ramenés
//! dans le repère du motif. Il n'y a pas de vrai « inset » : la sous-couche
//! edge run suit le contour d'origine (sans marge intérieure), contrairement
//! aux rectangles qui utilisent une marge de 0,4 mm.
//!
//! Sous-couche d'un aplat (`edge`) : edge run sur le contour **puis** base
//! tatami à 90° du point de couverture, trous exclus. Un aplat — une zone de
//! couleur pleine — doit reposer sur un point tatami : l'edge run seul ne
//! soutient pas le centre de la zone. Le mode `fill` (maille) conserve sa
//! base tatami seule.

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

/// Base tatami à 90° du point de couverture, sur tous les contours (trous
/// soustraits par la règle pair-impair), marquée comme sous-couche.
fn tatami_underlay(contours: &[Vec<Point>], angle_deg: f64, color_index: u32) -> Vec<Stitch> {
    scanline_cover_multi(
        contours,
        underlay_angle(angle_deg),
        crate::underlay::UNDERLAY_FILL_SPACING_MM,
        crate::underlay::UNDERLAY_FILL_LENGTH_MM,
    )
    .into_iter()
    .map(|p| {
        let mut s = Stitch::new(p.0, p.1, StitchType::Fill, color_index);
        s.length = crate::underlay::UNDERLAY_FILL_LENGTH_MM;
        s.spacing = crate::underlay::UNDERLAY_FILL_SPACING_MM;
        s.density = crate::underlay::UNDERLAY_FILL_SPACING_MM;
        s.underlayer = true;
        s
    })
    .collect()
}

/// Sous-couche complète d'un aplat : edge run (sauf mode `fill`) puis base
/// tatami, dans l'ordre de piquage.
fn aplat_underlay(
    outer: &[Point],
    contours: &[Vec<Point>],
    angle_deg: f64,
    underlay: UnderlayMode,
    color_index: u32,
) -> Vec<Stitch> {
    let mut stitches = if underlay == UnderlayMode::Fill {
        Vec::new()
    } else {
        outline_underlay(outer, color_index)
    };
    let tatami = tatami_underlay(contours, angle_deg, color_index);
    let joins = stitches
        .last()
        .map(|last| (last.x, last.y))
        .zip(tatami.first().map(|first| (first.x, first.y)));
    if let Some((start, end)) = joins {
        append_connector(&mut stitches, start, end, color_index);
    }
    stitches.extend(tatami);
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
        let contours = [poly.clone()];
        let underlay_stitches = aplat_underlay(&poly, &contours, angle_deg, underlay, color_index);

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

/// Seuil de saut explicite entre deux tronçons de remplissage (mm).
pub const FILL_TRANSITION_JUMP_MM: f64 = 2.0;

/// Style d'une passe construite à partir de rangées d'intervalles.
struct RowStyle {
    stitch_type: StitchType,
    spacing: f64,
    stitch_length: f64,
    color_index: u32,
    underlayer: bool,
    underlay_fill: bool,
}

fn push_row_stitch(stitches: &mut Vec<Stitch>, point: Point, style: &RowStyle) {
    stitches.push(Stitch {
        x: point.0,
        y: point.1,
        length: style.stitch_length,
        spacing: style.spacing,
        density: if style.underlay_fill {
            style.spacing
        } else {
            style.spacing
        },
        stitch_type: style.stitch_type,
        underlayer: style.underlayer,
        color_index: style.color_index,
        ..Stitch::default()
    });
}

/// Transforme des rangées d'intervalles en points, en insérant un **saut
/// explicite** entre deux intervalles disjoints d'une même rangée et entre
/// deux rangées dont la transition dépasse 2 mm. Aucun segment de
/// remplissage consécutif ne dépasse ainsi la longueur de point prescrite.
fn rows_to_stitches(rows: &[Vec<Vec<Point>>], style: &RowStyle) -> Vec<Stitch> {
    let mut stitches: Vec<Stitch> = Vec::new();
    let mut previous: Option<Point> = None;
    for row in rows {
        for (interval_index, interval) in row.iter().enumerate() {
            let Some(&first) = interval.first() else {
                continue;
            };
            if let Some(prev) = previous {
                let gap = distance(prev, first);
                if gap > 1e-9 {
                    // Un trou dans la rangée coupe toujours le fil ; entre
                    // rangées, seuls les écarts > 2 mm deviennent un saut.
                    if interval_index > 0 || gap > FILL_TRANSITION_JUMP_MM {
                        stitches.push(Stitch {
                            x: first.0,
                            y: first.1,
                            length: gap,
                            jump: gap,
                            stitch_type: StitchType::Jump,
                            color_index: style.color_index,
                            ..Stitch::default()
                        });
                    }
                }
            }
            push_row_stitch(&mut stitches, first, style);
            for point in interval.iter().skip(1) {
                push_row_stitch(&mut stitches, *point, style);
            }
            previous = interval.last().copied();
        }
    }
    stitches
}

/// Remplissage tatami d'un polygone extérieur avec des trous soustraits.
///
/// Les contours sont balayés ensemble : les intersections de tous les
/// polygones sont triées puis appariées deux à deux (règle pair-impair), ce
/// qui exclut naturellement l'intérieur des trous. Chaque rangée est produite
/// en serpentin ; les intervalles disjoints sont reliés par un point de saut
/// explicite (cause D6 du diagnostic). Le comportement de `fill_polygon`
/// (SVG) reste inchangé.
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
    let rows = scanline_rows(&contours, angle_deg, spacing, stitch_length);
    let present = underlay != UnderlayMode::None && needs_underlay(max_x - min_x, max_y - min_y);
    let style = RowStyle {
        stitch_type: StitchType::Fill,
        spacing,
        stitch_length,
        color_index,
        underlayer: present,
        underlay_fill: false,
    };
    let cover = rows_to_stitches(&rows, &style);

    let mut stitches: Vec<Stitch> = Vec::new();
    if present {
        let underlay_stitches =
            aplat_underlay_holes(&poly, &contours, angle_deg, underlay, color_index);

        if let (Some(last), Some(first)) = (underlay_stitches.last(), cover.first()) {
            let last_point = (last.x, last.y);
            stitches.extend(underlay_stitches.iter().cloned());
            append_connector(&mut stitches, last_point, (first.x, first.y), color_index);
        } else {
            stitches.extend(underlay_stitches);
        }
    }

    stitches.extend(cover);
    Ok(stitches)
}

/// Sous-couche d'un aplat à trous : edge run puis base tatami, avec les mêmes
/// sauts explicites que la couverture (aucun long segment implicite).
fn aplat_underlay_holes(
    outer: &[Point],
    contours: &[Vec<Point>],
    angle_deg: f64,
    underlay: UnderlayMode,
    color_index: u32,
) -> Vec<Stitch> {
    let mut stitches = if underlay == UnderlayMode::Fill {
        Vec::new()
    } else {
        outline_underlay(outer, color_index)
    };
    let rows = scanline_rows(
        contours,
        underlay_angle(angle_deg),
        crate::underlay::UNDERLAY_FILL_SPACING_MM,
        crate::underlay::UNDERLAY_FILL_LENGTH_MM,
    );
    let style = RowStyle {
        stitch_type: StitchType::Fill,
        spacing: crate::underlay::UNDERLAY_FILL_SPACING_MM,
        stitch_length: crate::underlay::UNDERLAY_FILL_LENGTH_MM,
        color_index,
        underlayer: true,
        underlay_fill: true,
    };
    let tatami = rows_to_stitches(&rows, &style);
    if let Some((start, end)) = stitches
        .last()
        .map(|last| (last.x, last.y))
        .zip(tatami.first().map(|first| (first.x, first.y)))
    {
        append_connector(&mut stitches, start, end, color_index);
    }
    stitches.extend(tatami);
    stitches
}

/// Découpe les contours en rangées d'intervalles ordonnés en serpentin.
/// Chaque rangée contient une liste d'intervalles (les trous coupent la
/// rangée) ; l'intervalle et son sens de parcours sont déjà ordonnés.
fn scanline_rows(
    contours: &[Vec<Point>],
    angle_deg: f64,
    spacing: f64,
    stitch_length: f64,
) -> Vec<Vec<Vec<Point>>> {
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

    let mut rows: Vec<Vec<Vec<Point>>> = Vec::new();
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
        let mut intervals: Vec<Vec<Point>> = Vec::new();
        for pair in xs.chunks_exact(2) {
            let (x0, x1) = (pair[0], pair[1]);
            if x1 - x0 < 1e-9 {
                continue;
            }
            let mut u = x0 + offset;
            if u > x1 + 1e-9 {
                u = x0;
            }
            let mut points = Vec::new();
            while u <= x1 + 1e-9 {
                points.push((u, v));
                u += stitch_length;
            }
            if row % 2 == 1 {
                points.reverse();
            }
            if !points.is_empty() {
                intervals.push(points);
            }
        }
        if row % 2 == 1 {
            intervals.reverse();
        }
        rows.push(intervals);
        v += spacing;
        row += 1;
    }

    rows.into_iter()
        .map(|row| {
            row.into_iter()
                .map(|interval| {
                    interval
                        .into_iter()
                        .map(|p| rotate(p, angle_deg, center))
                        .collect()
                })
                .collect()
        })
        .collect()
}

/// Balayage pair-impair de plusieurs contours (extérieur + trous), à plat.
fn scanline_cover_multi(
    contours: &[Vec<Point>],
    angle_deg: f64,
    spacing: f64,
    stitch_length: f64,
) -> Vec<Point> {
    scanline_rows(contours, angle_deg, spacing, stitch_length)
        .into_iter()
        .flatten()
        .flatten()
        .collect()
}

//! Import SVG : aplatissement des tracés en polylignes.
//!
//! - Les Bézier cubiques/quadratiques sont subdivisées récursivement avec une
//!   tolérance de **0,2 mm** (constante `FLATTEN_TOLERANCE_MM`).
//! - Les arcs elliptiques sont convertis en arcs de cercle paramétrés puis
//!   échantillonnés selon la même tolérance.
//! - Le repère est interprété en millimètres : **1 unité utilisateur = 1 mm**
//!   (viewBox et transformations ne sont pas appliqués en v1).
//! - Tout élément non pris en charge produit un avertissement en français et
//!   est ignoré ; aucune entrée ne doit provoquer de panique.

use std::f64::consts::PI;

use roxmltree::Node;
use svgtypes::{PathParser, PathSegment};

use crate::model::Point;

/// Tolérance d'aplatissement des courbes (mm).
pub const FLATTEN_TOLERANCE_MM: f64 = 0.2;
const MAX_SUBDIVISION_DEPTH: u32 = 12;

/// Un sous-chemin aplati.
#[derive(Debug, Clone)]
pub struct Subpath {
    pub points: Vec<Point>,
    pub closed: bool,
}

/// Une forme SVG aplatie, avec ses couleurs déclarées.
#[derive(Debug, Clone)]
pub struct Shape {
    pub tag: String,
    pub subpaths: Vec<Subpath>,
    pub fill: Option<String>,
    pub stroke: Option<String>,
    pub stroke_width: Option<f64>,
}

impl Shape {
    pub fn all_points(&self) -> Vec<Point> {
        self.subpaths
            .iter()
            .flat_map(|s| s.points.iter().copied())
            .collect()
    }

    pub fn all_closed(&self) -> bool {
        !self.subpaths.is_empty() && self.subpaths.iter().all(|s| s.closed)
    }
}

/// Résultat de l'analyse d'un SVG.
#[derive(Debug, Clone)]
pub struct SvgArtwork {
    pub shapes: Vec<Shape>,
    pub warnings: Vec<String>,
}

fn attr<'a, 'i>(node: Node<'a, 'i>, name: &str) -> Option<&'a str> {
    node.attribute(name)
}

fn style_property<'a>(node: Node<'a, '_>, property: &str) -> Option<String> {
    let style = attr(node, "style")?;
    for part in style.split(';') {
        let mut kv = part.splitn(2, ':');
        let key = kv.next()?.trim();
        let value = kv.next().unwrap_or("").trim();
        if key.eq_ignore_ascii_case(property) && !value.is_empty() {
            return Some(value.to_string());
        }
    }
    None
}

fn paint(node: Node<'_, '_>, property: &str) -> Option<String> {
    if let Some(value) = attr(node, property) {
        return normalize_paint(value);
    }
    style_property(node, property).and_then(|v| normalize_paint(&v))
}

fn normalize_paint(value: &str) -> Option<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("none") {
        return None;
    }
    if trimmed.eq_ignore_ascii_case("transparent") {
        return None;
    }
    Some(trimmed.to_ascii_lowercase())
}

fn number(node: Node<'_, '_>, name: &str) -> Option<f64> {
    let raw = attr(node, name)?;
    parse_length(raw)
}

/// Lit une longueur SVG simple (nombre, éventuellement suffixé px/pt/mm).
pub fn parse_length(raw: &str) -> Option<f64> {
    let trimmed = raw.trim();
    let cleaned = trimmed
        .trim_end_matches("px")
        .trim_end_matches("pt")
        .trim_end_matches("mm");
    cleaned.parse::<f64>().ok()
}

// --- Aplatissement ---------------------------------------------------------

fn flatness(points: &[Point]) -> f64 {
    let a = points[0];
    let b = points[points.len() - 1];
    let mut worst: f64 = 0.0;
    for p in &points[1..points.len() - 1] {
        let dx = b.0 - a.0;
        let dy = b.1 - a.1;
        let norm = dx.hypot(dy);
        let d = if norm <= 1e-12 {
            (p.0 - a.0).hypot(p.1 - a.1)
        } else {
            ((p.0 - a.0) * dy - (p.1 - a.1) * dx).abs() / norm
        };
        worst = worst.max(d);
    }
    worst
}

fn flatten_bezier(control: [Point; 4], out: &mut Vec<Point>, depth: u32) {
    if depth >= MAX_SUBDIVISION_DEPTH || flatness(&control) <= FLATTEN_TOLERANCE_MM {
        out.push(control[3]);
        return;
    }
    let p01 = midpoint(control[0], control[1]);
    let p12 = midpoint(control[1], control[2]);
    let p23 = midpoint(control[2], control[3]);
    let p012 = midpoint(p01, p12);
    let p123 = midpoint(p12, p23);
    let p0123 = midpoint(p012, p123);
    flatten_bezier([control[0], p01, p012, p0123], out, depth + 1);
    flatten_bezier([p0123, p123, p23, control[3]], out, depth + 1);
}

fn midpoint(a: Point, b: Point) -> Point {
    ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0)
}

fn quadratic_to_cubic(from: Point, control: Point, to: Point) -> [Point; 4] {
    let c1 = (
        from.0 + 2.0 / 3.0 * (control.0 - from.0),
        from.1 + 2.0 / 3.0 * (control.1 - from.1),
    );
    let c2 = (
        to.0 + 2.0 / 3.0 * (control.0 - to.0),
        to.1 + 2.0 / 3.0 * (control.1 - to.1),
    );
    [from, c1, c2, to]
}

/// Convertit un arc SVG en polyligne (algorithme F.6.5 de la spec SVG).
#[allow(clippy::too_many_arguments)]
fn flatten_arc(
    from: Point,
    rx: f64,
    ry: f64,
    rotation_deg: f64,
    large_arc: bool,
    sweep: bool,
    to: Point,
    out: &mut Vec<Point>,
) {
    let mut rx = rx.abs();
    let mut ry = ry.abs();
    if rx <= 1e-9 || ry <= 1e-9 || (from.0 - to.0).abs() < 1e-12 && (from.1 - to.1).abs() < 1e-12 {
        out.push(to);
        return;
    }
    let phi = rotation_deg.to_radians();
    let (sin_phi, cos_phi) = phi.sin_cos();
    let dx2 = (from.0 - to.0) / 2.0;
    let dy2 = (from.1 - to.1) / 2.0;
    let x1p = cos_phi * dx2 + sin_phi * dy2;
    let y1p = -sin_phi * dx2 + cos_phi * dy2;

    let lambda = (x1p * x1p) / (rx * rx) + (y1p * y1p) / (ry * ry);
    if lambda > 1.0 {
        let scale = lambda.sqrt();
        rx *= scale;
        ry *= scale;
    }

    let sign = if large_arc != sweep { 1.0 } else { -1.0 };
    let numerator = (rx * rx * ry * ry - rx * rx * y1p * y1p - ry * ry * x1p * x1p).max(0.0);
    let denominator = rx * rx * y1p * y1p + ry * ry * x1p * x1p;
    let coefficient = if denominator <= 1e-12 {
        0.0
    } else {
        sign * (numerator / denominator).sqrt()
    };
    let cxp = coefficient * (rx * y1p / ry);
    let cyp = coefficient * -(ry * x1p / rx);
    let cx = cos_phi * cxp - sin_phi * cyp + (from.0 + to.0) / 2.0;
    let cy = sin_phi * cxp + cos_phi * cyp + (from.1 + to.1) / 2.0;

    let angle = |ux: f64, uy: f64, vx: f64, vy: f64| {
        let dot = ux * vx + uy * vy;
        let norm = (ux.hypot(uy) * vx.hypot(vy)).max(1e-12);
        let mut a = (dot / norm).clamp(-1.0, 1.0).acos();
        if ux * vy - uy * vx < 0.0 {
            a = -a;
        }
        a
    };

    let ux = (x1p - cxp) / rx;
    let uy = (y1p - cyp) / ry;
    let vx = (-x1p - cxp) / rx;
    let vy = (-y1p - cyp) / ry;
    let theta1 = angle(1.0, 0.0, ux, uy);
    let mut delta = angle(ux, uy, vx, vy);
    if !sweep && delta > 0.0 {
        delta -= 2.0 * PI;
    } else if sweep && delta < 0.0 {
        delta += 2.0 * PI;
    }

    let radius = rx.min(ry).max(1e-6);
    let step = if FLATTEN_TOLERANCE_MM >= radius {
        PI / 8.0
    } else {
        2.0 * (1.0 - FLATTEN_TOLERANCE_MM / radius)
            .clamp(-1.0, 1.0)
            .acos()
    }
    .clamp(0.02, PI / 4.0);
    let steps = ((delta.abs() / step).ceil() as usize).max(1);

    for k in 1..=steps {
        let t = theta1 + delta * (k as f64 / steps as f64);
        let (sin_t, cos_t) = t.sin_cos();
        let x = cx + rx * cos_t * cos_phi - ry * sin_t * sin_phi;
        let y = cy + rx * cos_t * sin_phi + ry * sin_t * cos_phi;
        out.push((x, y));
    }
    if let Some(last) = out.last_mut() {
        *last = to;
    }
}

/// Analyse un document SVG et renvoie les formes aplaties.
pub fn parse_svg(svg: &str) -> Result<SvgArtwork, String> {
    let doc = roxmltree::Document::parse(svg).map_err(|e| format!("SVG illisible : {e}"))?;
    let root = doc.root_element();
    if root.tag_name().name() != "svg" {
        return Err("Le fichier fourni n'est pas un SVG (racine <svg> absente).".to_string());
    }

    let mut shapes = Vec::new();
    let mut warnings = Vec::new();

    if root.attribute("viewBox").is_some()
        || root.attribute("width").is_some()
        || root.attribute("height").is_some()
    {
        warnings.push(
            "Échelle SVG : 1 unité utilisateur = 1 mm (viewBox et dimensions ignorés en v1)."
                .to_string(),
        );
    }

    collect_shapes(root, &mut shapes, &mut warnings, 0);

    if shapes.is_empty() {
        warnings.push(
            "Aucune forme exploitable trouvée : vérifiez que le SVG contient des tracés (path, rect, circle, polygon…)."
                .to_string(),
        );
    }

    Ok(SvgArtwork { shapes, warnings })
}

fn collect_shapes(
    node: Node<'_, '_>,
    shapes: &mut Vec<Shape>,
    warnings: &mut Vec<String>,
    depth: u32,
) {
    if depth > 32 {
        warnings.push("SVG trop profondément imbriqué : analyse arrêtée.".to_string());
        return;
    }
    for child in node.children().filter(|n| n.is_element()) {
        let tag = child.tag_name().name();
        match tag {
            "svg" | "g" => {
                if child.attribute("transform").is_some() {
                    warnings.push(format!(
                        "Transformation ignorée sur <{tag}> : la géométrie est utilisée telle quelle."
                    ));
                }
                collect_shapes(child, shapes, warnings, depth + 1);
            }
            "path" => {
                if let Some(d) = attr(child, "d") {
                    match parse_path_data(d) {
                        Ok(subpaths) => push_shape(child, tag, subpaths, shapes, warnings),
                        Err(err) => warnings.push(format!("Tracé <path> ignoré : {err}")),
                    }
                } else {
                    warnings.push("Tracé <path> sans attribut « d » ignoré.".to_string());
                }
            }
            "rect" => {
                let (x, y) = (
                    number(child, "x").unwrap_or(0.0),
                    number(child, "y").unwrap_or(0.0),
                );
                let w = number(child, "width").unwrap_or(0.0);
                let h = number(child, "height").unwrap_or(0.0);
                if w > 0.0 && h > 0.0 {
                    let points = vec![(x, y), (x + w, y), (x + w, y + h), (x, y + h)];
                    push_shape(
                        child,
                        tag,
                        vec![Subpath {
                            points,
                            closed: true,
                        }],
                        shapes,
                        warnings,
                    );
                } else {
                    warnings.push("Rectangle de taille nulle ignoré.".to_string());
                }
            }
            "circle" | "ellipse" => {
                let cx = number(child, "cx").unwrap_or(0.0);
                let cy = number(child, "cy").unwrap_or(0.0);
                let rx = if tag == "circle" {
                    number(child, "r").unwrap_or(0.0)
                } else {
                    number(child, "rx").unwrap_or(0.0)
                };
                let ry = if tag == "circle" {
                    rx
                } else {
                    number(child, "ry").unwrap_or(0.0)
                };
                if rx > 0.0 && ry > 0.0 {
                    let steps = 64;
                    let points = (0..steps)
                        .map(|k| {
                            let t = 2.0 * PI * k as f64 / steps as f64;
                            (cx + rx * t.cos(), cy + ry * t.sin())
                        })
                        .collect();
                    push_shape(
                        child,
                        tag,
                        vec![Subpath {
                            points,
                            closed: true,
                        }],
                        shapes,
                        warnings,
                    );
                } else {
                    warnings.push(format!("<{tag}> de rayon nul ignoré."));
                }
            }
            "polygon" | "polyline" => {
                let raw = attr(child, "points").unwrap_or("");
                match parse_points(raw) {
                    Ok(points) if points.len() >= 2 => {
                        let closed = tag == "polygon";
                        push_shape(
                            child,
                            tag,
                            vec![Subpath { points, closed }],
                            shapes,
                            warnings,
                        );
                    }
                    _ => warnings.push(format!("<{tag}> sans points valides ignoré.")),
                }
            }
            "line" => {
                let x1 = number(child, "x1").unwrap_or(0.0);
                let y1 = number(child, "y1").unwrap_or(0.0);
                let x2 = number(child, "x2").unwrap_or(0.0);
                let y2 = number(child, "y2").unwrap_or(0.0);
                push_shape(
                    child,
                    tag,
                    vec![Subpath {
                        points: vec![(x1, y1), (x2, y2)],
                        closed: false,
                    }],
                    shapes,
                    warnings,
                );
            }
            "defs" | "style" | "title" | "desc" | "metadata" => {}
            _ => {
                warnings.push(format!(
                    "Élément <{tag}> non pris en charge : ignoré (ni brodé ni prévisualisé)."
                ));
            }
        }
    }
}

fn push_shape(
    node: Node<'_, '_>,
    tag: &str,
    subpaths: Vec<Subpath>,
    shapes: &mut Vec<Shape>,
    warnings: &mut Vec<String>,
) {
    if node.attribute("transform").is_some() {
        warnings.push(format!(
            "Transformation ignorée sur <{tag}> : la géométrie est utilisée telle quelle."
        ));
    }
    let fill = paint(node, "fill");
    let stroke = paint(node, "stroke");
    let stroke_width = attr(node, "stroke-width")
        .and_then(parse_length)
        .or_else(|| style_property(node, "stroke-width").and_then(|v| parse_length(&v)));
    shapes.push(Shape {
        tag: tag.to_string(),
        subpaths,
        fill,
        stroke,
        stroke_width,
    });
}

fn parse_points(raw: &str) -> Result<Vec<Point>, String> {
    let values: Vec<f64> = raw
        .split(|c: char| c.is_whitespace() || c == ',')
        .filter(|s| !s.is_empty())
        .filter_map(|s| s.trim_end_matches("px").parse::<f64>().ok())
        .collect();
    if values.len() < 4 {
        return Err("moins de deux points".to_string());
    }
    Ok(values.chunks_exact(2).map(|c| (c[0], c[1])).collect())
}

/// Analyse l'attribut `d` d'un path et renvoie les sous-chemins aplatis.
pub fn parse_path_data(d: &str) -> Result<Vec<Subpath>, String> {
    let mut subpaths: Vec<Subpath> = Vec::new();
    let mut current: Vec<Point> = Vec::new();
    let mut cur: Point = (0.0, 0.0);
    let mut start: Point = (0.0, 0.0);
    let mut last_cubic_ctrl: Option<Point> = None;
    let mut last_quad_ctrl: Option<Point> = None;

    let flush = |current: &mut Vec<Point>, closed: bool, subpaths: &mut Vec<Subpath>| {
        if current.len() >= 2 {
            subpaths.push(Subpath {
                points: std::mem::take(current),
                closed,
            });
        } else {
            current.clear();
        }
    };

    for segment in PathParser::from(d) {
        let segment = segment.map_err(|e| format!("commande invalide ({e})"))?;
        match segment {
            PathSegment::MoveTo { abs, x, y } => {
                flush(&mut current, false, &mut subpaths);
                cur = if abs { (x, y) } else { (cur.0 + x, cur.1 + y) };
                start = cur;
                current.push(cur);
                last_cubic_ctrl = None;
                last_quad_ctrl = None;
            }
            PathSegment::LineTo { abs, x, y } => {
                let target = if abs { (x, y) } else { (cur.0 + x, cur.1 + y) };
                cur = target;
                current.push(cur);
                last_cubic_ctrl = None;
                last_quad_ctrl = None;
            }
            PathSegment::HorizontalLineTo { abs, x } => {
                cur = if abs { (x, cur.1) } else { (cur.0 + x, cur.1) };
                current.push(cur);
                last_cubic_ctrl = None;
                last_quad_ctrl = None;
            }
            PathSegment::VerticalLineTo { abs, y } => {
                cur = if abs { (cur.0, y) } else { (cur.0, cur.1 + y) };
                current.push(cur);
                last_cubic_ctrl = None;
                last_quad_ctrl = None;
            }
            PathSegment::CurveTo {
                abs,
                x1,
                y1,
                x2,
                y2,
                x,
                y,
            } => {
                let (dx, dy) = if abs { (0.0, 0.0) } else { cur };
                let c1 = (x1 + dx, y1 + dy);
                let c2 = (x2 + dx, y2 + dy);
                let to = (x + dx, y + dy);
                flatten_bezier([cur, c1, c2, to], &mut current, 0);
                cur = to;
                last_cubic_ctrl = Some(c2);
                last_quad_ctrl = None;
            }
            PathSegment::SmoothCurveTo { abs, x2, y2, x, y } => {
                let (dx, dy) = if abs { (0.0, 0.0) } else { cur };
                let c1 = match last_cubic_ctrl {
                    Some(c) => (2.0 * cur.0 - c.0, 2.0 * cur.1 - c.1),
                    None => cur,
                };
                let c2 = (x2 + dx, y2 + dy);
                let to = (x + dx, y + dy);
                flatten_bezier([cur, c1, c2, to], &mut current, 0);
                cur = to;
                last_cubic_ctrl = Some(c2);
                last_quad_ctrl = None;
            }
            PathSegment::Quadratic { abs, x1, y1, x, y } => {
                let (dx, dy) = if abs { (0.0, 0.0) } else { cur };
                let ctrl = (x1 + dx, y1 + dy);
                let to = (x + dx, y + dy);
                flatten_bezier(quadratic_to_cubic(cur, ctrl, to), &mut current, 0);
                cur = to;
                last_quad_ctrl = Some(ctrl);
                last_cubic_ctrl = None;
            }
            PathSegment::SmoothQuadratic { abs, x, y } => {
                let (dx, dy) = if abs { (0.0, 0.0) } else { cur };
                let ctrl = match last_quad_ctrl {
                    Some(c) => (2.0 * cur.0 - c.0, 2.0 * cur.1 - c.1),
                    None => cur,
                };
                let to = (x + dx, y + dy);
                flatten_bezier(quadratic_to_cubic(cur, ctrl, to), &mut current, 0);
                cur = to;
                last_quad_ctrl = Some(ctrl);
                last_cubic_ctrl = None;
            }
            PathSegment::EllipticalArc {
                abs,
                rx,
                ry,
                x_axis_rotation,
                large_arc,
                sweep,
                x,
                y,
            } => {
                let (dx, dy) = if abs { (0.0, 0.0) } else { cur };
                let to = (x + dx, y + dy);
                flatten_arc(
                    cur,
                    rx,
                    ry,
                    x_axis_rotation,
                    large_arc,
                    sweep,
                    to,
                    &mut current,
                );
                cur = to;
                last_cubic_ctrl = None;
                last_quad_ctrl = None;
            }
            PathSegment::ClosePath { .. } => {
                flush(&mut current, true, &mut subpaths);
                cur = start;
                current.push(cur);
                last_cubic_ctrl = None;
                last_quad_ctrl = None;
            }
        }
    }
    flush(&mut current, false, &mut subpaths);

    if subpaths.is_empty() {
        return Err("aucun sous-chemin exploitable".to_string());
    }
    Ok(subpaths)
}

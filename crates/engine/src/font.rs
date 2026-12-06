//! Police vectorielle « trait unique » pour le lettrage brodé.
//!
//! Les glyphes sont décrits sur une grille de 7 unités de haut (ligne de base
//! à 0) et rendus en millimètres. Deux rendus sont proposés :
//!
//! - `satin` : chaque tracé devient une colonne satin de largeur réglable
//!   (rails calculés par décalage perpendiculaire) ;
//! - `run` : un simple point de liaison le long du tracé.
//!
//! Les tracés d'un même texte sont chaînés par proximité avec des points de
//! liaison (aucune coupe) : le texte reste sous les seuils T5/T11 et ne
//! multiplie pas les arrêts machine. Les minuscules et les lettres accentuées
//! sont ramenées sur les capitales correspondantes.
//!
//! Limites assumées : pas de crénage fin, pas de gestion des ligatures, et les
//! jonctions très fermées d'un tracé satin peuvent se chevaucher légèrement.

use crate::geometry::{bounds, distance};
use crate::model::{Point, Stitch, StitchType};
use crate::run::generate_run;
use crate::satin::generate_satin;

pub const CAP_HEIGHT_UNITS: f64 = 7.0;
pub const SATIN_BASE_SPACING_MM: f64 = 0.40;
pub const RUN_STITCH_MM: f64 = 1.5;
pub const MIN_STROKE_WIDTH_MM: f64 = 0.8;
pub const MAX_STROKE_WIDTH_MM: f64 = 4.5;

struct Glyph {
    advance: f64,
    strokes: &'static [&'static [Point]],
}

macro_rules! glyph {
    ($advance:expr, $($stroke:expr),* $(,)?) => {
        Glyph { advance: $advance, strokes: &[$($stroke),*] }
    };
}

const GLYPH_SPACE: Glyph = glyph!(3.5,);
const GLYPH_A: Glyph = glyph!(
    6.0,
    &[(0.0, 0.0), (2.5, 7.0), (5.0, 0.0)],
    &[(0.8, 2.2), (4.2, 2.2)],
);
const GLYPH_B: Glyph = glyph!(
    6.0,
    &[
        (0.0, 0.0),
        (0.0, 7.0),
        (3.4, 7.0),
        (4.4, 6.1),
        (4.4, 4.5),
        (3.4, 3.6),
        (0.0, 3.6)
    ],
    &[(3.4, 3.6), (4.6, 2.7), (4.6, 1.0), (3.5, 0.0), (0.0, 0.0)],
);
const GLYPH_C: Glyph = glyph!(
    6.0,
    &[
        (4.8, 6.3),
        (4.0, 7.0),
        (1.6, 7.0),
        (0.3, 5.6),
        (0.3, 1.4),
        (1.6, 0.0),
        (4.0, 0.0),
        (4.8, 0.7)
    ],
);
const GLYPH_D: Glyph = glyph!(
    6.0,
    &[
        (0.0, 0.0),
        (0.0, 7.0),
        (3.0, 7.0),
        (4.6, 5.6),
        (4.6, 1.4),
        (3.0, 0.0),
        (0.0, 0.0)
    ],
);
const GLYPH_E: Glyph = glyph!(
    5.5,
    &[(4.8, 7.0), (0.0, 7.0), (0.0, 0.0), (4.8, 0.0)],
    &[(0.0, 3.6), (3.9, 3.6)],
);
const GLYPH_F: Glyph = glyph!(
    5.5,
    &[(5.0, 7.0), (0.0, 7.0), (0.0, 0.0)],
    &[(0.0, 3.7), (3.8, 3.7)],
);
const GLYPH_G: Glyph = glyph!(
    6.0,
    &[
        (4.8, 6.2),
        (3.9, 7.0),
        (1.6, 7.0),
        (0.3, 5.6),
        (0.3, 1.4),
        (1.6, 0.0),
        (3.9, 0.0),
        (4.9, 1.1),
        (4.9, 3.2),
        (2.6, 3.2)
    ],
);
const GLYPH_H: Glyph = glyph!(
    6.0,
    &[(0.0, 0.0), (0.0, 7.0)],
    &[(5.0, 0.0), (5.0, 7.0)],
    &[(0.0, 3.6), (5.0, 3.6)],
);
const GLYPH_I: Glyph = glyph!(4.0, &[(2.0, 0.0), (2.0, 7.0)]);
const GLYPH_J: Glyph = glyph!(
    5.5,
    &[
        (4.5, 7.0),
        (4.5, 1.6),
        (3.7, 0.2),
        (2.2, 0.0),
        (0.7, 0.4),
        (0.0, 1.2)
    ],
);
const GLYPH_K: Glyph = glyph!(
    6.0,
    &[(0.0, 0.0), (0.0, 7.0)],
    &[(4.8, 7.0), (0.3, 3.0)],
    &[(1.6, 4.2), (4.9, 0.0)],
);
const GLYPH_L: Glyph = glyph!(5.5, &[(0.0, 7.0), (0.0, 0.0), (4.6, 0.0)]);
const GLYPH_M: Glyph = glyph!(
    7.0,
    &[(0.0, 0.0), (0.0, 7.0), (3.0, 3.0), (6.0, 7.0), (6.0, 0.0)],
);
const GLYPH_N: Glyph = glyph!(6.0, &[(0.0, 0.0), (0.0, 7.0), (5.0, 0.0), (5.0, 7.0)],);
const GLYPH_O: Glyph = glyph!(
    6.0,
    &[
        (1.5, 7.0),
        (0.3, 5.8),
        (0.3, 1.2),
        (1.5, 0.0),
        (3.5, 0.0),
        (4.7, 1.2),
        (4.7, 5.8),
        (3.5, 7.0),
        (1.5, 7.0)
    ],
);
const GLYPH_P: Glyph = glyph!(
    6.0,
    &[
        (0.0, 0.0),
        (0.0, 7.0),
        (3.7, 7.0),
        (4.8, 6.1),
        (4.8, 4.2),
        (3.7, 3.3),
        (0.0, 3.3)
    ],
);
const GLYPH_Q: Glyph = glyph!(
    6.0,
    &[
        (1.5, 7.0),
        (0.3, 5.8),
        (0.3, 1.2),
        (1.5, 0.0),
        (3.5, 0.0),
        (4.7, 1.2),
        (4.7, 5.8),
        (3.5, 7.0),
        (1.5, 7.0)
    ],
    &[(3.0, 1.4), (5.0, -0.2)],
);
const GLYPH_R: Glyph = glyph!(
    6.0,
    &[
        (0.0, 0.0),
        (0.0, 7.0),
        (3.7, 7.0),
        (4.8, 6.1),
        (4.8, 4.2),
        (3.7, 3.3),
        (0.0, 3.3)
    ],
    &[(2.4, 3.3), (4.9, 0.0)],
);
const GLYPH_S: Glyph = glyph!(
    6.0,
    &[
        (4.8, 6.1),
        (3.8, 7.0),
        (1.5, 7.0),
        (0.4, 6.0),
        (0.4, 4.4),
        (1.5, 3.5),
        (3.7, 3.5),
        (4.8, 2.6),
        (4.8, 1.0),
        (3.6, 0.0),
        (1.2, 0.0),
        (0.0, 0.9)
    ],
);
const GLYPH_T: Glyph = glyph!(5.5, &[(0.0, 7.0), (5.0, 7.0)], &[(2.5, 7.0), (2.5, 0.0)],);
const GLYPH_U: Glyph = glyph!(
    6.0,
    &[
        (0.0, 7.0),
        (0.0, 1.4),
        (1.4, 0.0),
        (3.6, 0.0),
        (5.0, 1.4),
        (5.0, 7.0)
    ],
);
const GLYPH_V: Glyph = glyph!(6.0, &[(0.0, 7.0), (2.5, 0.0), (5.0, 7.0)],);
const GLYPH_W: Glyph = glyph!(
    7.5,
    &[(0.0, 7.0), (1.7, 0.0), (3.25, 4.5), (4.8, 0.0), (6.5, 7.0)],
);
const GLYPH_X: Glyph = glyph!(6.0, &[(0.0, 7.0), (5.0, 0.0)], &[(5.0, 7.0), (0.0, 0.0)],);
const GLYPH_Y: Glyph = glyph!(
    6.0,
    &[(0.0, 7.0), (2.5, 3.5), (5.0, 7.0)],
    &[(2.5, 3.5), (2.5, 0.0)],
);
const GLYPH_Z: Glyph = glyph!(6.0, &[(0.0, 7.0), (5.0, 7.0), (0.0, 0.0), (5.0, 0.0)],);
const GLYPH_0: Glyph = glyph!(
    6.0,
    &[
        (1.5, 7.0),
        (0.3, 5.8),
        (0.3, 1.2),
        (1.5, 0.0),
        (3.5, 0.0),
        (4.7, 1.2),
        (4.7, 5.8),
        (3.5, 7.0),
        (1.5, 7.0)
    ],
    &[(1.0, 1.6), (3.9, 5.4)],
);
const GLYPH_1: Glyph = glyph!(5.0, &[(1.2, 5.6), (2.6, 7.0), (2.6, 0.0)],);
const GLYPH_2: Glyph = glyph!(
    6.0,
    &[
        (0.4, 5.8),
        (1.6, 7.0),
        (3.6, 7.0),
        (4.7, 5.9),
        (4.7, 4.6),
        (0.3, 0.0),
        (5.0, 0.0)
    ],
);
const GLYPH_3: Glyph = glyph!(
    6.0,
    &[
        (0.4, 6.2),
        (1.4, 7.0),
        (3.6, 7.0),
        (4.7, 6.0),
        (4.7, 4.4),
        (3.6, 3.5),
        (2.0, 3.5)
    ],
    &[
        (3.6, 3.5),
        (4.8, 2.5),
        (4.8, 1.0),
        (3.6, 0.0),
        (1.3, 0.0),
        (0.2, 0.9)
    ],
);
const GLYPH_4: Glyph = glyph!(6.0, &[(3.7, 0.0), (3.7, 7.0), (0.0, 2.3), (5.0, 2.3)],);
const GLYPH_5: Glyph = glyph!(
    6.0,
    &[
        (4.7, 7.0),
        (0.6, 7.0),
        (0.6, 3.9),
        (3.6, 3.9),
        (4.8, 2.8),
        (4.8, 1.2),
        (3.6, 0.0),
        (1.2, 0.0),
        (0.2, 0.8)
    ],
);
const GLYPH_6: Glyph = glyph!(
    6.0,
    &[
        (4.4, 6.4),
        (3.4, 7.0),
        (1.5, 7.0),
        (0.3, 5.6),
        (0.3, 1.4),
        (1.5, 0.0),
        (3.6, 0.0),
        (4.8, 1.2),
        (4.8, 2.7),
        (3.6, 3.8),
        (1.4, 3.8),
        (0.3, 2.6)
    ],
);
const GLYPH_7: Glyph = glyph!(6.0, &[(0.0, 7.0), (5.0, 7.0), (1.8, 0.0)],);
const GLYPH_8: Glyph = glyph!(
    6.0,
    &[
        (1.5, 3.6),
        (0.4, 4.6),
        (0.4, 6.0),
        (1.5, 7.0),
        (3.5, 7.0),
        (4.6, 6.0),
        (4.6, 4.6),
        (3.5, 3.6),
        (1.5, 3.6),
        (0.3, 2.6),
        (0.3, 1.0),
        (1.5, 0.0),
        (3.5, 0.0),
        (4.7, 1.0),
        (4.7, 2.6),
        (3.5, 3.6)
    ],
);
const GLYPH_9: Glyph = glyph!(
    6.0,
    &[
        (0.6, 0.6),
        (1.6, 0.0),
        (3.5, 0.0),
        (4.7, 1.4),
        (4.7, 5.6),
        (3.5, 7.0),
        (1.4, 7.0),
        (0.2, 5.8),
        (0.2, 4.3),
        (1.4, 3.2),
        (3.6, 3.2),
        (4.7, 4.4)
    ],
);
const GLYPH_DOT: Glyph = glyph!(3.0, &[(2.1, 0.0), (2.3, 0.2)]);
const GLYPH_COMMA: Glyph = glyph!(3.0, &[(2.3, 0.3), (2.0, -1.4)]);
const GLYPH_EXCL: Glyph = glyph!(3.5, &[(2.0, 7.0), (2.0, 2.0)], &[(2.0, 0.0), (2.2, 0.2)],);
const GLYPH_QUESTION: Glyph = glyph!(
    6.0,
    &[
        (0.4, 5.9),
        (1.6, 7.0),
        (3.4, 7.0),
        (4.6, 5.9),
        (4.6, 4.7),
        (2.6, 3.4),
        (2.6, 2.0)
    ],
    &[(2.6, 0.0), (2.8, 0.2)],
);
const GLYPH_DASH: Glyph = glyph!(5.0, &[(1.0, 3.5), (4.0, 3.5)]);
const GLYPH_UNDERSCORE: Glyph = glyph!(5.5, &[(0.0, -1.4), (5.0, -1.4)]);
const GLYPH_SLASH: Glyph = glyph!(5.5, &[(0.0, 0.0), (5.0, 7.0)]);
const GLYPH_PLUS: Glyph = glyph!(5.5, &[(2.5, 1.2), (2.5, 5.6)], &[(0.6, 3.4), (4.4, 3.4)],);
const GLYPH_EQUAL: Glyph = glyph!(5.5, &[(0.8, 2.4), (4.6, 2.4)], &[(0.8, 4.6), (4.6, 4.6)],);
const GLYPH_STAR: Glyph = glyph!(
    6.0,
    &[(2.5, 1.0), (2.5, 6.4)],
    &[(0.4, 2.6), (4.6, 5.0)],
    &[(4.6, 2.6), (0.4, 5.0)],
);
const GLYPH_LPAREN: Glyph = glyph!(4.0, &[(3.2, 7.0), (1.6, 5.0), (1.6, 2.0), (3.2, 0.0)],);
const GLYPH_RPAREN: Glyph = glyph!(4.0, &[(0.8, 7.0), (2.4, 5.0), (2.4, 2.0), (0.8, 0.0)],);
const GLYPH_COLON: Glyph = glyph!(3.5, &[(1.8, 4.2), (2.0, 4.4)], &[(1.8, 0.0), (2.0, 0.2)],);
const GLYPH_SEMICOLON: Glyph = glyph!(3.5, &[(1.8, 4.2), (2.0, 4.4)], &[(2.1, 0.3), (1.8, -1.4)],);
const GLYPH_APOSTROPHE: Glyph = glyph!(2.5, &[(1.6, 7.0), (1.6, 5.2)]);
const GLYPH_QUOTE: Glyph = glyph!(4.5, &[(1.4, 7.0), (1.4, 5.2)], &[(3.0, 7.0), (3.0, 5.2)],);
const GLYPH_AMP: Glyph = glyph!(
    6.5,
    &[
        (5.2, 0.0),
        (1.6, 5.2),
        (1.6, 6.2),
        (2.6, 7.0),
        (3.6, 6.2),
        (3.6, 5.2),
        (0.6, 3.2),
        (0.6, 0.9),
        (1.6, 0.0),
        (3.8, 0.0),
        (5.2, 1.4)
    ],
);
const GLYPH_HASH: Glyph = glyph!(
    6.0,
    &[(1.8, 0.0), (2.8, 7.0)],
    &[(3.8, 0.0), (4.8, 7.0)],
    &[(0.6, 2.4), (5.4, 2.4)],
    &[(0.4, 4.8), (5.2, 4.8)],
);
const GLYPH_UNKNOWN: Glyph = glyph!(
    5.5,
    &[(0.8, 0.0), (0.8, 5.5), (4.2, 5.5), (4.2, 0.0), (0.8, 0.0)],
);

fn glyph(ch: char) -> &'static Glyph {
    match ch {
        ' ' | '\t' => &GLYPH_SPACE,
        'A' | 'a' => &GLYPH_A,
        'B' | 'b' => &GLYPH_B,
        'C' | 'c' => &GLYPH_C,
        'D' | 'd' => &GLYPH_D,
        'E' | 'e' | 'É' | 'é' | 'È' | 'è' | 'Ê' | 'ê' | 'Ë' | 'ë' => &GLYPH_E,
        'F' | 'f' => &GLYPH_F,
        'G' | 'g' => &GLYPH_G,
        'H' | 'h' => &GLYPH_H,
        'I' | 'i' | 'Î' | 'î' | 'Ï' | 'ï' => &GLYPH_I,
        'J' | 'j' => &GLYPH_J,
        'K' | 'k' => &GLYPH_K,
        'L' | 'l' => &GLYPH_L,
        'M' | 'm' => &GLYPH_M,
        'N' | 'n' => &GLYPH_N,
        'O' | 'o' | 'Ô' | 'ô' => &GLYPH_O,
        'P' | 'p' => &GLYPH_P,
        'Q' | 'q' => &GLYPH_Q,
        'R' | 'r' => &GLYPH_R,
        'S' | 's' => &GLYPH_S,
        'T' | 't' => &GLYPH_T,
        'U' | 'u' | 'Ù' | 'ù' | 'Û' | 'û' | 'Ü' | 'ü' => &GLYPH_U,
        'V' | 'v' => &GLYPH_V,
        'W' | 'w' => &GLYPH_W,
        'X' | 'x' => &GLYPH_X,
        'Y' | 'y' => &GLYPH_Y,
        'Z' | 'z' => &GLYPH_Z,
        '0' => &GLYPH_0,
        '1' => &GLYPH_1,
        '2' => &GLYPH_2,
        '3' => &GLYPH_3,
        '4' => &GLYPH_4,
        '5' => &GLYPH_5,
        '6' => &GLYPH_6,
        '7' => &GLYPH_7,
        '8' => &GLYPH_8,
        '9' => &GLYPH_9,
        '.' => &GLYPH_DOT,
        ',' => &GLYPH_COMMA,
        '!' => &GLYPH_EXCL,
        '?' => &GLYPH_QUESTION,
        '-' => &GLYPH_DASH,
        '_' => &GLYPH_UNDERSCORE,
        '/' => &GLYPH_SLASH,
        '+' => &GLYPH_PLUS,
        '=' => &GLYPH_EQUAL,
        '*' => &GLYPH_STAR,
        '(' => &GLYPH_LPAREN,
        ')' => &GLYPH_RPAREN,
        ':' => &GLYPH_COLON,
        ';' => &GLYPH_SEMICOLON,
        '\'' | '’' => &GLYPH_APOSTROPHE,
        '"' => &GLYPH_QUOTE,
        '&' => &GLYPH_AMP,
        '#' => &GLYPH_HASH,
        _ => &GLYPH_UNKNOWN,
    }
}

/// Style de lettrage demandé (les valeurs hors bornes sont ramenées dans la
/// plage brodable).
#[derive(Debug, Clone)]
pub struct TextStyle {
    /// Hauteur de capitale en mm.
    pub height_mm: f64,
    /// Largeur de trait satin en mm (ignorée en style run).
    pub stroke_width_mm: f64,
    /// Espace supplémentaire entre deux lettres, en mm.
    pub letter_spacing_mm: f64,
    /// `satin` (défaut) ou `run`.
    pub style: String,
}

impl Default for TextStyle {
    fn default() -> Self {
        Self {
            height_mm: 14.0,
            stroke_width_mm: 2.0,
            letter_spacing_mm: 0.6,
            style: "satin".to_string(),
        }
    }
}

impl TextStyle {
    pub fn is_run(&self) -> bool {
        self.style.eq_ignore_ascii_case("run")
            || self.style.eq_ignore_ascii_case("liaison")
            || self.style == "point"
    }
}

fn dedupe(points: &[Point]) -> Vec<Point> {
    let mut out: Vec<Point> = Vec::with_capacity(points.len());
    for &p in points {
        if out
            .last()
            .map(|last| distance(*last, p) < 1e-6)
            .unwrap_or(false)
        {
            continue;
        }
        out.push(p);
    }
    out
}

fn polyline_length(points: &[Point]) -> f64 {
    points.windows(2).map(|w| distance(w[0], w[1])).sum::<f64>()
}

/// Décale une polyligne de `offset` mm le long de ses normales.
fn offset_polyline(points: &[Point], offset: f64) -> Vec<Point> {
    let mut out = Vec::with_capacity(points.len());
    for i in 0..points.len() {
        let mut nx = 0.0;
        let mut ny = 0.0;
        if i > 0 {
            let (a, b) = (points[i - 1], points[i]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let len = dx.hypot(dy);
            if len > 1e-9 {
                nx += -dy / len;
                ny += dx / len;
            }
        }
        if i + 1 < points.len() {
            let (a, b) = (points[i], points[i + 1]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let len = dx.hypot(dy);
            if len > 1e-9 {
                nx += -dy / len;
                ny += dx / len;
            }
        }
        let norm = nx.hypot(ny);
        let (ux, uy) = if norm > 1e-9 {
            (nx / norm, ny / norm)
        } else {
            (0.0, 0.0)
        };
        out.push((points[i].0 + ux * offset, points[i].1 + uy * offset));
    }
    out
}

fn emit_stroke(
    points: &[Point],
    style: &TextStyle,
    color_index: u32,
    warnings: &mut Vec<String>,
) -> Vec<Stitch> {
    let points = dedupe(points);
    if points.len() < 2 {
        return Vec::new();
    }
    let width = style
        .stroke_width_mm
        .clamp(MIN_STROKE_WIDTH_MM, MAX_STROKE_WIDTH_MM);

    if style.is_run() {
        return generate_run(&points, RUN_STITCH_MM, color_index).unwrap_or_default();
    }

    if polyline_length(&points) < 1.0 {
        // Tracé minuscule (point, accent) : un micro-run plutôt qu'une colonne
        // satin dégénérée qui produirait un point hors plage T1.
        let center = points[points.len() / 2];
        let pair = vec![(center.0 - 0.3, center.1), (center.0 + 0.3, center.1)];
        return generate_run(&pair, RUN_STITCH_MM, color_index).unwrap_or_default();
    }

    let rail_a = offset_polyline(&points, width / 2.0);
    let rail_b = offset_polyline(&points, -width / 2.0);
    let mut stitches = match generate_satin(
        &rail_a,
        &rail_b,
        Some(width),
        SATIN_BASE_SPACING_MM,
        color_index,
    ) {
        Ok(stitches) if !stitches.is_empty() => stitches,
        _ => {
            if !warnings.iter().any(|w| w.contains("lettrage")) {
                warnings.push(
                    "Lettrage : un tracé trop fermé n'a pas pu être rendu en satin, il est brodé en point de liaison."
                        .to_string(),
                );
            }
            return generate_run(&points, RUN_STITCH_MM, color_index).unwrap_or_default();
        }
    };

    // Dans un angle très fermé, les deux rails se croisent : le générateur peut
    // produire un point de largeur quasi nulle. Un tel point serait refusé par
    // T1 et n'apporte aucune couverture, on le retire.
    stitches.retain(|stitch| stitch.length >= 0.5);
    if stitches.is_empty() {
        return generate_run(&points, RUN_STITCH_MM, color_index).unwrap_or_default();
    }
    stitches
}

/// Convertit un texte en points de broderie.
///
/// Le texte est centré horizontalement et la première ligne démarre à l'origine
/// locale (la composition recentre l'ensemble). `\n` crée une nouvelle ligne.
pub fn text_stitches(
    text: &str,
    style: &TextStyle,
    color_index: u32,
    warnings: &mut Vec<String>,
) -> Result<Vec<Stitch>, String> {
    let source = text.trim_end_matches(['\r']);
    if source.trim().is_empty() {
        return Err("le texte du lettrage est vide".to_string());
    }

    let height = style.height_mm.clamp(3.0, 150.0);
    let scale = height / CAP_HEIGHT_UNITS;
    let letter_spacing = style.letter_spacing_mm.clamp(-2.0, 20.0);
    let line_height = height * 1.7;
    let lines: Vec<&str> = source.lines().collect();
    let text_height = height + line_height * lines.len().saturating_sub(1) as f64;

    let mut strokes: Vec<Vec<Point>> = Vec::new();
    for (line_index, line) in lines.iter().enumerate() {
        let baseline = -text_height / 2.0 + height + line_index as f64 * line_height;
        let glyphs: Vec<&Glyph> = line.chars().map(glyph).collect();
        if glyphs.is_empty() {
            continue;
        }
        let width: f64 = glyphs.iter().map(|g| g.advance * scale).sum::<f64>()
            + letter_spacing * glyphs.len().saturating_sub(1) as f64;
        let mut cursor = -width / 2.0;
        for glyph in glyphs {
            for stroke in glyph.strokes {
                let points: Vec<Point> = stroke
                    .iter()
                    .map(|(x, y)| (cursor + x * scale, baseline - y * scale))
                    .collect();
                let points = dedupe(&points);
                if points.len() >= 2 {
                    strokes.push(points);
                }
            }
            cursor += glyph.advance * scale + letter_spacing;
        }
    }

    if strokes.is_empty() {
        return Ok(Vec::new());
    }

    // Chaînage par proximité : chaque tracé est pris au plus près de la
    // position courante (et retourné si son autre extrémité est plus proche).
    let mut result: Vec<Stitch> = Vec::new();
    let mut remaining: Vec<Vec<Point>> = strokes;
    let mut cursor: Option<Point> = None;
    while !remaining.is_empty() {
        let mut best: Option<(usize, f64, bool)> = None;
        for (index, stroke) in remaining.iter().enumerate() {
            let (entry, exit) = (stroke[0], stroke[stroke.len() - 1]);
            let d_entry = cursor.map(|c| distance(c, entry)).unwrap_or(0.0);
            let d_exit = cursor.map(|c| distance(c, exit)).unwrap_or(0.0);
            let (d, reversed) = if d_exit < d_entry {
                (d_exit, true)
            } else {
                (d_entry, false)
            };
            if best.map(|(_, bd, _)| d < bd).unwrap_or(true) {
                best = Some((index, d, reversed));
            }
        }
        let (index, _, reversed) = best.expect("remaining non vide");
        let mut stroke = remaining.remove(index);
        if reversed {
            stroke.reverse();
        }

        if let Some(from) = cursor {
            if distance(from, stroke[0]) > 0.15 {
                if let Ok(connector) = generate_run(&[from, stroke[0]], 1.8, color_index) {
                    result.extend(connector);
                }
            }
        }

        let stitches = emit_stroke(&stroke, style, color_index, warnings);
        if stitches.is_empty() {
            continue;
        }
        cursor = stitches.last().map(|s| (s.x, s.y));
        result.extend(stitches);
    }

    // Le générateur run pose chaque point avec la longueur du segment suivant ;
    // corrige la longueur du tout dernier point pour rester dans la plage T1.
    if let Some(last) = result.last_mut() {
        if last.length <= 0.0 && last.stitch_type == StitchType::Run {
            last.length = RUN_STITCH_MM;
        }
    }

    // Garantit la plage T1 : aucun point de lettrage sous 0,5 mm.
    result.retain(|stitch| stitch.length >= 0.5);

    // Centre le bloc sur son emprise réelle : les approches des glyphes ne sont
    // pas symétriques, un centrage sur les avances laisserait un décalage.
    if !result.is_empty() {
        let points: Vec<Point> = result.iter().map(|s| (s.x, s.y)).collect();
        let (min_x, min_y, max_x, max_y) = bounds(&points);
        let (cx, cy) = ((min_x + max_x) / 2.0, (min_y + max_y) / 2.0);
        for stitch in result.iter_mut() {
            stitch.x -= cx;
            stitch.y -= cy;
        }
    }
    Ok(result)
}

/// Largeur totale d'une ligne de texte (utile aux tests et à l'interface).
pub fn text_width_mm(text: &str, height_mm: f64, letter_spacing_mm: f64) -> f64 {
    let height = height_mm.clamp(3.0, 150.0);
    let scale = height / CAP_HEIGHT_UNITS;
    let spacing = letter_spacing_mm.clamp(-2.0, 20.0);
    text.lines()
        .map(|line| {
            let glyphs: Vec<&Glyph> = line.chars().map(glyph).collect();
            if glyphs.is_empty() {
                0.0
            } else {
                glyphs.iter().map(|g| g.advance * scale).sum::<f64>()
                    + spacing * glyphs.len().saturating_sub(1) as f64
            }
        })
        .fold(0.0, f64::max)
}

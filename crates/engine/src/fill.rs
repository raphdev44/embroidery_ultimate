//! Générateur de remplissage tatami rectangulaire (spec technique §2.2),
//! porté de `sources/engine/fill.py`.
//!
//! - longueur de point 3 mm ; espacement des rangées 0,40 mm ;
//! - décalage « brique » d'un demi-point entre deux rangées ;
//! - parcours serpentin (pas de retour en arrière en fin de rangée) ;
//! - sous-couche seulement si une dimension dépasse strictement 5 mm.

use crate::geometry::{distance, lerp, rotate};
use crate::model::{Point, Stitch, StitchType};
use crate::underlay::{
    UNDERLAY_FILL_LENGTH_MM, UNDERLAY_FILL_SPACING_MM, generate_edge_run_underlay, needs_underlay,
    underlay_angle,
};

pub const FILL_STITCH_LENGTH_MM: f64 = 3.0;
pub const FILL_SPACING_MM: f64 = 0.40;

/// Type de sous-couche demandé pour un remplissage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum UnderlayMode {
    /// Edge run sur le contour (défaut).
    #[default]
    Edge,
    /// Tatami orienté à 90° du point de couverture.
    Fill,
    /// Aucune sous-couche.
    None,
}

impl UnderlayMode {
    pub fn from_str(value: &str) -> Self {
        match value {
            "fill" => UnderlayMode::Fill,
            "none" => UnderlayMode::None,
            _ => UnderlayMode::Edge,
        }
    }
}

fn append_connector(
    stitches: &mut Vec<Stitch>,
    start: Point,
    end: Point,
    color_index: u32,
    min_gap: f64,
    jump_threshold: f64,
    max_jump: f64,
) {
    let gap = distance(start, end);
    if gap < min_gap {
        return;
    }
    if gap <= jump_threshold {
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
    let count = ((gap / max_jump).ceil() as usize).max(1);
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

/// Génère un fill tatami dans un rectangle (point de couverture + sous-couche).
pub fn generate_fill(
    width_mm: f64,
    height_mm: f64,
    angle_deg: f64,
    stitch_length: f64,
    spacing: f64,
    color_index: u32,
    underlay: UnderlayMode,
) -> Result<Vec<Stitch>, String> {
    if width_mm <= 0.0 || height_mm <= 0.0 {
        return Err("largeur et hauteur du fill doivent être > 0".to_string());
    }
    if stitch_length <= 0.0 || spacing <= 0.0 {
        return Err("longueur de point et espacement doivent être > 0".to_string());
    }

    // Rangées locales (0,0)-(largeur,hauteur), décalage brique + serpentin.
    let mut local: Vec<Point> = Vec::new();
    let mut row: usize = 0;
    let mut v = 0.0_f64;
    while v <= height_mm + 1e-9 {
        let offset = (row % 2) as f64 * (stitch_length / 2.0);
        let mut row_points: Vec<Point> = Vec::new();
        let mut u = offset;
        while u <= width_mm + 1e-9 {
            row_points.push((u, v));
            u += stitch_length;
        }
        if row % 2 == 1 {
            row_points.reverse();
        }
        local.extend(row_points);
        v += spacing;
        row += 1;
    }

    let center = (width_mm / 2.0, height_mm / 2.0);
    let cover_points: Vec<Point> = local
        .iter()
        .map(|p| rotate(*p, angle_deg, center))
        .collect();

    let present = underlay != UnderlayMode::None && needs_underlay(width_mm, height_mm);
    let mut stitches: Vec<Stitch> = Vec::new();
    if present {
        let underlay_stitches = if underlay == UnderlayMode::Fill {
            generate_fill_underlay(
                width_mm,
                height_mm,
                angle_deg,
                UNDERLAY_FILL_SPACING_MM,
                UNDERLAY_FILL_LENGTH_MM,
                color_index,
            )?
        } else {
            generate_edge_run_underlay(
                width_mm,
                height_mm,
                angle_deg,
                crate::underlay::UNDERLAY_EDGE_MARGIN_MM,
                color_index,
            )
        };
        stitches.extend(underlay_stitches.iter().cloned());

        if let (Some(last), Some(first)) = (underlay_stitches.last(), cover_points.first()) {
            append_connector(
                &mut stitches,
                (last.x, last.y),
                *first,
                color_index,
                0.5,
                2.0,
                12.0,
            );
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

/// Sous-couche tatami à 90° par rapport au fill de couverture.
pub fn generate_fill_underlay(
    width_mm: f64,
    height_mm: f64,
    cover_angle_deg: f64,
    spacing: f64,
    stitch_length: f64,
    color_index: u32,
) -> Result<Vec<Stitch>, String> {
    let mut stitches = generate_fill(
        width_mm,
        height_mm,
        underlay_angle(cover_angle_deg),
        stitch_length,
        spacing,
        color_index,
        UnderlayMode::None,
    )?;
    for s in &mut stitches {
        s.underlayer = true;
    }
    Ok(stitches)
}

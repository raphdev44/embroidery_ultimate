//! Composition d'un motif à partir d'éléments hétérogènes : formes, lettrage
//! et motifs déjà brodés, chacun avec son placement et sa couleur.
//!
//! Chaque élément est généré dans son repère local puis placé (miroir, rotation,
//! translation). Les éléments d'une même couleur sont ensuite ordonnancés par le
//! moteur commun (`compose::assemble_motif`), ce qui garantit un trajet machine
//! regroupé par couleur et sans saut inutile.
//!
//! L'échelle d'un élément de forme ou de texte est appliquée **avant** la
//! génération (les dimensions et la densité restent celles du tissu). Pour un
//! motif déjà brodé, l'échelle est géométrique : un avertissement le signale,
//! car la densité réelle du motif importé change.

use serde::Deserialize;

use crate::compensation::pull_compensation_for_width;
use crate::compose::assemble_motif;
use crate::fill::UnderlayMode;
use crate::font::{TextStyle, text_stitches};
use crate::geometry::{bounds, rotate};
use crate::model::{Motif, Point, Stitch, StitchObject, StitchType, is_underlay_fill};
use crate::polygon::fill_polygon;
use crate::presets::FabricProfile;
use crate::run::generate_run;
use crate::satin::generate_satin;
use crate::sequencing::JUMP_THRESHOLD_MM;

/// Forme ou contenu d'un élément de composition.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ElementKind {
    Rectangle {
        width_mm: f64,
        height_mm: f64,
    },
    Ellipse {
        width_mm: f64,
        height_mm: f64,
    },
    Star {
        outer_mm: f64,
        inner_ratio: f64,
        points: u32,
    },
    Frame {
        width_mm: f64,
        height_mm: f64,
        thickness_mm: f64,
    },
    Line {
        length_mm: f64,
    },
    Text {
        text: String,
        height_mm: f64,
        stroke_width_mm: f64,
        letter_spacing_mm: f64,
        style: String,
    },
    Motif {
        motif: Motif,
    },
}

/// Placement d'un élément : centre (x, y), échelle, rotation et miroirs.
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct Placement {
    pub x: f64,
    pub y: f64,
    pub scale: f64,
    pub rotation_deg: f64,
    pub mirror_x: bool,
    pub mirror_y: bool,
}

impl Default for Placement {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            scale: 1.0,
            rotation_deg: 0.0,
            mirror_x: false,
            mirror_y: false,
        }
    }
}

/// Élément de composition envoyé par l'atelier.
#[derive(Debug, Clone, Deserialize)]
pub struct CompositeElement {
    #[serde(flatten)]
    pub kind: ElementKind,
    #[serde(default)]
    pub placement: Placement,
    #[serde(default)]
    pub color_index: u32,
}

/// Résultat d'une composition.
#[derive(Debug, Clone)]
pub struct Composed {
    pub motif: Motif,
    pub warnings: Vec<String>,
    pub area_mm2: f64,
    pub element_count: usize,
}

fn clamp_size(value: f64, min: f64) -> f64 {
    if value.is_finite() {
        value.abs().max(min)
    } else {
        min
    }
}

fn rectangle_polygon(width: f64, height: f64) -> Vec<Point> {
    vec![
        (-width / 2.0, -height / 2.0),
        (width / 2.0, -height / 2.0),
        (width / 2.0, height / 2.0),
        (-width / 2.0, height / 2.0),
    ]
}

fn ellipse_polygon(width: f64, height: f64) -> Vec<Point> {
    let steps = 96;
    (0..steps)
        .map(|i| {
            let angle = i as f64 / steps as f64 * std::f64::consts::TAU;
            (width / 2.0 * angle.cos(), height / 2.0 * angle.sin())
        })
        .collect()
}

fn star_polygon(outer: f64, inner_ratio: f64, points: u32) -> Vec<Point> {
    let count = points.clamp(3, 12) as usize;
    let inner = outer * inner_ratio.clamp(0.2, 0.9);
    (0..count * 2)
        .map(|i| {
            let radius = if i % 2 == 0 { outer } else { inner };
            let angle = -std::f64::consts::FRAC_PI_2
                + i as f64 / (count * 2) as f64 * std::f64::consts::TAU;
            (radius * angle.cos(), radius * angle.sin())
        })
        .collect()
}

fn polygon_area(polygon: &[Point]) -> f64 {
    if polygon.len() < 3 {
        return 0.0;
    }
    let mut sum = 0.0;
    for i in 0..polygon.len() {
        let a = polygon[i];
        let b = polygon[(i + 1) % polygon.len()];
        sum += a.0 * b.1 - b.0 * a.1;
    }
    (sum / 2.0).abs()
}

fn fill_shape(
    polygon: &[Point],
    color_index: u32,
    fabric: &FabricProfile,
) -> Result<Vec<Stitch>, String> {
    fill_polygon(
        polygon,
        0.0,
        fabric.fill_spacing_mm,
        fabric.fill_stitch_length_mm,
        color_index,
        UnderlayMode::from_str(fabric.underlay),
    )
}

fn satin_band(
    from_a: Point,
    to_a: Point,
    from_b: Point,
    to_b: Point,
    width: f64,
    color_index: u32,
) -> Option<Vec<Stitch>> {
    let rail_a = vec![from_a, to_a];
    let rail_b = vec![from_b, to_b];
    generate_satin(&rail_a, &rail_b, Some(width), 0.40, color_index)
        .ok()
        .filter(|stitches| !stitches.is_empty())
}

fn frame_stitches(width: f64, height: f64, thickness: f64, color_index: u32) -> Vec<Vec<Stitch>> {
    let w = clamp_size(width, 2.0);
    let h = clamp_size(height, 2.0);
    let t = thickness.clamp(0.8, 4.5);
    if w <= 2.0 * t || h <= 2.0 * t {
        // Cadre trop fin pour quatre bandes : un simple contour brodé.
        let polygon = rectangle_polygon(w, h);
        let mut outline = polygon;
        outline.push(outline[0]);
        return generate_run(&outline, 2.0, color_index)
            .map(|stitches| vec![stitches])
            .unwrap_or_default();
    }

    let (left, right, top, bottom) = (-w / 2.0, w / 2.0, -h / 2.0, h / 2.0);
    let mut bands: Vec<Vec<Stitch>> = Vec::new();
    if let Some(band) = satin_band(
        (left, top),
        (right, top),
        (left, top + t),
        (right, top + t),
        t,
        color_index,
    ) {
        bands.push(band);
    }
    if let Some(band) = satin_band(
        (right, top + t),
        (right, bottom - t),
        (right - t, top + t),
        (right - t, bottom - t),
        t,
        color_index,
    ) {
        bands.push(band);
    }
    if let Some(band) = satin_band(
        (right, bottom),
        (left, bottom),
        (right, bottom - t),
        (left, bottom - t),
        t,
        color_index,
    ) {
        bands.push(band);
    }
    if let Some(band) = satin_band(
        (left, bottom - t),
        (left, top + t),
        (left + t, bottom - t),
        (left + t, top + t),
        t,
        color_index,
    ) {
        bands.push(band);
    }
    bands
}

fn element_geometry(
    kind: &ElementKind,
    color_index: u32,
    fabric: &FabricProfile,
    warnings: &mut Vec<String>,
) -> (Vec<Vec<Stitch>>, f64) {
    match kind {
        ElementKind::Rectangle {
            width_mm,
            height_mm,
        } => {
            let width = clamp_size(*width_mm, 1.0);
            let height = clamp_size(*height_mm, 1.0);
            let polygon = rectangle_polygon(width, height);
            match fill_shape(&polygon, color_index, fabric) {
                Ok(stitches) if !stitches.is_empty() => (vec![stitches], polygon_area(&polygon)),
                Ok(_) => {
                    warnings.push("Rectangle sans point : ignoré.".to_string());
                    (Vec::new(), 0.0)
                }
                Err(err) => {
                    warnings.push(format!("Remplissage du rectangle impossible : {err}"));
                    (Vec::new(), 0.0)
                }
            }
        }
        ElementKind::Ellipse {
            width_mm,
            height_mm,
        } => {
            let width = clamp_size(*width_mm, 1.0);
            let height = clamp_size(*height_mm, 1.0);
            let polygon = ellipse_polygon(width, height);
            match fill_shape(&polygon, color_index, fabric) {
                Ok(stitches) if !stitches.is_empty() => (vec![stitches], polygon_area(&polygon)),
                Ok(_) => {
                    warnings.push("Ellipse sans point : ignorée.".to_string());
                    (Vec::new(), 0.0)
                }
                Err(err) => {
                    warnings.push(format!("Remplissage de l'ellipse impossible : {err}"));
                    (Vec::new(), 0.0)
                }
            }
        }
        ElementKind::Star {
            outer_mm,
            inner_ratio,
            points,
        } => {
            let outer = clamp_size(*outer_mm, 2.0);
            let polygon = star_polygon(outer, *inner_ratio, *points);
            match fill_shape(&polygon, color_index, fabric) {
                Ok(stitches) if !stitches.is_empty() => (vec![stitches], polygon_area(&polygon)),
                Ok(_) => {
                    warnings.push("Étoile sans point : ignorée.".to_string());
                    (Vec::new(), 0.0)
                }
                Err(err) => {
                    warnings.push(format!("Remplissage de l'étoile impossible : {err}"));
                    (Vec::new(), 0.0)
                }
            }
        }
        ElementKind::Frame {
            width_mm,
            height_mm,
            thickness_mm,
        } => {
            let bands = frame_stitches(*width_mm, *height_mm, *thickness_mm, color_index);
            if bands.is_empty() {
                warnings.push("Cadre vide : ignoré.".to_string());
            }
            (bands, 0.0)
        }
        ElementKind::Line { length_mm } => {
            let length = clamp_size(*length_mm, 1.0);
            let points = vec![(-length / 2.0, 0.0), (length / 2.0, 0.0)];
            match generate_run(&points, 1.8, color_index) {
                Ok(stitches) if !stitches.is_empty() => (vec![stitches], 0.0),
                _ => {
                    warnings.push("Ligne trop courte : ignorée.".to_string());
                    (Vec::new(), 0.0)
                }
            }
        }
        ElementKind::Text {
            text,
            height_mm,
            stroke_width_mm,
            letter_spacing_mm,
            style,
        } => {
            let text_style = TextStyle {
                height_mm: height_mm.clamp(3.0, 150.0),
                stroke_width_mm: stroke_width_mm.clamp(0.8, 4.5),
                letter_spacing_mm: letter_spacing_mm.clamp(-2.0, 20.0),
                style: style.clone(),
            };
            match text_stitches(text, &text_style, color_index, warnings) {
                Ok(stitches) if !stitches.is_empty() => (vec![stitches], 0.0),
                Ok(_) => {
                    warnings.push("Lettrage vide : ignoré.".to_string());
                    (Vec::new(), 0.0)
                }
                Err(err) => {
                    warnings.push(format!("Lettrage ignoré : {err}"));
                    (Vec::new(), 0.0)
                }
            }
        }
        ElementKind::Motif { motif } => {
            if motif.stitches.is_empty() {
                warnings.push("Motif vide : ignoré.".to_string());
                return (Vec::new(), 0.0);
            }
            // Un motif peut contenir plusieurs couleurs : chaque couleur devient
            // un objet distinct pour que l'ordonnancement regroupe correctement.
            let mut groups: Vec<(u32, Vec<Stitch>)> = Vec::new();
            for stitch in &motif.stitches {
                match groups
                    .iter_mut()
                    .find(|(color, _)| *color == stitch.color_index)
                {
                    Some((_, list)) => list.push(stitch.clone()),
                    None => groups.push((stitch.color_index, vec![stitch.clone()])),
                }
            }
            let area = if motif.area_mm2 > 0.0 {
                motif.area_mm2
            } else {
                motif
                    .stitches
                    .iter()
                    .filter(|s| s.stitch_type == StitchType::Fill && !is_underlay_fill(s))
                    .map(|s| s.length * s.spacing)
                    .sum()
            };
            let stitches = groups
                .into_iter()
                .map(|(_, stitches)| stitches)
                .collect::<Vec<_>>();
            (stitches, area)
        }
    }
}

fn place_stitches(stitches: &mut [Stitch], placement: &Placement) {
    for stitch in stitches.iter_mut() {
        let mut x = stitch.x;
        let mut y = stitch.y;
        if placement.mirror_x {
            x = -x;
        }
        if placement.mirror_y {
            y = -y;
        }
        let (rx, ry) = rotate((x, y), placement.rotation_deg, (0.0, 0.0));
        stitch.x = rx + placement.x;
        stitch.y = ry + placement.y;
    }
}

fn scale_motif_stitches(stitches: &mut [Stitch], factor: f64) {
    for stitch in stitches.iter_mut() {
        stitch.x *= factor;
        stitch.y *= factor;
        stitch.length *= factor;
        stitch.jump *= factor;
        if stitch.width > 0.0 {
            stitch.width *= factor;
            stitch.pull_compensation_mm = pull_compensation_for_width(stitch.width);
        }
        stitch.spacing *= factor;
        stitch.density *= factor;
    }
}

/// Recentre l'élément entier : toutes ses bandes/couleurs partagent le même
/// décalage, sinon un cadre ou un motif multicolore se superposerait à lui-même.
fn center_groups(groups: &mut [Vec<Stitch>]) {
    let points: Vec<Point> = groups
        .iter()
        .flat_map(|group| group.iter().map(|s| (s.x, s.y)))
        .collect();
    if points.is_empty() {
        return;
    }
    let (min_x, min_y, max_x, max_y) = bounds(&points);
    let (cx, cy) = ((min_x + max_x) / 2.0, (min_y + max_y) / 2.0);
    for group in groups.iter_mut() {
        for stitch in group.iter_mut() {
            stitch.x -= cx;
            stitch.y -= cy;
        }
    }
}

fn color_of(group: &[Stitch], fallback: u32) -> u32 {
    group.first().map(|s| s.color_index).unwrap_or(fallback)
}

/// Compose les éléments en un motif ordonné.
pub fn compose(
    name: impl Into<String>,
    elements: &[CompositeElement],
    fabric: &FabricProfile,
) -> Result<Composed, String> {
    if elements.is_empty() {
        return Err(
            "La composition est vide : ajoutez au moins une forme, un texte ou un motif."
                .to_string(),
        );
    }

    let mut warnings: Vec<String> = Vec::new();
    let mut objects: Vec<StitchObject> = Vec::new();
    let mut area_mm2 = 0.0;
    let mut element_count = 0;

    for (index, element) in elements.iter().enumerate() {
        let scale = if element.placement.scale.is_finite() {
            element.placement.scale.clamp(0.1, 8.0)
        } else {
            1.0
        };
        let mut placement = element.placement.clone();
        placement.scale = scale;

        let scaled_kind = match &element.kind {
            ElementKind::Rectangle {
                width_mm,
                height_mm,
            } => ElementKind::Rectangle {
                width_mm: width_mm * scale,
                height_mm: height_mm * scale,
            },
            ElementKind::Ellipse {
                width_mm,
                height_mm,
            } => ElementKind::Ellipse {
                width_mm: width_mm * scale,
                height_mm: height_mm * scale,
            },
            ElementKind::Star {
                outer_mm,
                inner_ratio,
                points,
            } => ElementKind::Star {
                outer_mm: outer_mm * scale,
                inner_ratio: *inner_ratio,
                points: *points,
            },
            ElementKind::Frame {
                width_mm,
                height_mm,
                thickness_mm,
            } => ElementKind::Frame {
                width_mm: width_mm * scale,
                height_mm: height_mm * scale,
                thickness_mm: thickness_mm * scale,
            },
            ElementKind::Line { length_mm } => ElementKind::Line {
                length_mm: length_mm * scale,
            },
            ElementKind::Text {
                text,
                height_mm,
                stroke_width_mm,
                letter_spacing_mm,
                style,
            } => ElementKind::Text {
                text: text.clone(),
                height_mm: height_mm * scale,
                stroke_width_mm: stroke_width_mm * scale,
                letter_spacing_mm: letter_spacing_mm * scale,
                style: style.clone(),
            },
            ElementKind::Motif { motif } => ElementKind::Motif {
                motif: motif.clone(),
            },
        };

        let (mut groups, element_area) =
            element_geometry(&scaled_kind, element.color_index, fabric, &mut warnings);
        if groups.is_empty() {
            continue;
        }

        if matches!(element.kind, ElementKind::Motif { .. }) {
            if (scale - 1.0).abs() > 1e-9 {
                warnings.push(format!(
                    "Élément {} : le motif importé est mis à l'échelle géométriquement, sa densité réelle change.",
                    index + 1
                ));
            }
            center_groups(&mut groups);
            for group in groups.iter_mut() {
                if (scale - 1.0).abs() > 1e-9 {
                    scale_motif_stitches(group, scale);
                }
                place_stitches(group, &placement);
            }
            area_mm2 += element_area * scale * scale;
        } else {
            if matches!(element.kind, ElementKind::Frame { .. }) {
                if let ElementKind::Frame { thickness_mm, .. } = &element.kind {
                    if thickness_mm * scale > 4.5 {
                        warnings.push(
                            "Un cadre dépasse 4,5 mm d'épaisseur : il est ramené à la limite brodable du satin."
                                .to_string(),
                        );
                    }
                }
            }
            center_groups(&mut groups);
            for group in groups.iter_mut() {
                place_stitches(group, &placement);
            }
            area_mm2 += element_area;
        }

        for group in groups {
            let color = color_of(&group, element.color_index);
            let label = match &element.kind {
                ElementKind::Rectangle { .. } => "Rectangle",
                ElementKind::Ellipse { .. } => "Ellipse",
                ElementKind::Star { .. } => "Étoile",
                ElementKind::Frame { .. } => "Cadre",
                ElementKind::Line { .. } => "Ligne",
                ElementKind::Text { .. } => "Lettrage",
                ElementKind::Motif { .. } => "Motif",
            };
            objects.push(StitchObject::new(group, color, label));
        }
        element_count += 1;
    }

    if objects.is_empty() {
        return Err(
            "La composition ne produit aucun point : vérifiez les dimensions, le texte ou les motifs."
                .to_string(),
        );
    }

    let mut motif = assemble_motif(name, &objects, area_mm2, JUMP_THRESHOLD_MM, true);

    // L'ordonnanceur insère un connecteur RUN dès qu'un écart existe, même
    // infime : entre deux bandes de cadre, cela crée des points de 0,1 mm que
    // la machine refuserait (T1). Un déplacement sous 0,5 mm n'apporte aucune
    // couverture, on le retire sans déplacer la géométrie cousue.
    motif
        .stitches
        .retain(|stitch| stitch.stitch_type != StitchType::Run || stitch.length >= 0.5);
    motif.recompute_bounds();

    if motif.stitches.is_empty() {
        return Err(
            "La composition ne produit aucune couture exploitable : ajustez les éléments."
                .to_string(),
        );
    }

    Ok(Composed {
        motif,
        warnings,
        area_mm2,
        element_count,
    })
}

//! Affectation automatique des formes SVG en types de points (v1 déterministe).
//!
//! Règles (documentées et testées) :
//! - forme fermée dont la plus petite dimension de l'emprise est ≥ 5 mm
//!   → **fill polygonal** ;
//! - forme fermée de 1 à 5 mm d'épaisseur → **satin** (rails pris sur
//!   l'emprise, axe le plus long) ;
//! - chemin ouvert, ou forme plus fine que 1 mm → **run**.
//!
//! L'épaisseur est approximée par la plus petite dimension de la boîte
//! englobante : pas de squelette médian en v1, ni de rotation (une bande
//! diagonale est traitée comme son emprise). Les couleurs sont indexées dans
//! l'ordre de première apparition.

use serde::Serialize;

use crate::fill::UnderlayMode;
use crate::geometry::bounds;
use crate::model::{Point, StitchObject};
use crate::polygon::fill_polygon;
use crate::presets::FabricProfile;
use crate::run::generate_run;
use crate::satin::generate_satin;
use crate::svg::{Shape, Subpath};

/// Trace de l'affectation d'une forme, renvoyée à l'interface.
#[derive(Debug, Clone, Serialize)]
pub struct Assignment {
    pub element: String,
    pub stitch_type: String,
    pub color_index: u32,
    pub color: String,
    pub reason: String,
}

/// Résultat de la génération à partir d'un SVG.
#[derive(Debug, Clone)]
pub struct GeneratedArtwork {
    pub objects: Vec<StitchObject>,
    pub assignment: Vec<Assignment>,
    pub warnings: Vec<String>,
    pub area_mm2: f64,
}

fn subpath_bounds(subpath: &Subpath) -> (f64, f64, f64, f64) {
    bounds(&subpath.points)
}

fn area(bbox: (f64, f64, f64, f64)) -> f64 {
    ((bbox.2 - bbox.0) * (bbox.3 - bbox.1)).max(0.0)
}

/// Rails satin pris sur l'emprise, le long de l'axe le plus long.
fn satin_rails(bbox: (f64, f64, f64, f64)) -> (Vec<Point>, Vec<Point>, f64) {
    let (min_x, min_y, max_x, max_y) = bbox;
    let width = max_x - min_x;
    let height = max_y - min_y;
    if width >= height {
        let cy = (min_y + max_y) / 2.0;
        (
            vec![(min_x, cy - height / 2.0), (max_x, cy - height / 2.0)],
            vec![(min_x, cy + height / 2.0), (max_x, cy + height / 2.0)],
            height,
        )
    } else {
        let cx = (min_x + max_x) / 2.0;
        (
            vec![(cx - width / 2.0, min_y), (cx - width / 2.0, max_y)],
            vec![(cx + width / 2.0, min_y), (cx + width / 2.0, max_y)],
            width,
        )
    }
}

fn color_key(shape: &Shape) -> String {
    shape
        .fill
        .clone()
        .or_else(|| shape.stroke.clone())
        .unwrap_or_else(|| "#000000".to_string())
}

/// Transforme une forme en objets de points, selon la règle d'affectation v1.
pub fn assign_shape(
    shape: &Shape,
    color_index: u32,
    fabric: &FabricProfile,
    warnings: &mut Vec<String>,
) -> Vec<StitchObject> {
    let points = shape.all_points();
    if points.len() < 2 {
        warnings.push("Forme sans géométrie exploitable : ignorée.".to_string());
        return Vec::new();
    }
    let bbox = bounds(&points);
    let (min_x, min_y, max_x, max_y) = bbox;
    let thickness = (max_x - min_x).min(max_y - min_y);

    // Chemin ouvert, ou trait fin (< 1 mm) -> run.
    if !shape.all_closed() || thickness < 1.0 {
        let mut objects = Vec::new();
        for subpath in &shape.subpaths {
            match generate_run(&subpath.points, 2.0, color_index) {
                Ok(stitches) if !stitches.is_empty() => objects.push(StitchObject::new(
                    stitches,
                    color_index,
                    format!("run-{}", shape.tag),
                )),
                Ok(_) => {}
                Err(err) => warnings.push(format!("Run ignoré : {err}")),
            }
        }
        if objects.is_empty() {
            warnings.push("Chemin trop court pour être brodé : ignoré.".to_string());
        }
        return objects;
    }

    // Forme fermée épaisse (≥ 5 mm) -> fill polygonal sur le plus grand sous-chemin.
    if thickness >= 5.0 {
        let main = shape
            .subpaths
            .iter()
            .max_by(|a, b| {
                area(subpath_bounds(a))
                    .partial_cmp(&area(subpath_bounds(b)))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .expect("au moins un sous-chemin");
        if shape.subpaths.len() > 1 {
            warnings.push(
                "Forme à plusieurs sous-chemins : seul le plus grand est rempli (v1).".to_string(),
            );
        }
        let underlay = UnderlayMode::from_str(fabric.underlay);
        match fill_polygon(
            &main.points,
            0.0,
            fabric.fill_spacing_mm,
            fabric.fill_stitch_length_mm,
            color_index,
            underlay,
        ) {
            Ok(stitches) if !stitches.is_empty() => vec![StitchObject::new(
                stitches,
                color_index,
                format!("fill-{}", shape.tag),
            )],
            Ok(_) => {
                warnings.push("Remplissage vide : forme ignorée.".to_string());
                Vec::new()
            }
            Err(err) => {
                warnings.push(format!("Remplissage impossible : {err}"));
                Vec::new()
            }
        }
    } else {
        // Forme ou trait de 1 à 5 mm -> satin sur rails appariés.
        let (rail_a, rail_b, width) = satin_rails(bbox);
        match generate_satin(&rail_a, &rail_b, Some(width), 0.40, color_index) {
            Ok(stitches) if !stitches.is_empty() => vec![StitchObject::new(
                stitches,
                color_index,
                format!("satin-{}", shape.tag),
            )],
            Ok(_) => Vec::new(),
            Err(err) => {
                warnings.push(format!("Colonne satin impossible : {err}"));
                Vec::new()
            }
        }
    }
}

/// Génère les objets de points d'un artwork SVG déjà analysé.
pub fn assign_artwork(
    shapes: &[Shape],
    fabric: &FabricProfile,
    warnings: &mut Vec<String>,
) -> GeneratedArtwork {
    let mut objects = Vec::new();
    let mut assignment = Vec::new();
    let mut color_indexes: Vec<(String, u32)> = Vec::new();
    let mut area_mm2 = 0.0f64;

    for shape in shapes {
        let key = color_key(shape);
        let color_index = match color_indexes.iter().find(|(k, _)| *k == key) {
            Some((_, idx)) => *idx,
            None => {
                let idx = color_indexes.len() as u32;
                color_indexes.push((key.clone(), idx));
                idx
            }
        };

        let points = shape.all_points();
        if points.len() < 2 {
            continue;
        }
        let bbox = bounds(&points);
        let thickness = (bbox.2 - bbox.0).min(bbox.3 - bbox.1);
        let produced = assign_shape(shape, color_index, fabric, warnings);
        if produced.is_empty() {
            continue;
        }

        let (kind, reason) = if !shape.all_closed() || thickness < 1.0 {
            (
                "run",
                format!(
                    "Chemin ouvert ou trait fin ({:.1} mm) : point de liaison.",
                    thickness
                ),
            )
        } else if thickness >= 5.0 {
            area_mm2 += area(bbox);
            (
                "fill",
                format!(
                    "Forme fermée épaisse ({:.1} mm) : remplissage tatami à {:.2} mm.",
                    thickness, fabric.fill_spacing_mm
                ),
            )
        } else {
            (
                "satin",
                format!(
                    "Forme fermée de {:.1} mm d'épaisseur : colonne satin.",
                    thickness
                ),
            )
        };

        objects.extend(produced);
        assignment.push(Assignment {
            element: shape.tag.clone(),
            stitch_type: kind.to_string(),
            color_index,
            color: key,
            reason,
        });
    }

    GeneratedArtwork {
        objects,
        assignment,
        warnings: warnings.to_vec(),
        area_mm2,
    }
}

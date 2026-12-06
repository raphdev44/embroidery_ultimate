//! Modèle de points, sérialisé au même format JSON que l'oracle Python
//! (`tests/moteur/model.py`) : mêmes noms de champs, `stitch_type` en minuscules.

use serde::{Deserialize, Serialize};

/// Type de point. Les variantes correspondent à l'énumération Python.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum StitchType {
    #[default]
    Run,
    Satin,
    Fill,
    Zigzag,
    Jump,
    Trim,
}

impl StitchType {
    /// Types qui couvrent réellement du tissu (satin/fill).
    pub fn is_covering(self) -> bool {
        matches!(self, StitchType::Satin | StitchType::Fill)
    }

    pub fn as_str(self) -> &'static str {
        match self {
            StitchType::Run => "run",
            StitchType::Satin => "satin",
            StitchType::Fill => "fill",
            StitchType::Zigzag => "zigzag",
            StitchType::Jump => "jump",
            StitchType::Trim => "trim",
        }
    }
}

/// Un point (ou un saut / une coupe) du motif. Mêmes champs que l'oracle.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Stitch {
    pub x: f64,
    pub y: f64,
    /// Longueur du point en mm telle que calculée par le générateur.
    pub length: f64,
    /// Largeur de colonne (satin uniquement).
    pub width: f64,
    /// Pas entre deux rangées de remplissage (mm).
    pub spacing: f64,
    pub stitch_type: StitchType,
    /// Passe de sous-couche associée (portée par la sous-couche et la couverture).
    pub underlayer: bool,
    /// Densité du remplissage (mm).
    pub density: f64,
    /// Longueur de saut (mm).
    pub jump: f64,
    pub color_index: u32,
    pub pull_compensation_mm: f64,
}

impl Default for Stitch {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            length: 0.0,
            width: 0.0,
            spacing: 0.0,
            stitch_type: StitchType::Run,
            underlayer: false,
            density: 0.0,
            jump: 0.0,
            color_index: 0,
            pull_compensation_mm: 0.0,
        }
    }
}

impl Stitch {
    pub fn new(x: f64, y: f64, stitch_type: StitchType, color_index: u32) -> Self {
        Self {
            x,
            y,
            stitch_type,
            color_index,
            ..Self::default()
        }
    }

    pub fn point(&self) -> Point {
        (self.x, self.y)
    }
}

/// Point 2D en millimètres.
pub type Point = (f64, f64);

/// Vrai pour une passe de sous-couche tatami (et non la couverture).
///
/// Le modèle ne stocke qu'un booléen `underlayer`, porté aussi bien par la
/// sous-couche que par la couverture qu'elle accompagne. L'espacement permet
/// de distinguer les deux : une sous-couche tatami utilise 2 mm, alors que la
/// couverture reste dans 0,35–0,60 mm.
pub fn is_underlay_fill(s: &Stitch) -> bool {
    s.stitch_type == StitchType::Fill && s.underlayer && s.density >= 1.0
}

/// Motif complet (même structure que l'oracle).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Motif {
    pub name: String,
    pub stitches: Vec<Stitch>,
    pub width_mm: f64,
    pub height_mm: f64,
    pub area_mm2: f64,
    pub metadata_complete: bool,
}

impl Default for Motif {
    fn default() -> Self {
        Self {
            name: "motif".to_string(),
            stitches: Vec::new(),
            width_mm: 0.0,
            height_mm: 0.0,
            area_mm2: 0.0,
            metadata_complete: true,
        }
    }
}

impl Motif {
    pub fn new(name: impl Into<String>, stitches: Vec<Stitch>) -> Self {
        let mut motif = Self {
            name: name.into(),
            stitches,
            ..Self::default()
        };
        motif.recompute_bounds();
        motif
    }

    pub fn covering_stitches(&self) -> impl Iterator<Item = &Stitch> {
        self.stitches.iter().filter(|s| s.stitch_type.is_covering())
    }

    pub fn total_stitch_length(&self) -> f64 {
        self.stitches.iter().map(|s| s.length).sum()
    }

    /// Recalcule l'encombrement (largeur/hauteur) à partir des points.
    pub fn recompute_bounds(&mut self) {
        if self.stitches.is_empty() {
            self.width_mm = 0.0;
            self.height_mm = 0.0;
            return;
        }
        let mut min_x = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        for s in &self.stitches {
            min_x = min_x.min(s.x);
            max_x = max_x.max(s.x);
            min_y = min_y.min(s.y);
            max_y = max_y.max(s.y);
        }
        self.width_mm = max_x - min_x;
        self.height_mm = max_y - min_y;
    }
}

/// Groupe atomique de points manipulé par l'ordonnanceur.
#[derive(Debug, Clone, Default)]
pub struct StitchObject {
    pub stitches: Vec<Stitch>,
    pub color_index: u32,
    pub name: String,
}

impl StitchObject {
    pub fn new(stitches: Vec<Stitch>, color_index: u32, name: impl Into<String>) -> Self {
        Self {
            stitches,
            color_index,
            name: name.into(),
        }
    }

    pub fn entry(&self) -> Point {
        self.stitches
            .first()
            .map(|s| (s.x, s.y))
            .unwrap_or((0.0, 0.0))
    }

    pub fn exit(&self) -> Point {
        self.stitches
            .last()
            .map(|s| (s.x, s.y))
            .unwrap_or((0.0, 0.0))
    }

    pub fn len(&self) -> usize {
        self.stitches.len()
    }

    pub fn is_empty(&self) -> bool {
        self.stitches.is_empty()
    }
}

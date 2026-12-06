//! Moteur de broderie Rust — portage de l'oracle Python (`sources/engine/`).
//!
//! Aucune dépendance web ou UI : ce crate ne connaît que des points, des
//! générateurs, l'ordonnancement, l'export DST, les règles qualité et les
//! presets.

pub mod assign;
pub mod assign_bitmap;
pub mod bitmap;
pub mod compensation;
pub mod compose;
pub mod correct;
pub mod demo;
pub mod digitizer;
pub mod document;
pub mod dst;
pub mod edit;
pub mod fill;
pub mod font;
pub mod geometry;
pub mod metrics;
pub mod model;
pub mod moteur_h;
pub mod optimize;
pub mod pes;
pub mod polygon;
pub mod presets;
pub mod quality;
pub mod run;
pub mod satin;
pub mod sequencing;
pub mod svg;
pub mod underlay;

pub use digitizer::{
    CLASSIC_DIGITIZER_ID, DigitizeError, DigitizeRequest, Digitized, Digitizer, DigitizerInfo,
    DigitizerRegistry, MOTEUR_H_DIGITIZER_ID, MoteurHDigitizer, registry,
};
pub use model::{Motif, Point, Stitch, StitchObject, StitchType};

/// Version du moteur (affichée par `/api/health`).
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

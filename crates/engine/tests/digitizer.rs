//! L'interface de numérisation est remplaçable : registre, sélection et
//! implémentation classique.

use std::io::Cursor;

use broderie_engine::bitmap::BitmapOptions;
use broderie_engine::digitizer::{
    CLASSIC_DIGITIZER_ID, DigitizeError, DigitizeRequest, Digitized, Digitizer, DigitizerInfo,
    DigitizerRegistry, MOTEUR_H_DIGITIZER_ID,
};
use broderie_engine::model::{Motif, Stitch, StitchType};
use broderie_engine::presets::{default_fabric, default_machine};
use image::{ImageFormat, Rgba, RgbaImage};

const SVG_SIMPLE: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg">
  <rect x="0" y="0" width="40" height="20" fill="#ff0000"/>
</svg>"##;

fn png_fixture() -> Vec<u8> {
    let mut image = RgbaImage::from_pixel(100, 100, Rgba([0, 0, 0, 0]));
    for y in 10..90 {
        for x in 10..90 {
            image.put_pixel(x, y, Rgba([220, 40, 60, 255]));
        }
    }
    let mut bytes = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
        .expect("PNG de test");
    bytes
}

/// Implémentation minimale : preuve que le registre peut utiliser autre chose
/// que le moteur livré.
struct FakeDigitizer;

impl Digitizer for FakeDigitizer {
    fn info(&self) -> DigitizerInfo {
        DigitizerInfo {
            id: "factice",
            name: "Moteur factice",
            description: "Un seul point, pour tester la sélection.",
        }
    }

    fn digitize(&self, _request: &DigitizeRequest<'_>) -> Result<Digitized, DigitizeError> {
        Ok(Digitized {
            motif: Motif::new("Factice", vec![Stitch::new(0.0, 0.0, StitchType::Run, 0)]),
            assignment: Vec::new(),
            warnings: vec!["moteur factice".to_string()],
            source: "test",
        })
    }
}

#[test]
fn registre_livre_le_moteur_classique_par_defaut() {
    let registry = DigitizerRegistry::with_builtins();
    assert_eq!(registry.default_id(), CLASSIC_DIGITIZER_ID);
    assert_eq!(registry.default().info().id, CLASSIC_DIGITIZER_ID);
    assert_eq!(
        registry.ids(),
        vec![CLASSIC_DIGITIZER_ID, MOTEUR_H_DIGITIZER_ID]
    );
    assert!(registry.find(MOTEUR_H_DIGITIZER_ID).is_some());
}

#[test]
fn registre_refuse_un_moteur_inconnu() {
    let registry = DigitizerRegistry::with_builtins();
    let error = match registry.resolve(Some("inexistant")) {
        Ok(_) => panic!("le registre aurait dû refuser un moteur inconnu"),
        Err(error) => error,
    };
    assert!(error.message().contains("inconnu"));
    assert!(error.message().contains(CLASSIC_DIGITIZER_ID));
}

#[test]
fn un_moteur_alternatif_est_selectionnable() {
    let mut registry = DigitizerRegistry::with_builtins();
    registry.register(Box::new(FakeDigitizer));
    assert!(registry.set_default("factice"));

    let engine = registry.resolve(None).expect("moteur par défaut");
    assert_eq!(engine.info().id, "factice");
    assert_eq!(
        registry.resolve(Some("factice")).unwrap().info().id,
        "factice"
    );

    let options = BitmapOptions::default();
    let fabric = default_fabric();
    let digitized = engine
        .digitize(&DigitizeRequest {
            bytes: b"",
            bitmap_options: &options,
            fabric,
            machine: default_machine(),
        })
        .expect("numérisation factice");
    assert_eq!(digitized.motif.stitches.len(), 1);
    assert_eq!(digitized.source, "test");
}

#[test]
fn classique_numerise_un_svg() {
    let registry = DigitizerRegistry::with_builtins();
    let options = BitmapOptions::default();
    let fabric = default_fabric();
    let digitized = registry
        .default()
        .digitize(&DigitizeRequest {
            bytes: SVG_SIMPLE,
            bitmap_options: &options,
            fabric,
            machine: default_machine(),
        })
        .expect("SVG numérisé");

    assert_eq!(digitized.source, "svg");
    assert!(!digitized.motif.stitches.is_empty());
    assert!(!digitized.assignment.is_empty());
}

#[test]
fn classique_numerise_une_image_png() {
    let png = png_fixture();
    let registry = DigitizerRegistry::with_builtins();
    let options = BitmapOptions::default();
    let fabric = default_fabric();
    let digitized = registry
        .default()
        .digitize(&DigitizeRequest {
            bytes: &png,
            bitmap_options: &options,
            fabric,
            machine: default_machine(),
        })
        .expect("PNG numérisé");

    assert_eq!(digitized.source, "bitmap");
    assert!(!digitized.motif.stitches.is_empty());
    assert!(!digitized.assignment.is_empty());
}

#[test]
fn classique_refuse_un_format_inconnu() {
    let registry = DigitizerRegistry::with_builtins();
    let options = BitmapOptions::default();
    let fabric = default_fabric();
    let error = registry
        .default()
        .digitize(&DigitizeRequest {
            bytes: b"pas un artwork",
            bitmap_options: &options,
            fabric,
            machine: default_machine(),
        })
        .unwrap_err();
    assert!(error.message().contains("Format d'artwork non reconnu"));
}

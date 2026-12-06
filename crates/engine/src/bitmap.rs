//! Digitalisation d'images bitmap PNG/JPEG — v2 (BL-502, exigence SF-03.1).
//!
//! Le pipeline de segmentation est séparé de la génération de points :
//! l'image est segmentée en zones colorées, chaque zone produit ses contours
//! vectoriels (extérieurs **et trous**), puis l'affectation dédiée
//! (`crate::assign_bitmap`) transforme ces zones en points brodés.
//!
//! Choix documentés (diagnostic `DIAGNOSTIC_DIGITALISATION_BITMAP.md`) :
//! - **Lissage** : filtre médian 3×3 par canal sur l'image d'analyse réduite
//!   (plus grand côté ≤ 1200 px), une seule passe. Les pixels transparents
//!   (alpha < 128) restent transparents et sont exclus du masque.
//! - **Quantification** : conversion RGB → CIELAB D65 maison (sans dépendance),
//!   median-cut dans l'espace Lab (population), puis étiquetage au plus proche
//!   voisin Lab. La palette est triée par population décroissante ; chaque
//!   couleur affichée est la moyenne Lab du cluster reconvertie en `#rrggbb`.
//! - **Fond** : mode `none` / `auto_borders` / `color`, tolérance en distance
//!   Lab, portée `connected` (flood-fill 4-connecté depuis les bords de
//!   l'image sur la grille de labels) ou `all`, plus une liste de couleurs
//!   exclues retirées quelle que soit la portée.
//! - **Composantes** : 4-connectivité. Épaisseur = 2 × max de la transformée
//!   de distance (chamfer 3-4 en deux passes) ; allongement et angle principal
//!   par moments d'ordre 2 (PCA) ; contours extérieurs et trous conservés et
//!   associés à leur composante ; squelette (Zhang-Suen, branches < 0,8 mm
//!   élaguées) pour les traits fins, afin que le run suive l'axe médian.
//! - **Bruit** : les composantes sous `min_area_mm2` sont fusionnées dans le
//!   label voisin majoritaire quand c'est possible, sinon écartées ; chaque
//!   cas est compté dans les avertissements.
//! - **Contours** : tracé au bord des pixels, puis lissage binomial à pas
//!   sub-pixel avant Douglas-Peucker (mm). L'escalier de pixel est effacé
//!   alors que les angles réels (coins, pointes) restent nets : sans ce
//!   lissage, un contour basse résolution reste crénelé.
//!
//! La sortie `BitmapArtwork::shapes` reste un contrat compatible SVG (un
//! `Shape` par contour extérieur) ; les trous et les mesures sont transmis à
//! l'affectation via `BitmapArtwork::components`.

use std::collections::{HashMap, HashSet, VecDeque};
use std::io::Cursor;

use image::{ImageFormat, ImageReader, RgbaImage};

use crate::model::Point;
use crate::svg::{Shape, Subpath};

/// Dimension maximale d'un côté de l'image source (pixels).
pub const MAX_SOURCE_SIDE: u32 = 8_000;
/// Nombre maximal de pixels de l'image source (40 Mpx).
pub const MAX_SOURCE_PIXELS: u64 = 40_000_000;
/// Le plus grand côté de l'image d'analyse (segmentation).
pub const ANALYSIS_MAX_SIDE: u32 = 1_200;

pub const MIN_COLORS: u32 = 2;
pub const MAX_COLORS: u32 = 16;
pub const MIN_TARGET_WIDTH_MM: f64 = 20.0;
pub const MAX_TARGET_WIDTH_MM: f64 = 360.0;
pub const MIN_SIMPLIFY_MM: f64 = 0.1;
pub const MAX_SIMPLIFY_MM: f64 = 1.5;
pub const DEFAULT_MIN_AREA_MM2: f64 = 1.0;
/// Fusion des clusters Lab perceptuellement proches (distance euclidienne
/// L*a*b*) : libère des couleurs pour les teintes minoritaires et évite
/// qu'une texture de broderie ne découpe une même zone en plusieurs nuances.
pub const PALETTE_MERGE_DISTANCE: f64 = 25.0;
/// Étendue Lab minimale d'une boîte encore jugée « mixte ».
pub const MIN_SPLIT_RANGE: f64 = 12.0;

/// Tolérance par défaut du retrait de fond (distance Lab).
pub const DEFAULT_BACKGROUND_TOLERANCE: f64 = 18.0;
pub const MAX_BACKGROUND_TOLERANCE: f64 = 60.0;
/// Limite satin par défaut (mm), réglable de 3 à 12 mm.
pub const DEFAULT_SATIN_LIMIT_MM: f64 = 5.0;
pub const MIN_SATIN_LIMIT_MM: f64 = 3.0;
pub const MAX_SATIN_LIMIT_MM: f64 = 12.0;
/// Épaisseur maximale d'un trait fin piqué en run axial (mm).
pub const THIN_MAX_MM: f64 = 0.9;
/// Longueur minimale d'une branche de squelette conservée (mm).
pub const MIN_SKELETON_BRANCH_MM: f64 = 0.8;

// --- Résolution automatique du mode de digitalisation ----------------------
//
// Une image est traitée comme un réseau de traits (`lines`) si :
// - au moins 90 % des pixels opaques ont un écart max-min de canaux ≤ 24/255
//   (image quasi monochrome, typiquement un dessin au trait) ; ou
// - les deux clusters CIELAB les plus peuplés couvrent au moins 95 % des
//   pixels opaques (deux teintes seulement : trait + fond).
// Sinon elle est traitée en zones pleines.
pub const QUASI_MONO_CHANNEL_SPREAD: u8 = 24;
pub const QUASI_MONO_MIN_FRACTION: f64 = 0.90;
pub const TWO_CLUSTER_MIN_FRACTION: f64 = 0.95;
/// Au-delà de cette part de pixels opaques retirés, le fond est signalé comme
/// probablement trop large (avertissement, pas d'échec).
pub const BACKGROUND_OVERREMOVAL_FRACTION: f64 = 0.95;
/// Part minimale de pixels fins dans une composante épaisse pour la traiter
/// en tronçons le long du squelette (bande + masse) plutôt qu'en aplat global.
pub const MIXED_THIN_FRACTION: f64 = 0.25;

/// Mode de digitalisation d'une image bitmap.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DigitizeMode {
    /// Résolution automatique après quantification (défaut).
    #[default]
    Auto,
    /// Zones colorées pleines : classification par composante ou par tronçons.
    Zones,
    /// Réseau de traits : squelette, run et satin local, jamais de fill global.
    Lines,
}

impl DigitizeMode {
    pub fn as_str(self) -> &'static str {
        match self {
            DigitizeMode::Auto => "auto",
            DigitizeMode::Zones => "zones",
            DigitizeMode::Lines => "lines",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "auto" => Some(DigitizeMode::Auto),
            "zones" | "zone" => Some(DigitizeMode::Zones),
            "lines" | "lignes" | "line" => Some(DigitizeMode::Lines),
            _ => None,
        }
    }
}

/// Mode de retrait du fond.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BackgroundMode {
    /// Aucun retrait automatique du fond.
    None,
    /// Couleur dominante des pixels opaques du bord de l'image.
    #[default]
    AutoBorders,
    /// Couleur explicitement fournie.
    Color,
}

impl BackgroundMode {
    pub fn as_str(self) -> &'static str {
        match self {
            BackgroundMode::None => "none",
            BackgroundMode::AutoBorders => "auto_borders",
            BackgroundMode::Color => "color",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "none" => Some(BackgroundMode::None),
            "auto_borders" | "auto" | "borders" => Some(BackgroundMode::AutoBorders),
            "color" | "couleur" => Some(BackgroundMode::Color),
            _ => None,
        }
    }
}

/// Portée du retrait de fond.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BackgroundScope {
    /// Seules les zones de la couleur de fond reliées aux bords de l'image.
    #[default]
    Connected,
    /// Toutes les zones de la couleur de fond, où qu'elles soient.
    All,
}

impl BackgroundScope {
    pub fn as_str(self) -> &'static str {
        match self {
            BackgroundScope::Connected => "connected",
            BackgroundScope::All => "all",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "connected" | "connectees" | "connectées" => Some(BackgroundScope::Connected),
            "all" | "toutes" => Some(BackgroundScope::All),
            _ => None,
        }
    }
}

/// Réglages de la digitalisation bitmap.
#[derive(Debug, Clone, PartialEq)]
pub struct BitmapOptions {
    pub max_colors: u32,
    pub target_width_mm: f64,
    pub simplify_mm: f64,
    /// Surface minimale d'une composante conservée, en mm².
    pub min_area_mm2: f64,
    /// Limite d'épaisseur du satin (mm) ; au-delà, remplissage tatami.
    pub satin_limit_mm: f64,
    /// Mode de digitalisation demandé (`auto` par défaut).
    pub digitize_mode: DigitizeMode,
    pub background_mode: BackgroundMode,
    /// Couleur de fond explicite (obligatoire en mode `color`).
    pub background_color: Option<[u8; 3]>,
    /// Tolérance de sélection du fond, en distance Lab.
    pub background_tolerance: f64,
    /// Portée du fond ; `None` = dépend du mode résolu : `connected` en zones,
    /// `all` en mode lignes (décision PO du 06/12/2026).
    pub background_scope: Option<BackgroundScope>,
    /// Couleurs retirées quelle que soit la portée (distance Lab ≤ tolérance).
    pub exclude_colors: Vec<[u8; 3]>,
}

impl Default for BitmapOptions {
    fn default() -> Self {
        Self {
            max_colors: 8,
            target_width_mm: 100.0,
            simplify_mm: 0.4,
            min_area_mm2: DEFAULT_MIN_AREA_MM2,
            satin_limit_mm: DEFAULT_SATIN_LIMIT_MM,
            digitize_mode: DigitizeMode::Auto,
            background_mode: BackgroundMode::AutoBorders,
            background_color: None,
            background_tolerance: DEFAULT_BACKGROUND_TOLERANCE,
            background_scope: None,
            exclude_colors: Vec::new(),
        }
    }
}

impl BitmapOptions {
    /// Valide les réglages destinés à l'utilisateur.
    pub fn validate(&self) -> Result<(), String> {
        if !(MIN_COLORS..=MAX_COLORS).contains(&self.max_colors) {
            return Err(format!(
                "Le nombre de couleurs doit être compris entre {} et {}.",
                MIN_COLORS, MAX_COLORS
            ));
        }
        if !self.target_width_mm.is_finite()
            || !(MIN_TARGET_WIDTH_MM..=MAX_TARGET_WIDTH_MM).contains(&self.target_width_mm)
        {
            return Err(format!(
                "La largeur cible doit être comprise entre {} et {} mm.",
                MIN_TARGET_WIDTH_MM, MAX_TARGET_WIDTH_MM
            ));
        }
        if !self.simplify_mm.is_finite()
            || !(MIN_SIMPLIFY_MM..=MAX_SIMPLIFY_MM).contains(&self.simplify_mm)
        {
            return Err(format!(
                "La simplification doit être comprise entre {} et {} mm.",
                MIN_SIMPLIFY_MM, MAX_SIMPLIFY_MM
            ));
        }
        if !self.min_area_mm2.is_finite() || self.min_area_mm2 < 0.0 {
            return Err("La surface minimale doit être un nombre positif ou nul.".to_string());
        }
        if !self.satin_limit_mm.is_finite()
            || !(MIN_SATIN_LIMIT_MM..=MAX_SATIN_LIMIT_MM).contains(&self.satin_limit_mm)
        {
            return Err(format!(
                "La limite satin doit être comprise entre {} et {} mm.",
                MIN_SATIN_LIMIT_MM, MAX_SATIN_LIMIT_MM
            ));
        }
        if !self.background_tolerance.is_finite()
            || !(0.0..=MAX_BACKGROUND_TOLERANCE).contains(&self.background_tolerance)
        {
            return Err(format!(
                "La tolérance du fond doit être comprise entre 0 et {}.",
                MAX_BACKGROUND_TOLERANCE
            ));
        }
        if self.background_mode == BackgroundMode::Color && self.background_color.is_none() {
            return Err(
                "Le mode de fond « couleur » exige une couleur de fond (#rrggbb).".to_string(),
            );
        }
        Ok(())
    }
}

/// Une composante connexe d'une couleur, avec ses mesures et sa géométrie.
#[derive(Debug, Clone)]
pub struct BitmapComponent {
    /// Indice de la couleur dans la palette (ordre de population).
    pub label: u8,
    pub color: [u8; 3],
    /// Contour extérieur simplifié, en mm, fermé (sans point dupliqué).
    pub outer: Vec<Point>,
    /// Trous (contre-contours) simplifiés, en mm, fermés.
    pub holes: Vec<Vec<Point>>,
    /// Épaisseur locale = 2 × plus grand rayon inscrit (mm).
    pub thickness_mm: f64,
    /// Aire réelle de la composante (mm²).
    pub area_mm2: f64,
    /// Allongement = racine du rapport des valeurs propres (≥ 1).
    pub elongation: f64,
    /// Angle principal des moments (degrés, 0..180).
    pub angle_deg: f64,
    /// Axes médians (traits fins, ou tronçons d'une forme mixte) en mm,
    /// branches de moins de 0,8 mm élaguées et polylignes simplifiées.
    pub skeleton: Vec<Vec<Point>>,
    /// Épaisseur locale (mm) de chaque point du squelette, même longueur que
    /// `skeleton` (2 × transformée de distance, lissée à l'affectation).
    pub skeleton_thickness: Vec<Vec<f64>>,
    /// Part des pixels de la composante dont l'épaisseur locale est ≤ 0,9 mm.
    pub thin_fraction: f64,
}

/// Résumé du retrait de fond, exposé avec le résultat de segmentation.
#[derive(Debug, Clone, PartialEq)]
pub struct BackgroundRemoval {
    /// Mode demandé (`none`, `auto_borders`, `color`).
    pub mode: BackgroundMode,
    /// Portée effectivement appliquée (résolue depuis le mode si absente).
    pub scope: BackgroundScope,
    /// Couleur de référence détectée ou fournie, en sRGB.
    pub color: Option<[u8; 3]>,
    /// Nombre de pixels opaques retirés (fond et couleurs exclues).
    pub removed_pixels: usize,
    /// Nombre de pixels opaques avant retrait.
    pub opaque_pixels: usize,
    /// Part des pixels opaques retirés (0..1).
    pub removed_fraction: f64,
}

impl BackgroundRemoval {
    /// Vrai si un retrait était demandé (fond ou couleurs exclues).
    pub fn requested(&self) -> bool {
        self.mode != BackgroundMode::None || self.removed_pixels > 0
    }

    /// Résumé lisible en français, ajouté aux avertissements de la réponse.
    pub fn summary(&self) -> String {
        let scope = match self.scope {
            BackgroundScope::Connected => "connectée aux bords",
            BackgroundScope::All => "toutes zones de la couleur",
        };
        let color = self
            .color
            .map(rgb_hex)
            .unwrap_or_else(|| "couleurs exclues".to_string());
        format!(
            "Fond retiré : {color}, portée {scope}, {:.1} % des pixels opaques.",
            self.removed_fraction * 100.0
        )
    }
}

/// Résultat vectoriel d'une image bitmap.
#[derive(Debug, Clone)]
pub struct BitmapArtwork {
    /// Un `Shape` par contour extérieur (compatibilité du contrat SVG).
    pub shapes: Vec<Shape>,
    /// Composantes filtrées et mesurées, transmises à l'affectation bitmap.
    pub components: Vec<BitmapComponent>,
    pub warnings: Vec<String>,
    pub width_mm: f64,
    pub height_mm: f64,
    pub source_kind: String,
    /// Mode de digitalisation effectivement appliqué (`auto` résolu).
    pub digitize_mode: DigitizeMode,
    /// Couleur de fond retirée, portée et part des pixels opaques.
    pub background_removal: BackgroundRemoval,
}

/// Valide les dimensions avant tout décodage complet (protection mémoire).
pub fn validate_source_dimensions(width: u32, height: u32) -> Result<(), String> {
    if width == 0 || height == 0 {
        return Err(
            "Image vide : la largeur et la hauteur doivent être supérieures à zéro.".into(),
        );
    }
    if width > MAX_SOURCE_SIDE || height > MAX_SOURCE_SIDE {
        return Err(format!(
            "Image trop grande : chaque côté est limité à {} px.",
            MAX_SOURCE_SIDE
        ));
    }
    if u64::from(width) * u64::from(height) > MAX_SOURCE_PIXELS {
        return Err(format!(
            "Image trop grande : la limite est de {} millions de pixels.",
            MAX_SOURCE_PIXELS / 1_000_000
        ));
    }
    Ok(())
}

fn format_name(format: ImageFormat) -> &'static str {
    match format {
        ImageFormat::Png => "PNG",
        ImageFormat::Jpeg => "JPEG",
        _ => "image",
    }
}

fn decode_error(format: ImageFormat) -> String {
    format!(
        "Image {} illisible ou corrompue : vérifiez le fichier et réessayez.",
        format_name(format)
    )
}

/// Analyse une image PNG ou JPEG et renvoie ses zones vectorielles.
pub fn parse_bitmap(bytes: &[u8], options: &BitmapOptions) -> Result<BitmapArtwork, String> {
    options.validate()?;

    let format = image::guess_format(bytes).map_err(|_| {
        "Format d'image non reconnu : importez un PNG ou un JPEG valide.".to_string()
    })?;
    if !matches!(format, ImageFormat::Png | ImageFormat::Jpeg) {
        return Err(format!(
            "Format {} non pris en charge : importez un PNG ou un JPEG.",
            format_name(format)
        ));
    }

    // Les dimensions sont lues dans l'en-tête avant de décoder l'image entière.
    let reader = ImageReader::with_format(Cursor::new(bytes), format);
    let (source_width, source_height) =
        reader.into_dimensions().map_err(|_| decode_error(format))?;
    validate_source_dimensions(source_width, source_height)?;

    let decoded =
        image::load_from_memory_with_format(bytes, format).map_err(|_| decode_error(format))?;
    let image = decoded.to_rgba8();
    let analysis = resize_for_analysis(image);
    let width = analysis.width() as usize;
    let height = analysis.height() as usize;
    let scale = options.target_width_mm / width as f64;
    let height_mm = height as f64 * scale;

    let pixels = median_filter(&analysis);
    if pixels.iter().all(Option::is_none) {
        return Err(
            "Aucune zone opaque exploitable : l'image est entièrement transparente.".to_string(),
        );
    }

    let (palette, mut labels) = quantize(&pixels, width, height, options.max_colors);
    let mut warnings = Vec::new();
    let digitize_mode = resolve_digitize_mode(&pixels, &labels, options.digitize_mode);
    let background_removal = remove_background(
        &mut labels,
        width,
        height,
        &palette,
        options,
        digitize_mode,
        &mut warnings,
    );
    if background_removal.removed_pixels > 0 {
        warnings.push(background_removal.summary());
    }

    // Fusion des micro-composantes dans le label voisin majoritaire (3 passes
    // au plus), puis recomposition ; rien n'est abandonné silencieusement.
    let mut merged = 0usize;
    let mut discarded = 0usize;
    for _ in 0..3 {
        let components = components_of(&labels, width, height);
        let small: Vec<(i16, Vec<usize>)> = components
            .into_iter()
            .filter(|component| {
                component.pixels.len() as f64 * scale * scale < options.min_area_mm2
            })
            .map(|component| (component.label, component.pixels))
            .collect();
        if small.is_empty() {
            break;
        }
        for (label, pixels) in small {
            let Some(first) = pixels.first().copied() else {
                continue;
            };
            if labels[first] != label {
                continue;
            }
            let mut counts: HashMap<i16, usize> = HashMap::new();
            for &index in &pixels {
                let (x, y) = (index % width, index / width);
                for (nx, ny) in neighbors4(x, y, width, height) {
                    let other = labels[ny * width + nx];
                    if other >= 0 && other != label {
                        *counts.entry(other).or_default() += 1;
                    }
                }
            }
            let target = counts
                .into_iter()
                .max_by(|(label_a, count_a), (label_b, count_b)| {
                    count_a.cmp(count_b).then_with(|| label_b.cmp(label_a))
                })
                .map(|(label, _)| label);
            match target {
                Some(target) => {
                    for &index in &pixels {
                        labels[index] = target;
                    }
                    merged += 1;
                }
                None => {
                    for &index in &pixels {
                        labels[index] = -1;
                    }
                    discarded += 1;
                }
            }
        }
    }

    let raw = components_of(&labels, width, height);
    let mut components: Vec<BitmapComponent> = Vec::new();
    for component in raw {
        let area_mm2 = component.pixels.len() as f64 * scale * scale;
        if area_mm2 < options.min_area_mm2 {
            discarded += 1;
            continue;
        }
        let geometry = analyze_component(
            &component.pixels,
            width,
            height,
            scale,
            options.simplify_mm,
            options.satin_limit_mm,
            digitize_mode,
        );
        if geometry.outer.len() < 3 {
            discarded += 1;
            continue;
        }
        let color = palette
            .get(component.label as usize)
            .map(|entry| entry.rgb)
            .unwrap_or([0, 0, 0]);
        components.push(BitmapComponent {
            label: component.label as u8,
            color,
            outer: geometry.outer,
            holes: geometry.holes,
            thickness_mm: geometry.thickness_mm,
            area_mm2,
            elongation: geometry.elongation,
            angle_deg: geometry.angle_deg,
            skeleton: geometry.skeleton,
            skeleton_thickness: geometry.skeleton_thickness,
            thin_fraction: geometry.thin_fraction,
        });
    }

    // Tri stable : population de palette puis aire décroissante.
    components.sort_by(|a, b| {
        a.label.cmp(&b.label).then_with(|| {
            b.area_mm2
                .partial_cmp(&a.area_mm2)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
    });

    if merged > 0 {
        warnings.push(format!(
            "{} micro-zone(s) de moins de {:.1} mm² fusionnée(s) dans une zone voisine.",
            merged, options.min_area_mm2
        ));
    }
    if discarded > 0 {
        warnings.push(format!(
            "{} micro-zone(s) écartée(s) comme bruit (moins de {:.1} mm²).",
            discarded, options.min_area_mm2
        ));
    }
    if components.is_empty() {
        return Err(
            "Aucune zone exploitable dans cette image : essayez une image plus contrastée ou diminuez la surface minimale."
                .to_string(),
        );
    }

    let shapes: Vec<Shape> = components
        .iter()
        .map(|component| Shape {
            tag: "bitmap".to_string(),
            subpaths: vec![Subpath {
                points: component.outer.clone(),
                closed: true,
            }],
            fill: Some(rgb_hex(component.color)),
            stroke: None,
            stroke_width: None,
        })
        .collect();

    Ok(BitmapArtwork {
        shapes,
        components,
        warnings,
        width_mm: options.target_width_mm,
        height_mm,
        source_kind: format_name(format).to_string(),
        digitize_mode,
        background_removal,
    })
}

fn resize_for_analysis(image: RgbaImage) -> RgbaImage {
    let (width, height) = image.dimensions();
    let longest = width.max(height);
    if longest <= ANALYSIS_MAX_SIDE {
        return image;
    }
    let ratio = f64::from(ANALYSIS_MAX_SIDE) / f64::from(longest);
    let new_width = (f64::from(width) * ratio).round().max(1.0) as u32;
    let new_height = (f64::from(height) * ratio).round().max(1.0) as u32;
    image::imageops::resize(
        &image,
        new_width,
        new_height,
        image::imageops::FilterType::Triangle,
    )
}

fn opaque_rgb(pixel: &image::Rgba<u8>) -> Option<[u8; 3]> {
    let alpha = pixel[3];
    if alpha < 128 {
        return None;
    }
    if alpha == 255 {
        return Some([pixel[0], pixel[1], pixel[2]]);
    }
    let alpha = f64::from(alpha) / 255.0;
    let blend = |value: u8| -> u8 {
        (f64::from(value) * alpha + 255.0 * (1.0 - alpha))
            .round()
            .clamp(0.0, 255.0) as u8
    };
    Some([blend(pixel[0]), blend(pixel[1]), blend(pixel[2])])
}

/// Filtre médian 3×3 par canal ; la transparence du pixel central est conservée.
fn median_filter(image: &RgbaImage) -> Vec<Option<[u8; 3]>> {
    let width = image.width() as i64;
    let height = image.height() as i64;
    let mut out = Vec::with_capacity((width * height) as usize);
    for y in 0..height {
        for x in 0..width {
            if opaque_rgb(image.get_pixel(x as u32, y as u32)).is_none() {
                out.push(None);
                continue;
            }
            let mut channels: [Vec<u8>; 3] = [Vec::new(), Vec::new(), Vec::new()];
            for dy in -1..=1 {
                for dx in -1..=1 {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx < 0 || ny < 0 || nx >= width || ny >= height {
                        continue;
                    }
                    if let Some(rgb) = opaque_rgb(image.get_pixel(nx as u32, ny as u32)) {
                        for channel in 0..3 {
                            channels[channel].push(rgb[channel]);
                        }
                    }
                }
            }
            let median = |values: &mut Vec<u8>| -> u8 {
                values.sort_unstable();
                values[values.len() / 2]
            };
            out.push(Some([
                median(&mut channels[0]),
                median(&mut channels[1]),
                median(&mut channels[2]),
            ]));
        }
    }
    out
}

// --- CIELAB D65 (conversion maison, sans dépendance) -----------------------

fn srgb_to_linear(value: u8) -> f64 {
    let v = f64::from(value) / 255.0;
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb(value: f64) -> u8 {
    let v = value.clamp(0.0, 1.0);
    let encoded = if v <= 0.003_130_8 {
        12.92 * v
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    };
    (encoded * 255.0).round().clamp(0.0, 255.0) as u8
}

/// Conversion sRGB (D65) → CIELAB.
pub fn rgb_to_lab(rgb: [u8; 3]) -> [f64; 3] {
    let r = srgb_to_linear(rgb[0]);
    let g = srgb_to_linear(rgb[1]);
    let b = srgb_to_linear(rgb[2]);
    let x = (0.412_456_4 * r + 0.357_576_1 * g + 0.180_437_5 * b) / 0.950_47;
    let y = 0.212_672_9 * r + 0.715_152_2 * g + 0.072_175_0 * b;
    let z = (0.019_333_9 * r + 0.119_192_0 * g + 0.950_304_1 * b) / 1.088_83;
    let f = |t: f64| {
        if t > 216.0 / 24_389.0 {
            t.cbrt()
        } else {
            (24_389.0 / 27.0 * t + 16.0) / 116.0
        }
    };
    let (fx, fy, fz) = (f(x), f(y), f(z));
    [116.0 * fy - 16.0, 500.0 * (fx - fy), 200.0 * (fy - fz)]
}

/// Conversion CIELAB → sRGB (D65), bornée à l'espace d'affichage.
pub fn lab_to_rgb(lab: [f64; 3]) -> [u8; 3] {
    let fy = (lab[0] + 16.0) / 116.0;
    let fx = fy + lab[1] / 500.0;
    let fz = fy - lab[2] / 200.0;
    let finv = |t: f64| {
        let cube = t * t * t;
        if cube > 216.0 / 24_389.0 {
            cube
        } else {
            (116.0 * t - 16.0) / (24_389.0 / 27.0)
        }
    };
    let x = finv(fx) * 0.950_47;
    let y = finv(fy);
    let z = finv(fz) * 1.088_83;
    let r = 3.240_454_2 * x - 1.537_138_5 * y - 0.498_531_4 * z;
    let g = -0.969_266_0 * x + 1.876_010_8 * y + 0.041_556_0 * z;
    let b = 0.055_643_4 * x - 0.204_025_9 * y + 1.057_225_2 * z;
    [linear_to_srgb(r), linear_to_srgb(g), linear_to_srgb(b)]
}

fn lab_distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// Couleur de palette avec ses coordonnées Lab.
#[derive(Debug, Clone)]
struct PaletteColor {
    rgb: [u8; 3],
    lab: [f64; 3],
}

#[derive(Debug, Clone)]
struct LabEntry {
    rgb: [u8; 3],
    lab: [f64; 3],
    count: u32,
}

#[derive(Debug, Clone)]
struct ColorBox {
    entries: Vec<LabEntry>,
    population: u64,
}

impl ColorBox {
    fn new(entries: Vec<LabEntry>) -> Self {
        let population = entries.iter().map(|entry| u64::from(entry.count)).sum();
        Self {
            entries,
            population,
        }
    }

    fn average_lab(&self) -> [f64; 3] {
        let mut sums = [0.0f64; 3];
        for entry in &self.entries {
            for channel in 0..3 {
                sums[channel] += entry.lab[channel] * f64::from(entry.count);
            }
        }
        let population = self.population.max(1) as f64;
        [
            sums[0] / population,
            sums[1] / population,
            sums[2] / population,
        ]
    }

    fn split(&self) -> Option<(Self, Self)> {
        if self.entries.len() < 2 {
            return None;
        }
        let mut ranges = [(0.0f64, 0.0f64); 3];
        for channel in 0..3 {
            let mut min = f64::INFINITY;
            let mut max = f64::NEG_INFINITY;
            for entry in &self.entries {
                min = min.min(entry.lab[channel]);
                max = max.max(entry.lab[channel]);
            }
            ranges[channel] = (min, max);
        }
        let channel = (0..3)
            .max_by(|a, b| {
                (ranges[*a].1 - ranges[*a].0)
                    .partial_cmp(&(ranges[*b].1 - ranges[*b].0))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .unwrap_or(0);

        let mut entries = self.entries.clone();
        entries.sort_by(|a, b| {
            a.lab[channel]
                .partial_cmp(&b.lab[channel])
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.rgb.cmp(&b.rgb))
        });
        let half = self.population / 2;
        let mut accumulated = 0u64;
        let mut split_index = 1usize;
        for (index, entry) in entries.iter().enumerate() {
            accumulated += u64::from(entry.count);
            if accumulated >= half {
                split_index = (index + 1).clamp(1, entries.len() - 1);
                break;
            }
        }
        let right = entries.split_off(split_index);
        if entries.is_empty() || right.is_empty() {
            return None;
        }
        Some((Self::new(entries), Self::new(right)))
    }

    /// Étendue Lab maximale (un des trois canaux) de la boîte.
    fn max_range(&self) -> f64 {
        let mut max_range = 0.0f64;
        for channel in 0..3 {
            let mut min = f64::INFINITY;
            let mut max = f64::NEG_INFINITY;
            for entry in &self.entries {
                min = min.min(entry.lab[channel]);
                max = max.max(entry.lab[channel]);
            }
            max_range = max_range.max(max - min);
        }
        max_range
    }
}

fn median_cut(entries: Vec<LabEntry>, max_colors: u32) -> Vec<ColorBox> {
    let target = max_colors.max(1) as usize;
    let mut boxes = vec![ColorBox::new(entries)];
    while boxes.len() < target {
        let candidate = boxes
            .iter()
            .enumerate()
            // Une boîte déjà perceptuellement uniforme n'a pas besoin d'être
            // découpée : on réserve les couleurs aux zones encore mixtes
            // (une teinte minoritaire comme le jaune garde ainsi sa place).
            .filter(|(_, b)| b.entries.len() > 1 && b.max_range() > MIN_SPLIT_RANGE)
            // Score population x étendue : une teinte minoritaire mais bien
            // séparée (jaune du centre, par exemple) obtient sa propre boîte
            // au lieu d'être absorbée par une grande zone texturée.
            .max_by(|(a_index, a), (b_index, b)| {
                // Priorité aux boîtes encore mixtes, sans ignorer leur poids :
                // l'exposant 1/4 empêche une grande zone texturée de consommer
                // toutes les couleurs au détriment d'une teinte minoritaire.
                let score_a = a.max_range() * (a.population as f64).powf(0.25);
                let score_b = b.max_range() * (b.population as f64).powf(0.25);
                score_a
                    .partial_cmp(&score_b)
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then_with(|| b_index.cmp(a_index))
            })
            .map(|(index, _)| index);
        let Some(index) = candidate else {
            break;
        };
        let Some((left, right)) = boxes[index].split() else {
            break;
        };
        boxes[index] = left;
        boxes.push(right);
    }
    boxes.sort_by(|a, b| {
        b.population.cmp(&a.population).then_with(|| {
            a.average_lab()[0]
                .partial_cmp(&b.average_lab()[0])
                .unwrap_or(std::cmp::Ordering::Equal)
        })
    });
    boxes
}

/// Complète la palette (médian-cut) par les teintes les plus éloignées de
/// l'histogramme, puis raffine les centres par k-moyennes pondérées en Lab.
/// Une teinte minoritaire mais bien séparée (jaune d'un cœur de fleur) obtient
/// ainsi sa propre couleur au lieu d'être noyée dans une grande zone texturée.
fn refine_palette(
    entries: &[LabEntry],
    mut palette: Vec<[f64; 3]>,
    target: usize,
) -> Vec<[f64; 3]> {
    let mut distances: Vec<f64> = entries
        .iter()
        .map(|entry| {
            palette
                .iter()
                .map(|seed| lab_distance(entry.lab, *seed))
                .fold(f64::INFINITY, f64::min)
        })
        .collect();
    while palette.len() < target {
        let Some((index, _)) = entries
            .iter()
            .enumerate()
            .max_by(|(a_index, _), (b_index, _)| {
                distances[*a_index]
                    .partial_cmp(&distances[*b_index])
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then_with(|| b_index.cmp(a_index))
            })
        else {
            break;
        };
        if distances[index] <= 1e-9 {
            break;
        }
        let seed = entries[index].lab;
        palette.push(seed);
        for (entry, distance) in entries.iter().zip(distances.iter_mut()) {
            *distance = distance.min(lab_distance(entry.lab, seed));
        }
    }
    for _ in 0..6 {
        let mut sums = vec![[0.0f64; 3]; palette.len()];
        let mut weights = vec![0u64; palette.len()];
        for entry in entries {
            let nearest = palette
                .iter()
                .enumerate()
                .min_by(|(_, a), (_, b)| {
                    lab_distance(entry.lab, **a)
                        .partial_cmp(&lab_distance(entry.lab, **b))
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .map(|(index, _)| index)
                .unwrap_or(0);
            for channel in 0..3 {
                sums[nearest][channel] += entry.lab[channel] * f64::from(entry.count);
            }
            weights[nearest] += u64::from(entry.count);
        }
        for (index, palette_color) in palette.iter_mut().enumerate() {
            if weights[index] > 0 {
                for channel in 0..3 {
                    palette_color[channel] = sums[index][channel] / weights[index] as f64;
                }
            }
        }
    }
    palette
}

/// Fusionne les couleurs de palette à moins de `threshold` de distance Lab,
/// en pondérant par la population réelle de chaque couleur.
fn merge_close_palette(palette: &mut Vec<[f64; 3]>, weights: &mut Vec<u64>, threshold: f64) {
    loop {
        let mut best: Option<(usize, usize, f64)> = None;
        for i in 0..palette.len() {
            for j in (i + 1)..palette.len() {
                let distance = lab_distance(palette[i], palette[j]);
                if distance <= threshold
                    && best
                        .map(|(_, _, best_distance)| distance < best_distance)
                        .unwrap_or(true)
                {
                    best = Some((i, j, distance));
                }
            }
        }
        let Some((i, j, _)) = best else {
            break;
        };
        let (keep, into) = if weights[i] >= weights[j] {
            (i, j)
        } else {
            (j, i)
        };
        let total = (weights[keep] + weights[into]).max(1) as f64;
        for channel in 0..3 {
            palette[keep][channel] = (palette[keep][channel] * weights[keep] as f64
                + palette[into][channel] * weights[into] as f64)
                / total;
        }
        weights[keep] += weights[into];
        palette.remove(into);
        weights.remove(into);
    }
}

fn quantize(
    pixels: &[Option<[u8; 3]>],
    width: usize,
    height: usize,
    max_colors: u32,
) -> (Vec<PaletteColor>, Vec<i16>) {
    let mut counts: HashMap<[u8; 3], u32> = HashMap::new();
    for rgb in pixels.iter().flatten() {
        *counts.entry(*rgb).or_default() += 1;
    }
    let mut entries: Vec<LabEntry> = counts
        .into_iter()
        .map(|(rgb, count)| LabEntry {
            rgb,
            lab: rgb_to_lab(rgb),
            count,
        })
        .collect();
    entries.sort_by_key(|entry| entry.rgb);

    let target = max_colors.max(1) as usize;
    let boxes = median_cut(entries.clone(), max_colors);
    let mut palette_lab: Vec<[f64; 3]> = boxes.iter().map(ColorBox::average_lab).collect();
    palette_lab = refine_palette(&entries, palette_lab, target);
    let mut palette_weights = vec![0u64; palette_lab.len()];
    for entry in &entries {
        if let Some((index, _)) = palette_lab.iter().enumerate().min_by(|(_, a), (_, b)| {
            lab_distance(entry.lab, **a)
                .partial_cmp(&lab_distance(entry.lab, **b))
                .unwrap_or(std::cmp::Ordering::Equal)
        }) {
            palette_weights[index] += u64::from(entry.count);
        }
    }
    merge_close_palette(
        &mut palette_lab,
        &mut palette_weights,
        PALETTE_MERGE_DISTANCE,
    );
    let palette: Vec<PaletteColor> = palette_lab
        .iter()
        .map(|lab| PaletteColor {
            rgb: lab_to_rgb(*lab),
            lab: *lab,
        })
        .collect();

    let mut labels: Vec<i16> = pixels
        .iter()
        .map(|pixel| match pixel {
            None => -1,
            Some(rgb) => {
                let lab = rgb_to_lab(*rgb);
                let mut best = 0usize;
                let mut best_distance = f64::INFINITY;
                for (index, entry) in palette.iter().enumerate() {
                    let distance = lab_distance(lab, entry.lab);
                    if distance < best_distance {
                        best_distance = distance;
                        best = index;
                    }
                }
                best as i16
            }
        })
        .collect();
    // Une passe de majorité 3x3 sur la grille de labels absorbe les liserés
    // d'anti-aliasing (1-2 px) dans la zone voisine majoritaire.
    for _ in 0..2 {
        majority_filter(&mut labels, width, height);
    }
    (palette, labels)
}

fn majority_filter(labels: &mut [i16], width: usize, height: usize) {
    let original = labels.to_vec();
    for y in 0..height {
        for x in 0..width {
            let center = original[y * width + x];
            if center < 0 {
                continue;
            }
            let mut counts: HashMap<i16, usize> = HashMap::new();
            for dy in -1i32..=1 {
                for dx in -1i32..=1 {
                    let nx = x as i32 + dx;
                    let ny = y as i32 + dy;
                    if nx < 0 || ny < 0 || nx >= width as i32 || ny >= height as i32 {
                        continue;
                    }
                    let label = original[ny as usize * width + nx as usize];
                    if label >= 0 {
                        *counts.entry(label).or_default() += 1;
                    }
                }
            }
            let center_count = counts.get(&center).copied().unwrap_or(0);
            let best = counts
                .iter()
                .max_by(|(label_a, count_a), (label_b, count_b)| {
                    count_a.cmp(count_b).then_with(|| label_b.cmp(label_a))
                })
                .map(|(label, _)| *label);
            if let Some(best) = best {
                if counts.get(&best).copied().unwrap_or(0) > center_count {
                    labels[y * width + x] = best;
                }
            }
        }
    }
}

fn neighbors4(x: usize, y: usize, width: usize, height: usize) -> Vec<(usize, usize)> {
    let mut out = Vec::with_capacity(4);
    if x > 0 {
        out.push((x - 1, y));
    }
    if x + 1 < width {
        out.push((x + 1, y));
    }
    if y > 0 {
        out.push((x, y - 1));
    }
    if y + 1 < height {
        out.push((x, y + 1));
    }
    out
}

/// Résout le mode automatique après quantification.
///
/// `lines` si au moins 90 % des pixels opaques ont un écart max-min de canaux
/// ≤ 24/255, ou si les deux clusters CIELAB les plus peuplés couvrent au moins
/// 95 % des pixels opaques. Sinon `zones`.
fn resolve_digitize_mode(
    pixels: &[Option<[u8; 3]>],
    labels: &[i16],
    requested: DigitizeMode,
) -> DigitizeMode {
    if requested != DigitizeMode::Auto {
        return requested;
    }
    let mut opaque = 0usize;
    let mut quasi_monochrome = 0usize;
    let mut counts: HashMap<i16, usize> = HashMap::new();
    for (pixel, label) in pixels.iter().zip(labels.iter()) {
        let Some(rgb) = pixel else { continue };
        if *label < 0 {
            continue;
        }
        opaque += 1;
        let max = *rgb.iter().max().unwrap_or(&0);
        let min = *rgb.iter().min().unwrap_or(&0);
        if max - min <= QUASI_MONO_CHANNEL_SPREAD {
            quasi_monochrome += 1;
        }
        *counts.entry(*label).or_default() += 1;
    }
    if opaque == 0 {
        return DigitizeMode::Zones;
    }
    if quasi_monochrome as f64 / opaque as f64 >= QUASI_MONO_MIN_FRACTION {
        return DigitizeMode::Lines;
    }
    let mut populations: Vec<usize> = counts.into_values().collect();
    populations.sort_unstable_by(|a, b| b.cmp(a));
    let top_two: usize = populations.iter().take(2).sum();
    if top_two as f64 / opaque as f64 >= TWO_CLUSTER_MIN_FRACTION {
        return DigitizeMode::Lines;
    }
    DigitizeMode::Zones
}

/// Retire le fond et les couleurs exclues ; renvoie le résumé du retrait.
fn remove_background(
    labels: &mut [i16],
    width: usize,
    height: usize,
    palette: &[PaletteColor],
    options: &BitmapOptions,
    digitize_mode: DigitizeMode,
    warnings: &mut Vec<String>,
) -> BackgroundRemoval {
    // La portée par défaut dépend du mode résolu (décision PO 06/12/2026) :
    // zones pleines -> zones reliées aux bords ; traits -> toute la couleur.
    let scope = options.background_scope.unwrap_or(match digitize_mode {
        DigitizeMode::Lines => BackgroundScope::All,
        _ => BackgroundScope::Connected,
    });
    let opaque_pixels = labels.iter().filter(|label| **label >= 0).count();
    let mut removed_labels = vec![false; palette.len()];
    let mut excluded_labels = vec![false; palette.len()];

    for &color in &options.exclude_colors {
        let lab = rgb_to_lab(color);
        let mut matched = false;
        for (index, entry) in palette.iter().enumerate() {
            if lab_distance(lab, entry.lab) <= options.background_tolerance {
                excluded_labels[index] = true;
                matched = true;
            }
        }
        if !matched && !palette.is_empty() {
            warnings.push(format!(
                "Couleur exclue {} : aucune zone à moins de {:.0} de distance Lab.",
                rgb_hex(color),
                options.background_tolerance
            ));
        }
    }

    // Les couleurs exclues sont retirées quelle que soit la portée du fond.
    let mut removed = 0usize;
    for label in labels.iter_mut() {
        if *label >= 0
            && excluded_labels
                .get(*label as usize)
                .copied()
                .unwrap_or(false)
        {
            *label = -1;
            removed += 1;
        }
    }

    // Couleur de référence du fond : couleur explicite, ou moyenne du cluster
    // dominant parmi les pixels opaques du bord de l'image.
    let reference: Option<(Option<[f64; 3]>, [u8; 3])> = match options.background_mode {
        BackgroundMode::None => None,
        BackgroundMode::Color => options
            .background_color
            .map(|rgb| (Some(rgb_to_lab(rgb)), rgb)),
        BackgroundMode::AutoBorders => {
            let mut counts: HashMap<i16, usize> = HashMap::new();
            let border = |x: usize, y: usize, counts: &mut HashMap<i16, usize>| {
                let label = labels[y * width + x];
                if label >= 0 {
                    *counts.entry(label).or_default() += 1;
                }
            };
            for x in 0..width {
                border(x, 0, &mut counts);
                if height > 1 {
                    border(x, height - 1, &mut counts);
                }
            }
            for y in 0..height {
                if width > 1 {
                    border(width - 1, y, &mut counts);
                }
                border(0, y, &mut counts);
            }
            counts
                .into_iter()
                .max_by_key(|(label, count)| (*count, *label))
                .and_then(|(label, _)| palette.get(label as usize).map(|entry| (None, entry.rgb)))
        }
    };

    let has_reference = reference.is_some();
    if let Some((explicit_lab, rgb)) = reference {
        let reference_lab = explicit_lab.unwrap_or_else(|| rgb_to_lab(rgb));
        for (index, entry) in palette.iter().enumerate() {
            if lab_distance(reference_lab, entry.lab) <= options.background_tolerance {
                removed_labels[index] = true;
            }
        }
    }

    let is_removed =
        |label: i16| label >= 0 && removed_labels.get(label as usize).copied().unwrap_or(false);

    if scope == BackgroundScope::All {
        for label in labels.iter_mut() {
            if is_removed(*label) {
                *label = -1;
                removed += 1;
            }
        }
    } else {
        let mut queue: VecDeque<(usize, usize)> = VecDeque::new();
        let mut visited = vec![false; width * height];
        let push =
            |x: usize, y: usize, queue: &mut VecDeque<(usize, usize)>, visited: &mut Vec<bool>| {
                let index = y * width + x;
                if !visited[index] && is_removed(labels[index]) {
                    visited[index] = true;
                    queue.push_back((x, y));
                }
            };
        for x in 0..width {
            push(x, 0, &mut queue, &mut visited);
            if height > 1 {
                push(x, height - 1, &mut queue, &mut visited);
            }
        }
        for y in 0..height {
            if width > 1 {
                push(width - 1, y, &mut queue, &mut visited);
            }
            push(0, y, &mut queue, &mut visited);
        }
        while let Some((x, y)) = queue.pop_front() {
            labels[y * width + x] = -1;
            removed += 1;
            for (nx, ny) in neighbors4(x, y, width, height) {
                let index = ny * width + nx;
                if !visited[index] && is_removed(labels[index]) {
                    visited[index] = true;
                    queue.push_back((nx, ny));
                }
            }
        }
    }

    let requested =
        options.background_mode != BackgroundMode::None || !options.exclude_colors.is_empty();
    if requested && removed == 0 {
        if has_reference {
            warnings.push(format!(
                "Le fond demandé n'a retiré aucune zone : vérifiez la couleur de référence et la tolérance ({:.0}).",
                options.background_tolerance
            ));
        } else {
            warnings.push(
                "Le retrait demandé n'a retiré aucune zone : vérifiez les couleurs exclues et la tolérance."
                    .to_string(),
            );
        }
    }
    let removed_fraction = if opaque_pixels > 0 {
        removed as f64 / opaque_pixels as f64
    } else {
        0.0
    };
    if removed_fraction > BACKGROUND_OVERREMOVAL_FRACTION {
        warnings.push(format!(
            "Presque tout a été retiré ({:.1} % des pixels opaques) : vérifiez la tolérance ({:.0}) et la couleur de fond.",
            removed_fraction * 100.0,
            options.background_tolerance
        ));
    }
    BackgroundRemoval {
        mode: options.background_mode,
        scope,
        color: reference.map(|(_, rgb)| rgb),
        removed_pixels: removed,
        opaque_pixels,
        removed_fraction,
    }
}

struct RawComponent {
    label: i16,
    pixels: Vec<usize>,
}

fn components_of(labels: &[i16], width: usize, height: usize) -> Vec<RawComponent> {
    let mut visited = vec![false; labels.len()];
    let mut components = Vec::new();
    for start in 0..labels.len() {
        let label = labels[start];
        if label < 0 || visited[start] {
            continue;
        }
        let mut pixels = Vec::new();
        let mut queue = VecDeque::new();
        visited[start] = true;
        queue.push_back(start);
        while let Some(index) = queue.pop_front() {
            pixels.push(index);
            let (x, y) = (index % width, index / width);
            for (nx, ny) in neighbors4(x, y, width, height) {
                let next = ny * width + nx;
                if !visited[next] && labels[next] == label {
                    visited[next] = true;
                    queue.push_back(next);
                }
            }
        }
        components.push(RawComponent { label, pixels });
    }
    components
}

struct ComponentGeometry {
    outer: Vec<Point>,
    holes: Vec<Vec<Point>>,
    thickness_mm: f64,
    elongation: f64,
    angle_deg: f64,
    skeleton: Vec<Vec<Point>>,
    skeleton_thickness: Vec<Vec<f64>>,
    thin_fraction: f64,
}

/// Allongement minimal d'une forme mixte (bande fine + masse) traitée en
/// tronçons de squelette plutôt qu'en aplat global.
pub const MIXED_MIN_ELONGATION: f64 = 1.2;

#[allow(clippy::too_many_arguments)]
fn analyze_component(
    pixels: &[usize],
    width: usize,
    _height: usize,
    scale: f64,
    simplify_mm: f64,
    satin_limit_mm: f64,
    digitize_mode: DigitizeMode,
) -> ComponentGeometry {
    let mut min_x = usize::MAX;
    let mut min_y = usize::MAX;
    let mut max_x = 0usize;
    let mut max_y = 0usize;
    for &index in pixels {
        let (x, y) = (index % width, index / width);
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
    }
    let local_width = max_x - min_x + 1;
    let local_height = max_y - min_y + 1;
    let mut mask = vec![false; local_width * local_height];
    for &index in pixels {
        let (x, y) = (index % width, index / width);
        mask[(y - min_y) * local_width + (x - min_x)] = true;
    }

    // La transformée de distance est calculée sur un masque bordé d'un pixel de
    // fond : sans cette bordure, les pixels du bord de la boîte englobante
    // n'auraient pas de voisin de fond et l'épaisseur serait surestimée.
    let padded_width = local_width + 2;
    let padded_height = local_height + 2;
    let mut padded = vec![false; padded_width * padded_height];
    for y in 0..local_height {
        for x in 0..local_width {
            padded[(y + 1) * padded_width + (x + 1)] = mask[y * local_width + x];
        }
    }
    let distance = chamfer_distance(&padded, padded_width, padded_height);
    let max_distance = distance.iter().copied().max().unwrap_or(0) as f64 / 3.0;
    let thickness_mm = 2.0 * max_distance * scale;

    let (elongation, angle_deg) = principal_axes(pixels, width);

    // Part des pixels dont l'épaisseur locale (2 × distance) est ≤ 0,9 mm :
    // un tronc fin dans une feuille épaisse donne une part élevée, un aplat
    // homogène une part faible (seule la bordure est fine).
    let mut thin_pixels = 0usize;
    for &index in pixels {
        let (x, y) = (index % width, index / width);
        let local = distance[(y - min_y + 1) * padded_width + (x - min_x + 1)];
        if 2.0 * (local as f64) / 3.0 * scale <= THIN_MAX_MM {
            thin_pixels += 1;
        }
    }
    let thin_fraction = thin_pixels as f64 / pixels.len().max(1) as f64;

    let (outer_contours, hole_contours) = trace_contours(&mask, local_width, local_height);
    let to_mm = |point: (f64, f64)| -> Point {
        (
            (point.0 + min_x as f64) * scale,
            (point.1 + min_y as f64) * scale,
        )
    };

    // Un trait plus fin que 2,5 pixels perdrait son épaisseur au lissage : sa
    // géométrie est conservée telle quelle (rails satin et axe médian exacts).
    let smooth_pixel_mm = if thickness_mm >= 2.5 * scale {
        scale
    } else {
        0.0
    };

    let mut outer: Vec<Point> = Vec::new();
    let mut best_area = 0.0;
    for contour in outer_contours {
        let points: Vec<Point> = contour.into_iter().map(to_mm).collect();
        let refined = refine_contour(&points, smooth_pixel_mm, simplify_mm);
        let area = polygon_area(&refined).abs();
        if refined.len() >= 3 && area > best_area {
            best_area = area;
            outer = refined;
        }
    }

    let mut holes = Vec::new();
    for contour in hole_contours {
        let points: Vec<Point> = contour.into_iter().map(to_mm).collect();
        let refined = refine_contour(&points, smooth_pixel_mm, simplify_mm);
        if refined.len() >= 3 && polygon_area(&refined).abs() >= 0.2 {
            holes.push(refined);
        }
    }

    // Le squelette est calculé pour les traits fins (run axial), en mode
    // lignes pour toutes les composantes, et pour une forme épaisse allongée
    // qui contient une part significative de pixels fins (forme mixte).
    let needs_skeleton = digitize_mode == DigitizeMode::Lines
        || thickness_mm <= THIN_MAX_MM
        || (thickness_mm > satin_limit_mm
            && elongation >= MIXED_MIN_ELONGATION
            && thin_fraction >= MIXED_THIN_FRACTION);
    let (skeleton, skeleton_thickness) = if needs_skeleton {
        skeleton_paths(
            &mask,
            local_width,
            local_height,
            scale,
            min_x,
            min_y,
            simplify_mm,
            &distance,
            padded_width,
        )
    } else {
        (Vec::new(), Vec::new())
    };

    ComponentGeometry {
        outer,
        holes,
        thickness_mm,
        elongation,
        angle_deg,
        skeleton,
        skeleton_thickness,
        thin_fraction,
    }
}

/// Transformée de distance approchée (chamfer 3-4, deux passes).
fn chamfer_distance(mask: &[bool], width: usize, height: usize) -> Vec<u32> {
    const FAR: u32 = u32::MAX / 4;
    let mut distance = vec![0u32; mask.len()];
    for (index, inside) in mask.iter().enumerate() {
        distance[index] = if *inside { FAR } else { 0 };
    }
    for y in 0..height {
        for x in 0..width {
            let index = y * width + x;
            if distance[index] == 0 {
                continue;
            }
            let mut best = distance[index];
            if y > 0 {
                best = best.min(distance[(y - 1) * width + x].saturating_add(3));
                if x > 0 {
                    best = best.min(distance[(y - 1) * width + x - 1].saturating_add(4));
                }
                if x + 1 < width {
                    best = best.min(distance[(y - 1) * width + x + 1].saturating_add(4));
                }
            }
            if x > 0 {
                best = best.min(distance[y * width + x - 1].saturating_add(3));
            }
            distance[index] = best;
        }
    }
    for y in (0..height).rev() {
        for x in (0..width).rev() {
            let index = y * width + x;
            if distance[index] == 0 {
                continue;
            }
            let mut best = distance[index];
            if y + 1 < height {
                best = best.min(distance[(y + 1) * width + x].saturating_add(3));
                if x > 0 {
                    best = best.min(distance[(y + 1) * width + x - 1].saturating_add(4));
                }
                if x + 1 < width {
                    best = best.min(distance[(y + 1) * width + x + 1].saturating_add(4));
                }
            }
            if x + 1 < width {
                best = best.min(distance[y * width + x + 1].saturating_add(3));
            }
            distance[index] = best;
        }
    }
    distance
}

/// Allongement et angle principal par moments d'ordre 2 (PCA).
fn principal_axes(pixels: &[usize], width: usize) -> (f64, f64) {
    if pixels.len() < 2 {
        return (1.0, 0.0);
    }
    let n = pixels.len() as f64;
    let mut sum_x = 0.0;
    let mut sum_y = 0.0;
    for &index in pixels {
        sum_x += (index % width) as f64 + 0.5;
        sum_y += (index / width) as f64 + 0.5;
    }
    let mean_x = sum_x / n;
    let mean_y = sum_y / n;
    let mut cxx = 0.0;
    let mut cyy = 0.0;
    let mut cxy = 0.0;
    for &index in pixels {
        let dx = (index % width) as f64 + 0.5 - mean_x;
        let dy = (index / width) as f64 + 0.5 - mean_y;
        cxx += dx * dx;
        cyy += dy * dy;
        cxy += dx * dy;
    }
    cxx /= n;
    cyy /= n;
    cxy /= n;
    let trace = cxx + cyy;
    let discriminant = ((cxx - cyy) / 2.0).powi(2) + cxy * cxy;
    let root = discriminant.max(0.0).sqrt();
    let major = trace / 2.0 + root;
    let minor = (trace / 2.0 - root).max(1e-9);
    let elongation = (major / minor).sqrt().clamp(1.0, 100.0);
    let mut angle = 0.5 * (2.0 * cxy).atan2(cxx - cyy).to_degrees();
    if angle < 0.0 {
        angle += 180.0;
    }
    (elongation, angle)
}

/// Trace les contours d'un masque local : extérieurs (aire signée > 0) et trous.
fn trace_contours(
    mask: &[bool],
    width: usize,
    height: usize,
) -> (Vec<Vec<(f64, f64)>>, Vec<Vec<(f64, f64)>>) {
    let mut edges: Vec<((usize, usize), (usize, usize))> = Vec::new();
    let index = |x: usize, y: usize| y * width + x;
    for y in 0..height {
        for x in 0..width {
            if !mask[index(x, y)] {
                continue;
            }
            if y == 0 || !mask[index(x, y - 1)] {
                edges.push(((x, y), (x + 1, y)));
            }
            if x + 1 == width || !mask[index(x + 1, y)] {
                edges.push(((x + 1, y), (x + 1, y + 1)));
            }
            if y + 1 == height || !mask[index(x, y + 1)] {
                edges.push(((x + 1, y + 1), (x, y + 1)));
            }
            if x == 0 || !mask[index(x - 1, y)] {
                edges.push(((x, y + 1), (x, y)));
            }
        }
    }

    let mut outgoing: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
    for (edge_index, (start, _)) in edges.iter().enumerate() {
        outgoing.entry(*start).or_default().push(edge_index);
    }
    let mut used = vec![false; edges.len()];
    let mut outer = Vec::new();
    let mut holes = Vec::new();

    for first in 0..edges.len() {
        if used[first] {
            continue;
        }
        let start = edges[first].0;
        let mut current = first;
        let mut points: Vec<(f64, f64)> = Vec::new();
        let mut closed = false;
        for _ in 0..=edges.len() {
            if used[current] {
                break;
            }
            used[current] = true;
            let (from, to) = edges[current];
            points.push((from.0 as f64, from.1 as f64));
            if to == start {
                closed = true;
                break;
            }
            let Some(candidates) = outgoing.get(&to) else {
                break;
            };
            let Some(next) = candidates.iter().copied().find(|edge| !used[*edge]) else {
                break;
            };
            current = next;
        }
        if !closed || points.len() < 3 {
            continue;
        }
        if signed_area(&points) > 1e-9 {
            outer.push(points);
        } else if signed_area(&points) < -1e-9 {
            holes.push(points);
        }
    }
    (outer, holes)
}

fn signed_area(points: &[(f64, f64)]) -> f64 {
    if points.len() < 3 {
        return 0.0;
    }
    let mut sum = 0.0;
    for index in 0..points.len() {
        let (x1, y1) = points[index];
        let (x2, y2) = points[(index + 1) % points.len()];
        sum += x1 * y2 - x2 * y1;
    }
    sum / 2.0
}

fn polygon_area(points: &[(f64, f64)]) -> f64 {
    signed_area(points)
}

fn perpendicular_distance(point: (f64, f64), start: (f64, f64), end: (f64, f64)) -> f64 {
    let dx = end.0 - start.0;
    let dy = end.1 - start.1;
    let norm = dx.hypot(dy);
    if norm <= 1e-12 {
        return (point.0 - start.0).hypot(point.1 - start.1);
    }
    ((point.0 - start.0) * dy - (point.1 - start.1) * dx).abs() / norm
}

fn simplify_open(points: &[(f64, f64)], tolerance: f64) -> Vec<(f64, f64)> {
    if points.len() <= 2 || tolerance <= 0.0 {
        return points.to_vec();
    }
    let mut keep = vec![false; points.len()];
    keep[0] = true;
    keep[points.len() - 1] = true;
    douglas_peucker(points, 0, points.len() - 1, tolerance, &mut keep);
    points
        .iter()
        .enumerate()
        .filter_map(|(index, point)| keep[index].then_some(*point))
        .collect()
}

fn douglas_peucker(
    points: &[(f64, f64)],
    start: usize,
    end: usize,
    tolerance: f64,
    keep: &mut [bool],
) {
    if end <= start + 1 {
        return;
    }
    let mut farthest = start;
    let mut max_distance = 0.0;
    for index in start + 1..end {
        let distance = perpendicular_distance(points[index], points[start], points[end]);
        if distance > max_distance {
            max_distance = distance;
            farthest = index;
        }
    }
    if max_distance > tolerance {
        keep[farthest] = true;
        douglas_peucker(points, start, farthest, tolerance, keep);
        douglas_peucker(points, farthest, end, tolerance, keep);
    }
}

/// Simplifie un contour fermé en deux chaînes ouvertes (point de départ conservé).
fn simplify_closed(points: &[(f64, f64)], tolerance: f64) -> Vec<(f64, f64)> {
    if points.len() <= 3 || tolerance <= 0.0 {
        return points.to_vec();
    }
    let mut split = 0usize;
    let mut farthest = 0.0;
    for (index, point) in points.iter().enumerate().skip(1) {
        let distance = (point.0 - points[0].0).hypot(point.1 - points[0].1);
        if distance > farthest {
            farthest = distance;
            split = index;
        }
    }
    if split == 0 || split + 1 >= points.len() {
        return points.to_vec();
    }

    let mut first = simplify_open(&points[..=split], tolerance);
    let mut second_points = points[split..].to_vec();
    second_points.push(points[0]);
    let mut second = simplify_open(&second_points, tolerance);
    if first.len() > 1 {
        first.pop();
    }
    if second.len() > 1 {
        second.pop();
    }
    first.extend(second);
    if first.len() < 3 {
        points.to_vec()
    } else {
        first
    }
}

/// Ré-échantillonne un contour fermé (dernier point implicite) à `count`
/// points régulièrement espacés le long de son périmètre.
fn resample_closed_contour(points: &[(f64, f64)], count: usize) -> Vec<(f64, f64)> {
    let n = points.len();
    if n < 2 {
        return points.to_vec();
    }
    let mut cumulative = Vec::with_capacity(n + 1);
    cumulative.push(0.0);
    for index in 0..n {
        let a = points[index];
        let b = points[(index + 1) % n];
        let last = cumulative[index];
        cumulative.push(last + (b.0 - a.0).hypot(b.1 - a.1));
    }
    let total = *cumulative.last().unwrap();
    if total <= 1e-9 {
        return points.to_vec();
    }
    let count = count.max(4);
    let mut out = Vec::with_capacity(count);
    let mut segment = 0usize;
    for index in 0..count {
        let target = total * index as f64 / count as f64;
        while segment + 1 < n && cumulative[segment + 1] < target {
            segment += 1;
        }
        let length = cumulative[segment + 1] - cumulative[segment];
        let t = if length <= 0.0 {
            0.0
        } else {
            ((target - cumulative[segment]) / length).clamp(0.0, 1.0)
        };
        let a = points[segment];
        let b = points[(segment + 1) % n];
        out.push((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
    }
    out
}

/// Lisse un contour tracé au bord des pixels avant sa simplification.
///
/// Le tracé binaire produit un escalier d'amplitude ≈ 0,5 pixel : Douglas-Peucker
/// seul ne peut pas l'effacer quand le pixel vaut plusieurs dixièmes de
/// millimètre (image de petite taille ou grande largeur cible), d'où des
/// contours crénelés qui s'écartent de la forme d'origine. On ré-échantillonne
/// le contour à pas sub-pixel, on épingle les angles réels (un point dont
/// l'écart au segment ±3 px dépasse un demi-pixel : coin, pointe) puis on
/// applique un lissage binomial en laissant ces angles fixes. L'escalier
/// disparaît, les coins restent nets, et la forme se referme sur elle-même.
fn refine_contour(raw: &[(f64, f64)], pixel_mm: f64, simplify_mm: f64) -> Vec<(f64, f64)> {
    let mut closed: Vec<(f64, f64)> = Vec::with_capacity(raw.len());
    for point in raw {
        let duplicate = closed
            .last()
            .map(|last| (last.0 - point.0).hypot(last.1 - point.1) < 1e-9)
            .unwrap_or(false);
        if !duplicate {
            closed.push(*point);
        }
    }
    if closed.len() > 1 {
        let first = closed[0];
        let last = closed[closed.len() - 1];
        if (first.0 - last.0).hypot(first.1 - last.1) < 1e-9 {
            closed.pop();
        }
    }
    if closed.len() < 8 || pixel_mm <= 0.0 {
        return simplify_closed(&closed, simplify_mm);
    }
    let tolerance = (simplify_mm * 0.5).clamp(0.08, 0.6);

    let perimeter: f64 = (0..closed.len())
        .map(|index| {
            let a = closed[index];
            let b = closed[(index + 1) % closed.len()];
            (b.0 - a.0).hypot(b.1 - a.1)
        })
        .sum();
    if perimeter <= 1e-9 {
        return closed;
    }
    let step = (pixel_mm * 0.5).clamp(0.02, 0.25);
    let count = (perimeter / step).round().clamp(16.0, 6_000.0) as usize;
    let samples = resample_closed_contour(&closed, count);
    let n = samples.len();
    if n < 8 {
        return simplify_closed(&closed, tolerance);
    }

    // Fenêtre d'angle ≈ 3 px de part et d'autre : un cran d'escalier dévie de
    // moins d'un demi-pixel de la corde, un vrai coin de deux à trois pixels.
    let window = ((3.0 * pixel_mm) / step).round().clamp(2.0, 24.0) as usize;
    let corner_threshold = (0.75 * pixel_mm).max(0.12);
    let mut pinned = vec![false; n];
    for index in 0..n {
        let a = samples[(index + n - window) % n];
        let b = samples[(index + window) % n];
        let deviation = perpendicular_distance(samples[index], a, b);
        pinned[index] = deviation > corner_threshold;
    }

    let mut current = samples;
    for _ in 0..4 {
        let previous = current.clone();
        for index in 0..n {
            if pinned[index] {
                continue;
            }
            let before = previous[(index + n - 1) % n];
            let after = previous[(index + 1) % n];
            let middle = previous[index];
            current[index] = (
                (before.0 + 2.0 * middle.0 + after.0) / 4.0,
                (before.1 + 2.0 * middle.1 + after.1) / 4.0,
            );
        }
    }

    let simplified = simplify_closed(&current, tolerance);
    if simplified.len() >= 3 {
        simplified
    } else {
        simplify_closed(&closed, tolerance)
    }
}

// --- Squelette (Zhang-Suen + élagage + vectorisation) ----------------------

fn skeleton_neighbors(
    mask: &[bool],
    width: usize,
    height: usize,
    x: usize,
    y: usize,
) -> Vec<(usize, usize)> {
    let has = |dx: i64, dy: i64| -> bool {
        let nx = x as i64 + dx;
        let ny = y as i64 + dy;
        if nx < 0 || ny < 0 || nx >= width as i64 || ny >= height as i64 {
            return false;
        }
        mask[ny as usize * width + nx as usize]
    };
    let mut out = Vec::with_capacity(8);
    for (dx, dy) in [
        (-1i64, -1i64),
        (0, -1),
        (1, -1),
        (1, 0),
        (1, 1),
        (0, 1),
        (-1, 1),
        (-1, 0),
    ] {
        if !has(dx, dy) {
            continue;
        }
        // Un voisin diagonal déjà relié par les deux voisins orthogonaux est
        // un redoublement d'escalier : il ne crée pas une jonction réelle.
        if dx != 0 && dy != 0 && has(dx, 0) && has(0, dy) {
            continue;
        }
        let nx = (x as i64 + dx) as usize;
        let ny = (y as i64 + dy) as usize;
        out.push((nx, ny));
    }
    out
}

fn thin(mask: &[bool], width: usize, height: usize) -> Vec<bool> {
    let mut image = mask.to_vec();
    loop {
        let mut changed = false;
        for step in 0..2 {
            let mut remove = Vec::new();
            for y in 1..height.saturating_sub(1) {
                for x in 1..width.saturating_sub(1) {
                    if !image[y * width + x] {
                        continue;
                    }
                    let p2 = image[(y - 1) * width + x] as u8;
                    let p3 = image[(y - 1) * width + x + 1] as u8;
                    let p4 = image[y * width + x + 1] as u8;
                    let p5 = image[(y + 1) * width + x + 1] as u8;
                    let p6 = image[(y + 1) * width + x] as u8;
                    let p7 = image[(y + 1) * width + x - 1] as u8;
                    let p8 = image[y * width + x - 1] as u8;
                    let p9 = image[(y - 1) * width + x - 1] as u8;
                    let neighbors = [p2, p3, p4, p5, p6, p7, p8, p9];
                    let count: u8 = neighbors.iter().sum();
                    if !(2..=6).contains(&count) {
                        continue;
                    }
                    let sequence = [p2, p3, p4, p5, p6, p7, p8, p9, p2];
                    let transitions = sequence
                        .windows(2)
                        .filter(|w| w[0] == 0 && w[1] == 1)
                        .count();
                    if transitions != 1 {
                        continue;
                    }
                    let keep = if step == 0 {
                        p2 * p4 * p6 == 0 && p4 * p6 * p8 == 0
                    } else {
                        p2 * p4 * p8 == 0 && p2 * p6 * p8 == 0
                    };
                    if keep {
                        remove.push(y * width + x);
                    }
                }
            }
            if remove.is_empty() {
                continue;
            }
            changed = true;
            for index in remove {
                image[index] = false;
            }
        }
        if !changed {
            break;
        }
    }
    image
}

/// Vectorise un squelette en polylignes (branches puis boucles).
fn trace_skeleton(mask: &[bool], width: usize, height: usize) -> Vec<Vec<(usize, usize)>> {
    let mut used_edges: HashSet<(usize, usize)> = HashSet::new();
    let mut paths: Vec<Vec<(usize, usize)>> = Vec::new();
    let edge_key = |a: (usize, usize), b: (usize, usize)| -> (usize, usize) {
        let key_a = a.1 * width + a.0;
        let key_b = b.1 * width + b.0;
        (key_a.min(key_b), key_a.max(key_b))
    };

    for y in 0..height {
        for x in 0..width {
            if !mask[y * width + x] {
                continue;
            }
            let start = (x, y);
            let neighbors = skeleton_neighbors(mask, width, height, x, y);
            if neighbors.len() == 2 {
                continue;
            }
            for neighbor in neighbors {
                let key = edge_key(start, neighbor);
                if used_edges.contains(&key) {
                    continue;
                }
                used_edges.insert(key);
                let mut path = vec![start];
                let mut prev = start;
                let mut current = neighbor;
                loop {
                    path.push(current);
                    let next_neighbors =
                        skeleton_neighbors(mask, width, height, current.0, current.1);
                    if next_neighbors.len() != 2 {
                        break;
                    }
                    let next = next_neighbors
                        .into_iter()
                        .find(|candidate| *candidate != prev)
                        .unwrap_or(prev);
                    let key = edge_key(current, next);
                    if used_edges.contains(&key) {
                        break;
                    }
                    used_edges.insert(key);
                    prev = current;
                    current = next;
                }
                if path.len() >= 2 {
                    paths.push(path);
                }
            }
        }
    }

    // Boucles restantes : uniquement les cycles dont aucune arête n'est utilisée.
    for y in 0..height {
        for x in 0..width {
            let index = y * width + x;
            if !mask[index] {
                continue;
            }
            let neighbors = skeleton_neighbors(mask, width, height, x, y);
            if neighbors.len() != 2 {
                continue;
            }
            let start = (x, y);
            if used_edges.contains(&edge_key(start, neighbors[0]))
                || used_edges.contains(&edge_key(start, neighbors[1]))
            {
                continue;
            }
            let mut path = vec![start];
            let mut prev = start;
            let mut current = neighbors[0];
            let mut closed = false;
            loop {
                path.push(current);
                used_edges.insert(edge_key(prev, current));
                if current == start {
                    closed = true;
                    break;
                }
                let candidates = skeleton_neighbors(mask, width, height, current.0, current.1);
                if candidates.len() != 2 {
                    break;
                }
                let Some(next) = candidates.into_iter().find(|candidate| *candidate != prev) else {
                    break;
                };
                if used_edges.contains(&edge_key(current, next)) {
                    break;
                }
                prev = current;
                current = next;
            }
            if closed && path.len() >= 4 {
                paths.push(path);
            }
        }
    }
    paths
}

#[allow(clippy::too_many_arguments)]
fn skeleton_paths(
    mask: &[bool],
    width: usize,
    height: usize,
    scale: f64,
    offset_x: usize,
    offset_y: usize,
    _simplify_mm: f64,
    distance: &[u32],
    padded_width: usize,
) -> (Vec<Vec<Point>>, Vec<Vec<f64>>) {
    // L'amincissement doit voir un bord de fond : un masque plein collé à sa
    // boîte englobante n'aurait aucun pixel de bord supprimable (Zhang-Suen
    // ne retire que les contours). On travaille donc sur le masque bordé d'un
    // pixel de fond, déjà utilisé par la transformée de distance.
    let padded_height = height + 2;
    let mut padded = vec![false; padded_width * padded_height];
    for y in 0..height {
        for x in 0..width {
            padded[(y + 1) * padded_width + (x + 1)] = mask[y * width + x];
        }
    }
    let thinned = thin(&padded, padded_width, padded_height);
    let raw_paths = trace_skeleton(&thinned, padded_width, padded_height);
    let mut paths: Vec<(Vec<Point>, Vec<f64>)> = Vec::new();
    for path in raw_paths {
        let points: Vec<Point> = path
            .iter()
            .map(|(x, y)| {
                (
                    (*x as f64 - 1.0 + 0.5 + offset_x as f64) * scale,
                    (*y as f64 - 1.0 + 0.5 + offset_y as f64) * scale,
                )
            })
            .collect();
        // Épaisseur locale = 2 × transformée de distance au pixel du squelette
        // (coordonnées déjà dans le masque bordé).
        let thickness: Vec<f64> = path
            .iter()
            .map(|(x, y)| {
                let index = y * padded_width + x;
                2.0 * (distance.get(index).copied().unwrap_or(0) as f64) / 3.0 * scale
            })
            .collect();
        // Les points du squelette restent au pas du pixel : simplifier la
        // polyligne avant de lire l'épaisseur effacerait la transition entre
        // un tronc fin et une masse épaisse (la classification par tronçons
        // s'appuie sur ce profil).
        let length: f64 = points
            .windows(2)
            .map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1))
            .sum();
        if points.len() >= 2 && length >= MIN_SKELETON_BRANCH_MM {
            paths.push((points, thickness));
        }
    }
    let merged = merge_paths(paths, 2.0 * scale);
    let mut skeleton = Vec::with_capacity(merged.len());
    let mut skeleton_thickness = Vec::with_capacity(merged.len());
    for (points, thickness) in merged {
        skeleton.push(points);
        skeleton_thickness.push(thickness);
    }
    (skeleton, skeleton_thickness)
}

/// Recoud les fragments séparés par les nœuds du squelette (jonctions en
/// escalier) en polylignes continues, sans déplacer aucun point.
fn merge_paths(
    mut paths: Vec<(Vec<Point>, Vec<f64>)>,
    tolerance: f64,
) -> Vec<(Vec<Point>, Vec<f64>)> {
    let mut merged: Vec<(Vec<Point>, Vec<f64>)> = Vec::new();
    while let Some(mut current) = paths.pop() {
        loop {
            let Some(end) = current.0.last().copied() else {
                break;
            };
            let mut best: Option<(usize, bool, f64)> = None;
            for (index, other) in paths.iter().enumerate() {
                if other.0.len() < 2 {
                    continue;
                }
                for (at_start, point) in [(true, other.0[0]), (false, other.0[other.0.len() - 1])] {
                    let d = (point.0 - end.0).hypot(point.1 - end.1);
                    if d <= tolerance && best.map(|(_, _, best_d)| d < best_d).unwrap_or(true) {
                        best = Some((index, at_start, d));
                    }
                }
            }
            let Some((index, at_start, _)) = best else {
                break;
            };
            let mut other = paths.remove(index);
            if !at_start {
                other.0.reverse();
                other.1.reverse();
            }
            current.0.extend(other.0.into_iter().skip(1));
            current.1.extend(other.1.into_iter().skip(1));
        }
        merged.push(current);
    }
    merged
}

fn rgb_hex(color: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", color[0], color[1], color[2])
}

/// Analyse une couleur `#rrggbb` (ou `#rgb`) ; `None` si malformée.
pub fn parse_hex_color(value: &str) -> Option<[u8; 3]> {
    let trimmed = value.trim();
    let hex = trimmed.strip_prefix('#')?;
    match hex.len() {
        3 => {
            let mut channels = [0u8; 3];
            for (index, character) in hex.chars().enumerate() {
                let digit = character.to_digit(16)? as u8;
                channels[index] = digit * 17;
            }
            Some(channels)
        }
        6 => {
            let parsed = u32::from_str_radix(hex, 16).ok()?;
            Some([
                ((parsed >> 16) & 0xFF) as u8,
                ((parsed >> 8) & 0xFF) as u8,
                (parsed & 0xFF) as u8,
            ])
        }
        _ => None,
    }
}

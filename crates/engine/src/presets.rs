//! Presets machines et tissus (MVP : profils fixes, servis par l'API).

use serde::Serialize;

/// Profil machine : cadre utile, longueur de point max, seuils de coupes.
#[derive(Debug, Clone, Serialize)]
pub struct MachineProfile {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub hoop_label: &'static str,
    /// Cadre utile (mm). `None` = aucune limite de cadre (DST générique).
    pub max_width_mm: Option<f64>,
    pub max_height_mm: Option<f64>,
    /// Longueur de point maximale hors saut.
    pub max_stitch_mm: f64,
    /// Coupes tolérées avant alerte (T11).
    pub max_trims: u32,
    /// Saut long (mm) et nombre toléré (T11).
    pub long_jump_mm: f64,
    pub max_long_jumps: u32,
    pub formats: &'static [&'static str],
    /// Formats que ce serveur sait réellement écrire pour ce profil.
    pub export_formats: &'static [&'static str],
    pub notes: &'static [&'static str],
}

/// Recette tissu : règle densité, longueur de point et sous-couche.
#[derive(Debug, Clone, Serialize)]
pub struct FabricProfile {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    /// Pas entre rangées de remplissage (mm), dans la plage 0,35–0,60.
    pub fill_spacing_mm: f64,
    /// Longueur de point de remplissage (mm).
    pub fill_stitch_length_mm: f64,
    /// Sous-couche de remplissage : « edge » ou « fill ».
    pub underlay: &'static str,
    pub stabilizer: &'static str,
    pub stabilizer_reason: &'static str,
    pub needle: &'static str,
    /// Couleur du tissu dans l'aperçu réaliste (hex sRGB), purement visuelle.
    pub preview_color: &'static str,
    /// Pas de la trame tissée de l'aperçu réaliste, en millimètres.
    pub weave_pitch_mm: f64,
}

/// Profil de cadre standard de la Pfaff creative expression 750.
///
/// Tous les cercles de la gamme expression sont exposés avec la longueur de
/// point maximale de la machine (6 mm) et les mêmes seuils de coupe.
const fn pfaff_750_hoop(
    id: &'static str,
    name: &'static str,
    hoop_label: &'static str,
    max_width_mm: f64,
    max_height_mm: f64,
    description: &'static str,
    notes: &'static [&'static str],
) -> MachineProfile {
    MachineProfile {
        id,
        name,
        description,
        hoop_label,
        max_width_mm: Some(max_width_mm),
        max_height_mm: Some(max_height_mm),
        max_stitch_mm: 6.0,
        max_trims: 10,
        long_jump_mm: 5.0,
        max_long_jumps: 10,
        formats: PFAFF_750_FORMATS,
        export_formats: PFAFF_750_EXPORTS,
        notes,
    }
}

const PFAFF_750_FORMATS: &[&str] = &["DST", "PES", "JEF", "VP3", "EXP", "XXX"];
const PFAFF_750_EXPORTS: &[&str] = &["dst", "pes"];

pub const PFAFF_750: MachineProfile = pfaff_750_hoop(
    "pfaff_creative_expression_750",
    "Pfaff creative expression 750 — cadre Grand Dream",
    "Grand Dream 360 × 350 mm",
    360.0,
    350.0,
    "Machine une aiguille avec le cadre Grand Dream 360 × 350 mm (optionnel), point max 6 mm.",
    &[
        "Cadre Grand Dream optionnel : la machine est livrée avec les cadres Deluxe, Elite et 120 Square.",
        "Une seule aiguille : chaque changement de couleur demande un arrêt.",
        "Le cuir n'est pas supporté par ce modèle.",
    ],
);

pub const PFAFF_750_DELUXE: MachineProfile = pfaff_750_hoop(
    "pfaff_750_deluxe",
    "Pfaff creative expression 750 — cadre Deluxe",
    "Deluxe 360 × 200 mm",
    360.0,
    200.0,
    "Cadre Deluxe 360 × 200 mm, fourni avec la machine.",
    &[
        "Cadre inclus à la livraison.",
        "Le plus large des trois cadres fournis.",
    ],
);

pub const PFAFF_750_ELITE: MachineProfile = pfaff_750_hoop(
    "pfaff_creative_expression_750_elite",
    "Pfaff creative expression 750 — cadre Elite",
    "Elite 260 × 200 mm",
    260.0,
    200.0,
    "Cadre Elite 260 × 200 mm, fourni avec la machine.",
    &[
        "Cadre inclus à la livraison.",
        "Format polyvalent pour les motifs moyens.",
    ],
);

pub const PFAFF_750_120_SQUARE: MachineProfile = pfaff_750_hoop(
    "pfaff_creative_expression_750_120_square",
    "Pfaff creative expression 750 — cadre 120 Square",
    "120 Square 120 × 120 mm",
    120.0,
    120.0,
    "Cadre carré 120 × 120 mm, fourni avec la machine.",
    &[
        "Cadre inclus à la livraison.",
        "Idéal pour les monogrammes et les petits motifs.",
    ],
);

pub const PFAFF_750_GRAND_ENDLESS: MachineProfile = pfaff_750_hoop(
    "pfaff_creative_expression_750_grand_endless",
    "Pfaff creative expression 750 — cadre Grand Endless",
    "Grand Endless 260 × 150 mm",
    260.0,
    150.0,
    "Cadre sans fin Grand Endless 260 × 150 mm (optionnel).",
    &["Cadre sans fin : bordures et textes longs, tissu déplacé entre deux prises."],
);

pub const PFAFF_750_MASTER: MachineProfile = pfaff_750_hoop(
    "pfaff_creative_expression_750_master",
    "Pfaff creative expression 750 — cadre Master",
    "Master 240 × 150 mm",
    240.0,
    150.0,
    "Cadre Master 240 × 150 mm (optionnel).",
    &["Format 240 × 150 mm pour les motifs courants."],
);

pub const PFAFF_750_GRAND_METAL: MachineProfile = pfaff_750_hoop(
    "pfaff_creative_expression_750_grand_metal",
    "Pfaff creative expression 750 — cadre Grand Metal",
    "Grand Metal 240 × 150 mm",
    240.0,
    150.0,
    "Cadre métallique Grand Metal 240 × 150 mm (optionnel), broderie sans stabilisateur.",
    &["Cadre métallique : broderie sans stabilisateur, repositionnement par aimants."],
);

pub const PFAFF_750_QUILTERS: MachineProfile = pfaff_750_hoop(
    "pfaff_creative_expression_750_quilters",
    "Pfaff creative expression 750 — cadre Quilters",
    "Quilters 200 × 200 mm",
    200.0,
    200.0,
    "Cadre Quilters 200 × 200 mm (optionnel).",
    &["Carré 200 × 200 mm pour les blocs de courtepointe."],
);

pub const PFAFF_750_METAL: MachineProfile = pfaff_750_hoop(
    "pfaff_creative_expression_750_metal",
    "Pfaff creative expression 750 — cadre Metal",
    "Metal 180 × 130 mm",
    180.0,
    130.0,
    "Cadre métallique 180 × 130 mm (optionnel), broderie sans stabilisateur.",
    &["Cadre métallique : broderie sans stabilisateur."],
);

pub const PFAFF_750_ENDLESS_II: MachineProfile = pfaff_750_hoop(
    "pfaff_creative_expression_750_endless_ii",
    "Pfaff creative expression 750 — cadre Endless II",
    "Endless II 180 × 100 mm",
    180.0,
    100.0,
    "Cadre sans fin Endless II 180 × 100 mm (optionnel).",
    &["Bordures étroites et textes longs."],
);

pub const PFAFF_750_ALL_FABRIC_II: MachineProfile = pfaff_750_hoop(
    "pfaff_creative_expression_750_all_fabric_ii",
    "Pfaff creative expression 750 — cadre All Fabric II",
    "All Fabric II 150 × 150 mm",
    150.0,
    150.0,
    "Cadre All Fabric II 150 × 150 mm (optionnel), adapté aux tissus délicats.",
    &["Cadre 150 × 150 mm pour les tissus délicats."],
);

pub const PFAFF_750_PETITE_METAL: MachineProfile = pfaff_750_hoop(
    "pfaff_creative_expression_750_petite_metal",
    "Pfaff creative expression 750 — cadre Petite Metal",
    "Petite Metal 100 × 100 mm",
    100.0,
    100.0,
    "Petit cadre métallique 100 × 100 mm (optionnel).",
    &["Petit cadre métallique pour les détails."],
);

pub const PFAFF_750_PETITE_SQUARE: MachineProfile = pfaff_750_hoop(
    "pfaff_creative_expression_750_petite_square",
    "Pfaff creative expression 750 — cadre Petite Square",
    "Petite Square 80 × 80 mm",
    80.0,
    80.0,
    "Petit cadre carré 80 × 80 mm (optionnel).",
    &["Cadre 80 × 80 mm pour les monogrammes."],
);

pub const PFAFF_750_PETITE_SPRING: MachineProfile = pfaff_750_hoop(
    "pfaff_creative_expression_750_petite_spring",
    "Pfaff creative expression 750 — cadre Petite Spring",
    "Petite Spring 40 × 40 mm",
    40.0,
    40.0,
    "Petit cadre à ressort 40 × 40 mm (optionnel).",
    &["Le plus petit cadre : monogrammes et détails fins."],
);

pub const GENERIC_DST: MachineProfile = MachineProfile {
    id: "generic_dst",
    name: "Générique DST",
    description: "Format DST sans limite de cadre ; limites machine par défaut.",
    hoop_label: "Selon la machine",
    max_width_mm: None,
    max_height_mm: None,
    max_stitch_mm: 12.1,
    max_trims: 10,
    long_jump_mm: 5.0,
    max_long_jumps: 10,
    formats: &["DST"],
    export_formats: &["dst"],
    notes: &["Aucune vérification de cadre : l'export n'est jamais bloqué pour la taille."],
};

pub const BROTHER_PE800: MachineProfile = MachineProfile {
    id: "brother_pe800",
    name: "Brother PE800",
    description: "Broderie domestique Brother, cadre 130 × 180 mm, format PES natif.",
    hoop_label: "Cadre 130 × 180 mm",
    max_width_mm: Some(130.0),
    max_height_mm: Some(180.0),
    max_stitch_mm: 12.7,
    max_trims: 10,
    long_jump_mm: 5.0,
    max_long_jumps: 10,
    formats: &["PES", "DST"],
    export_formats: &["dst", "pes"],
    notes: &[
        "Le PES conserve la table des couleurs, le DST non.",
        "Cadre 130 × 180 mm : les motifs plus grands sont bloqués avant export.",
    ],
};

pub const JANOME_MC500E: MachineProfile = MachineProfile {
    id: "janome_mc500e",
    name: "Janome MC500E",
    description: "Broderie domestique Janome, cadre 140 × 200 mm, format JEF natif.",
    hoop_label: "Cadre 140 × 200 mm",
    max_width_mm: Some(140.0),
    max_height_mm: Some(200.0),
    max_stitch_mm: 12.7,
    max_trims: 10,
    long_jump_mm: 5.0,
    max_long_jumps: 10,
    formats: &["JEF", "DST"],
    // L'export JEF arrive avec VP3 (BL-501, étape 2) : seul le DST est proposé.
    export_formats: &["dst"],
    notes: &[
        "Le format JEF sera proposé à l'étape 2 de BL-501 ; le DST reste lisible par la machine.",
    ],
};

pub const COTON: FabricProfile = FabricProfile {
    id: "coton",
    name: "Coton",
    description: "Tissu stable, densité standard.",
    fill_spacing_mm: 0.40,
    fill_stitch_length_mm: 3.0,
    underlay: "edge",
    stabilizer: "Découd-vite (tear-away) moyen",
    stabilizer_reason: "Tissu stable : un stabilisateur arrachable suffit à éviter la traction.",
    needle: "Aiguille 75/11 universelle",
    preview_color: "#f3ecdd",
    weave_pitch_mm: 0.5,
};

pub const JERSEY: FabricProfile = FabricProfile {
    id: "jersey",
    name: "Jersey",
    description: "Maille extensible, remplissage plus dense et sous-couche tatami.",
    fill_spacing_mm: 0.35,
    fill_stitch_length_mm: 3.0,
    underlay: "fill",
    stabilizer: "Cut-away extensible (cousu)",
    stabilizer_reason: "Le jersey se déforme : il faut une sous-couche tatami et un stabilisateur qui reste en place.",
    needle: "Aiguille 75/11 stretch (balle)",
    preview_color: "#e9e2d2",
    weave_pitch_mm: 0.42,
};

pub const DENIM: FabricProfile = FabricProfile {
    id: "denim",
    name: "Denim",
    description: "Tissu épais, densité plus lâche et point plus long.",
    fill_spacing_mm: 0.45,
    fill_stitch_length_mm: 3.5,
    underlay: "edge",
    stabilizer: "Découd-vite lourd + aiguille 90/14",
    stabilizer_reason: "L'épaisseur du denim exige un stabilisateur ferme et une aiguille renforcée.",
    needle: "Aiguille 90/14 jean",
    preview_color: "#66788f",
    weave_pitch_mm: 0.35,
};

/// Profils proposés à l'interface. Les quatorze cadres de la Pfaff creative
/// expression 750 sont exposés du plus grand au plus petit, puis les autres
/// machines et le profil générique DST.
pub const MACHINES: &[MachineProfile] = &[
    PFAFF_750,
    PFAFF_750_DELUXE,
    PFAFF_750_ELITE,
    PFAFF_750_GRAND_ENDLESS,
    PFAFF_750_MASTER,
    PFAFF_750_GRAND_METAL,
    PFAFF_750_QUILTERS,
    PFAFF_750_METAL,
    PFAFF_750_ENDLESS_II,
    PFAFF_750_ALL_FABRIC_II,
    PFAFF_750_120_SQUARE,
    PFAFF_750_PETITE_METAL,
    PFAFF_750_PETITE_SQUARE,
    PFAFF_750_PETITE_SPRING,
    BROTHER_PE800,
    JANOME_MC500E,
    GENERIC_DST,
];
pub const FABRICS: &[FabricProfile] = &[COTON, JERSEY, DENIM];

pub fn machine(id: &str) -> Option<&'static MachineProfile> {
    MACHINES.iter().find(|m| m.id == id)
}

pub fn fabric(id: &str) -> Option<&'static FabricProfile> {
    FABRICS.iter().find(|f| f.id == id)
}

/// Machine par défaut (cadre 120 Square, le plus petit cadre fourni).
pub fn default_machine() -> &'static MachineProfile {
    &PFAFF_750_120_SQUARE
}

pub fn default_fabric() -> &'static FabricProfile {
    &COTON
}

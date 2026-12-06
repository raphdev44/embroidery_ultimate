//! Assistant qualité T1–T11, porté des règles Python (`tests/moteur/rules.py`).
//!
//! Seuils identiques ; les textes sont en français et chaque alerte porte les
//! indices des points concernés (pour le surlignage dans l'interface).
//! Seule la règle **T9** (cadre machine) bloque l'export.

use serde::Serialize;

use crate::compensation::pull_compensation_for_width;
use crate::model::{Motif, StitchType, is_underlay_fill};
use crate::presets::MachineProfile;

pub const MIN_STITCH_LENGTH_MM: f64 = 0.5;
pub const MAX_STITCH_LENGTH_MM: f64 = 12.1;
pub const MIN_SATIN_WIDTH_MM: f64 = 0.8;
pub const MAX_SATIN_WIDTH_MM: f64 = 5.0;
pub const MIN_FILL_DENSITY_MM: f64 = 0.35;
pub const MAX_FILL_DENSITY_MM: f64 = 0.60;
pub const UNDERLAY_REQUIRED_MM: f64 = 5.0;
pub const JUMP_THRESHOLD_MM: f64 = 2.0;
pub const COMPENSATION_TOLERANCE_MM: f64 = 0.02;
pub const POINT_COUNT_TOLERANCE: f64 = 0.25;
pub const MAX_COLOR_CHANGES: usize = 8;

#[derive(Debug, Clone, Serialize)]
pub struct RuleResult {
    pub id: &'static str,
    pub label: String,
    pub ok: bool,
    pub applicable: bool,
    pub severity: &'static str,
    pub message: String,
    pub observed: String,
    pub threshold: String,
    pub recommendation: String,
    pub stitch_indices: Vec<usize>,
}

#[derive(Debug, Clone, Serialize)]
pub struct QualityReport {
    pub results: Vec<RuleResult>,
    pub ok: bool,
    pub blocking: bool,
    pub blocking_message: Option<String>,
    pub failed_count: usize,
}

fn severity(id: &str) -> &'static str {
    match id {
        "T9" | "T10" => "critique",
        "T11" | "T1" | "T2" | "T4" | "T5" => "majeur",
        _ => "mineur",
    }
}

fn ok_rule(id: &'static str, label: impl Into<String>) -> RuleResult {
    RuleResult {
        id,
        label: label.into(),
        ok: true,
        applicable: true,
        severity: severity(id),
        message: "Aucun problème détecté.".to_string(),
        observed: String::new(),
        threshold: String::new(),
        recommendation: "Aucun ajustement requis.".to_string(),
        stitch_indices: Vec::new(),
    }
}

fn fail_rule(
    id: &'static str,
    label: impl Into<String>,
    message: String,
    observed: String,
    threshold: impl Into<String>,
    recommendation: impl Into<String>,
    stitch_indices: Vec<usize>,
) -> RuleResult {
    RuleResult {
        id,
        label: label.into(),
        ok: false,
        applicable: true,
        severity: severity(id),
        message,
        observed,
        threshold: threshold.into(),
        recommendation: recommendation.into(),
        stitch_indices,
    }
}

fn not_applicable(id: &'static str, label: impl Into<String>, reason: &str) -> RuleResult {
    RuleResult {
        id,
        label: label.into(),
        ok: true,
        applicable: false,
        severity: severity(id),
        message: reason.to_string(),
        observed: "Non applicable".to_string(),
        threshold: "—".to_string(),
        recommendation: "Rien à faire.".to_string(),
        stitch_indices: Vec::new(),
    }
}

fn format_mm(value: f64) -> String {
    format!("{value:.2}").replace('.', ",")
}

/// T1 — longueur de point 0,5–12,1 mm.
pub fn t1_longueur_point(motif: &Motif) -> RuleResult {
    let mut indices = Vec::new();
    let mut details = Vec::new();
    for (i, s) in motif.stitches.iter().enumerate() {
        if s.length < MIN_STITCH_LENGTH_MM || s.length > MAX_STITCH_LENGTH_MM {
            indices.push(i);
            details.push(format!("#{} {} mm", i + 1, format_mm(s.length)));
        }
    }
    if indices.is_empty() {
        return ok_rule("T1", "Longueur de point");
    }
    fail_rule(
        "T1",
        "Longueur de point",
        format!(
            "{} point(s) hors de la plage autorisée (0,5 à 12,1 mm).",
            indices.len()
        ),
        details.join(" ; "),
        "0,5–12,1 mm",
        "Raccourcir ou allonger les points signalés (les points trop longs doivent être découpés).",
        indices,
    )
}

/// T2 — largeur de colonne satin 0,8–5 mm.
pub fn t2_largeur_satin(motif: &Motif) -> RuleResult {
    let mut indices = Vec::new();
    let mut details = Vec::new();
    for (i, s) in motif.stitches.iter().enumerate() {
        if s.stitch_type == StitchType::Satin
            && !(MIN_SATIN_WIDTH_MM..=MAX_SATIN_WIDTH_MM).contains(&s.width)
        {
            indices.push(i);
            details.push(format!("#{} {} mm", i + 1, format_mm(s.width)));
        }
    }
    if indices.is_empty() {
        return ok_rule("T2", "Largeur de colonne satin");
    }
    fail_rule(
        "T2",
        "Largeur de colonne satin",
        format!(
            "{} colonne(s) satin hors de la plage 0,8 à 5 mm.",
            indices.len()
        ),
        details.join(" ; "),
        "0,8–5 mm",
        "Élargir la colonne (fill) ou la rétrécir : le satin est réservé aux colonnes de 0,8 à 5 mm.",
        indices,
    )
}

/// T3 — densité du remplissage 0,35–0,60 mm.
pub fn t3_densite_remplissage(motif: &Motif) -> RuleResult {
    let mut indices = Vec::new();
    let mut details = Vec::new();
    for (i, s) in motif.stitches.iter().enumerate() {
        if s.stitch_type == StitchType::Fill
            && !is_underlay_fill(s)
            && !(MIN_FILL_DENSITY_MM..=MAX_FILL_DENSITY_MM).contains(&s.density)
        {
            indices.push(i);
            details.push(format!("#{} {} mm", i + 1, format_mm(s.density)));
        }
    }
    if indices.is_empty() {
        return ok_rule("T3", "Densité du remplissage");
    }
    fail_rule(
        "T3",
        "Densité du remplissage (tatami)",
        format!(
            "{} point(s) de remplissage avec une densité hors 0,35 à 0,60 mm.",
            indices.len()
        ),
        details.join(" ; "),
        "0,35–0,60 mm",
        "Ajuster l'espacement des rangées : trop serré, le tissu se déforme ; trop lâche, le tissu apparaît.",
        indices,
    )
}

/// T4 — sous-couche présente dès 5 mm.
pub fn t4_sous_couche(motif: &Motif) -> RuleResult {
    let mut indices = Vec::new();
    let mut details = Vec::new();
    for (i, s) in motif.stitches.iter().enumerate() {
        if !s.stitch_type.is_covering() {
            continue;
        }
        let size = s.width.max(s.length);
        if size >= UNDERLAY_REQUIRED_MM && !s.underlayer {
            indices.push(i);
            details.push(format!(
                "#{} {} ({} mm) sans sous-couche",
                i + 1,
                s.stitch_type.as_str(),
                format_mm(size)
            ));
        }
    }
    if indices.is_empty() {
        return ok_rule("T4", "Sous-couche");
    }
    fail_rule(
        "T4",
        "Sous-couche",
        format!(
            "{} point(s) de couverture de 5 mm ou plus sans sous-couche.",
            indices.len()
        ),
        details.join(" ; "),
        "sous-couche présente dès 5 mm",
        "Ajouter une sous-couche (correction automatique possible : edge run sur l'emprise).",
        indices,
    )
}

/// T5 — sauts de fil maîtrisés.
pub fn t5_saut_de_fil(motif: &Motif) -> RuleResult {
    let mut indices = Vec::new();
    let mut details = Vec::new();
    for (i, s) in motif.stitches.iter().enumerate() {
        if s.stitch_type == StitchType::Jump && s.jump >= MAX_STITCH_LENGTH_MM {
            indices.push(i);
            details.push(format!("#{} saut de {} mm", i + 1, format_mm(s.jump)));
        }
    }
    if motif.metadata_complete {
        for i in 0..motif.stitches.len().saturating_sub(1) {
            let a = &motif.stitches[i];
            let b = &motif.stitches[i + 1];
            if a.color_index == b.color_index && a.stitch_type == StitchType::Run {
                let gap = (b.x - a.x).hypot(b.y - a.y);
                if gap > JUMP_THRESHOLD_MM
                    && gap < MAX_STITCH_LENGTH_MM
                    && b.stitch_type != StitchType::Jump
                {
                    indices.push(i);
                    details.push(format!(
                        "#{} écart de {} mm non déclaré",
                        i + 1,
                        format_mm(gap)
                    ));
                }
            }
        }
    }
    if indices.is_empty() {
        return ok_rule("T5", "Saut de fil");
    }
    fail_rule(
        "T5",
        "Saut de fil",
        format!("{} saut(s) de fil non maîtrisé(s).", indices.len()),
        details.join(" ; "),
        "< 2 mm en run / < 12,1 mm en saut machine",
        "Déclarer les écarts au-delà de 2 mm en saut (JUMP) et découper les sauts au-delà de 12,1 mm.",
        indices,
    )
}

/// T6 — compensation traction selon la largeur.
pub fn t6_compensation_traction(motif: &Motif) -> RuleResult {
    let mut indices = Vec::new();
    let mut details = Vec::new();
    for (i, s) in motif.stitches.iter().enumerate() {
        if s.stitch_type != StitchType::Satin || s.width <= 0.0 {
            continue;
        }
        let expected = pull_compensation_for_width(s.width);
        if (s.pull_compensation_mm - expected).abs() > COMPENSATION_TOLERANCE_MM {
            indices.push(i);
            details.push(format!(
                "#{} comp={} mm (attendu {})",
                i + 1,
                format_mm(s.pull_compensation_mm),
                format_mm(expected)
            ));
        }
    }
    if indices.is_empty() {
        return ok_rule("T6", "Compensation traction");
    }
    fail_rule(
        "T6",
        "Compensation traction",
        format!(
            "{} point(s) satin avec une compensation traction incorrecte.",
            indices.len()
        ),
        details.join(" ; "),
        "2 mm → +0,15 / 2-6 mm → +0,275 / > 6 mm → +0,40",
        "Régénérer la colonne : la compensation dépend de la largeur (pas d'interpolation).",
        indices,
    )
}

/// T7 — compteur de points cohérent (fill = surface / (longueur × pas)).
pub fn t7_compteur_points(motif: &Motif) -> RuleResult {
    let fills: Vec<&crate::model::Stitch> = motif
        .stitches
        .iter()
        .filter(|s| {
            s.stitch_type == StitchType::Fill
                && s.length > 0.0
                && s.spacing > 0.0
                && !is_underlay_fill(s)
        })
        .collect();
    if fills.is_empty() {
        return ok_rule("T7", "Compteur de points");
    }
    let first = fills[0];
    let expected = motif.area_mm2 / (first.length * first.spacing);
    if expected <= 0.0 {
        return ok_rule("T7", "Compteur de points");
    }
    let actual = fills.len() as f64;
    let deviation = (actual - expected).abs() / expected;
    if deviation < POINT_COUNT_TOLERANCE {
        return ok_rule("T7", "Compteur de points");
    }
    let indices = motif
        .stitches
        .iter()
        .enumerate()
        .filter(|(_, s)| s.stitch_type == StitchType::Fill && !is_underlay_fill(s))
        .map(|(i, _)| i)
        .collect::<Vec<_>>();
    fail_rule(
        "T7",
        "Compteur de points",
        format!(
            "Le nombre de points de remplissage s'écarte de {:.0} % de l'estimation.",
            deviation * 100.0
        ),
        format!("réel={} théorique={:.0}", fills.len(), expected),
        "fill = surface / (longueur × pas), tolérance ±25 %",
        "Vérifier la surface remplie et la densité : un écart important signale une zone mal remplie.",
        indices,
    )
}

/// T8 — ordonnancement (trajet, retours arrière, changements de couleur).
pub fn t8_ordonnancement(motif: &Motif) -> RuleResult {
    if motif.stitches.is_empty() {
        return ok_rule("T8", "Ordonnancement");
    }
    let mut travel = 0.0;
    let mut backtracks = 0usize;
    for i in 0..motif.stitches.len() - 1 {
        let a = &motif.stitches[i];
        let b = &motif.stitches[i + 1];
        if a.color_index == b.color_index {
            let d = (b.x - a.x).hypot(b.y - a.y);
            travel += d;
            if d > 3.0 * motif.width_mm.max(motif.height_mm) {
                backtracks += 1;
            }
        }
    }
    let color_changes = motif
        .stitches
        .windows(2)
        .filter(|w| w[0].color_index != w[1].color_index)
        .count();
    let total = if motif.total_stitch_length() != 0.0 {
        motif.total_stitch_length()
    } else {
        1.0
    };
    let ratio = travel / total;

    let mut problems: Vec<String> = Vec::new();
    if ratio > 1.5 {
        problems.push(format!(
            "trajet très supérieur aux points (ratio {:.2})",
            ratio
        ));
    }
    if backtracks > 0 {
        problems.push(format!("{backtracks} retour(s) en arrière"));
    }
    if color_changes > MAX_COLOR_CHANGES {
        problems.push(format!("{color_changes} changements de couleur"));
    }
    if problems.is_empty() {
        return ok_rule("T8", "Ordonnancement");
    }
    fail_rule(
        "T8",
        "Ordonnancement",
        "Le trajet de l'aiguille n'est pas optimal.".to_string(),
        problems.join(" ; "),
        "pas de retour en arrière visible",
        "Relancer l'ordonnancement (regroupement par couleur puis plus proche voisin + 2-opt).",
        Vec::new(),
    )
}

/// T9 — taille du motif dans le cadre machine (BLOQUANT).
pub fn t9_taille_motif(motif: &Motif, machine: &MachineProfile) -> RuleResult {
    let fits_width = machine
        .max_width_mm
        .map(|max| motif.width_mm <= max)
        .unwrap_or(true);
    let fits_height = machine
        .max_height_mm
        .map(|max| motif.height_mm <= max)
        .unwrap_or(true);
    if fits_width && fits_height {
        return ok_rule("T9", "Taille du motif");
    }
    let threshold = match (machine.max_width_mm, machine.max_height_mm) {
        (Some(w), Some(h)) => format!("≤ {} × {} mm", format_mm(w), format_mm(h)),
        _ => "aucune limite de cadre".to_string(),
    };
    fail_rule(
        "T9",
        "Taille du motif",
        format!(
            "Le motif dépasse le cadre de la {} : l'export DST est bloqué.",
            machine.name
        ),
        format!(
            "{} × {} mm",
            format_mm(motif.width_mm),
            format_mm(motif.height_mm)
        ),
        threshold,
        "Réduire le motif, choisir un cadre plus grand ou un profil machine sans limite de cadre.",
        Vec::new(),
    )
}

/// T10 — longueur de point anormale pour la machine.
pub fn t10_longueur_machine(motif: &Motif, machine: &MachineProfile) -> RuleResult {
    let mut indices = Vec::new();
    let mut details = Vec::new();
    for (i, s) in motif.stitches.iter().enumerate() {
        if s.stitch_type == StitchType::Jump {
            continue;
        }
        if s.length > machine.max_stitch_mm {
            indices.push(i);
            details.push(format!(
                "#{} {} mm ({})",
                i + 1,
                format_mm(s.length),
                s.stitch_type.as_str()
            ));
        }
    }
    let label = format!("Longueur de point ({})", machine.name);
    if indices.is_empty() {
        return ok_rule("T10", label);
    }
    fail_rule(
        "T10",
        label,
        format!(
            "{} point(s) dépassent {} mm pour cette machine.",
            indices.len(),
            format_mm(machine.max_stitch_mm)
        ),
        details.join(" ; "),
        format!("≤ {} mm hors saut", format_mm(machine.max_stitch_mm)),
        "Correction automatique possible : découper les points trop longs en sous-points.",
        indices,
    )
}

/// T11 — coupes et sauts longs excessifs.
pub fn t11_coupes(motif: &Motif, machine: &MachineProfile) -> RuleResult {
    let trims = motif
        .stitches
        .iter()
        .filter(|s| s.stitch_type == StitchType::Trim)
        .count();
    let long_jumps = motif
        .stitches
        .iter()
        .filter(|s| s.stitch_type == StitchType::Jump && s.jump >= machine.long_jump_mm)
        .count();
    if trims <= machine.max_trims as usize && long_jumps <= machine.max_long_jumps as usize {
        return ok_rule("T11", "Coupes / sauts longs");
    }
    let indices = motif
        .stitches
        .iter()
        .enumerate()
        .filter(|(_, s)| {
            s.stitch_type == StitchType::Trim
                || (s.stitch_type == StitchType::Jump && s.jump >= machine.long_jump_mm)
        })
        .map(|(i, _)| i)
        .collect::<Vec<_>>();
    fail_rule(
        "T11",
        "Coupes / sauts longs",
        format!("Trop de coupes ({trims}) ou de sauts longs ({long_jumps}) pour cette machine."),
        format!(
            "{trims} coupe(s), {long_jumps} saut(s) ≥ {} mm",
            format_mm(machine.long_jump_mm)
        ),
        format!(
            "≤ {} coupes et ≤ {} sauts longs",
            machine.max_trims, machine.max_long_jumps
        ),
        "Réduire les changements de couleur et regrouper les objets proches pour limiter sauts et coupes.",
        indices,
    )
}

/// Évalue les onze règles et construit le rapport qualité.
pub fn evaluate(motif: &Motif, machine: &MachineProfile) -> QualityReport {
    let mut results = Vec::with_capacity(11);
    let metadata = motif.metadata_complete;
    let reason = "Fichier importé : la géométrie de conception (largeur, densité, sous-couche, compensation) est inconnue.";

    results.push(if metadata {
        t1_longueur_point(motif)
    } else {
        not_applicable("T1", "Longueur de point", reason)
    });
    results.push(if metadata {
        t2_largeur_satin(motif)
    } else {
        not_applicable("T2", "Largeur de colonne satin", reason)
    });
    results.push(if metadata {
        t3_densite_remplissage(motif)
    } else {
        not_applicable("T3", "Densité du remplissage (tatami)", reason)
    });
    results.push(if metadata {
        t4_sous_couche(motif)
    } else {
        not_applicable("T4", "Sous-couche", reason)
    });
    results.push(t5_saut_de_fil(motif));
    results.push(if metadata {
        t6_compensation_traction(motif)
    } else {
        not_applicable("T6", "Compensation traction", reason)
    });
    results.push(if metadata {
        t7_compteur_points(motif)
    } else {
        not_applicable("T7", "Compteur de points", reason)
    });
    results.push(t8_ordonnancement(motif));
    results.push(t9_taille_motif(motif, machine));
    results.push(t10_longueur_machine(motif, machine));
    results.push(t11_coupes(motif, machine));

    let blocking_message = results.iter().find(|r| !r.ok && r.id == "T9").map(|r| {
        format!(
            "{} ({} × {} mm).",
            r.message,
            format_mm(motif.width_mm),
            format_mm(motif.height_mm)
        )
    });
    let blocking = blocking_message.is_some();
    let failed_count = results.iter().filter(|r| !r.ok && r.applicable).count();

    QualityReport {
        ok: failed_count == 0,
        results,
        blocking,
        blocking_message,
        failed_count,
    }
}

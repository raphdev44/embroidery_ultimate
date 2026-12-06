//! Handlers de l'API.

use axum::Json;
use axum::extract::Multipart;
use axum::http::{HeaderMap, HeaderName, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use serde::{Deserialize, Serialize};

use broderie_engine::assign::{Assignment, assign_artwork};
use broderie_engine::compose::assemble;
use broderie_engine::correct::{add_missing_underlay, split_long_stitches};
use broderie_engine::demo::demo_motif;
use broderie_engine::document::{CompositeElement, compose};
use broderie_engine::dst::{DstExport, export_dst};
use broderie_engine::edit::{EditOp, edit_motif};
use broderie_engine::metrics::{Indicators, compute_indicators};
use broderie_engine::model::Motif;
use broderie_engine::optimize::{OptimizeReport, optimize};
use broderie_engine::pes::export_pes;
use broderie_engine::presets::{
    FABRICS, FabricProfile, MACHINES, MachineProfile, default_fabric, default_machine,
    fabric as find_fabric, machine as find_machine,
};
use broderie_engine::quality::{QualityReport, evaluate};
use broderie_engine::svg::parse_svg;

use crate::error::ApiError;

/// Réponse commune à la génération, la démo et la correction.
#[derive(Debug, Clone, Serialize)]
pub struct MotifPayload {
    pub motif: Motif,
    pub quality: QualityReport,
    pub indicators: Indicators,
    pub warnings: Vec<String>,
    pub assignment: Vec<Assignment>,
    pub machine: MachineProfile,
    pub fabric: FabricProfile,
}

#[derive(Serialize)]
pub struct HealthPayload {
    pub status: &'static str,
    pub service: &'static str,
    pub version: &'static str,
    pub moteur: &'static str,
}

#[derive(Serialize)]
pub struct PresetsPayload {
    pub machines: &'static [MachineProfile],
    pub fabrics: &'static [FabricProfile],
    pub default_machine_id: &'static str,
    pub default_fabric_id: &'static str,
}

pub async fn health_handler() -> Json<HealthPayload> {
    Json(HealthPayload {
        status: "ok",
        service: "broderie-mvp",
        version: env!("CARGO_PKG_VERSION"),
        moteur: broderie_engine::VERSION,
    })
}

pub async fn presets_handler() -> Json<PresetsPayload> {
    Json(PresetsPayload {
        machines: MACHINES,
        fabrics: FABRICS,
        default_machine_id: default_machine().id,
        default_fabric_id: default_fabric().id,
    })
}

fn payload(
    motif: Motif,
    machine: &'static MachineProfile,
    fabric: &'static FabricProfile,
    warnings: Vec<String>,
    assignment: Vec<Assignment>,
) -> MotifPayload {
    let quality = evaluate(&motif, machine);
    let indicators = compute_indicators(&motif);
    MotifPayload {
        motif,
        quality,
        indicators,
        warnings,
        assignment,
        machine: machine.clone(),
        fabric: fabric.clone(),
    }
}

pub async fn demo_handler() -> Json<MotifPayload> {
    let motif = demo_motif();
    let assignment = vec![
        Assignment {
            element: "satin".to_string(),
            stitch_type: "satin".to_string(),
            color_index: 0,
            color: "#000000".to_string(),
            reason: "Colonne satin de 30 mm de long sur 3 mm de large, rails appariés.".to_string(),
        },
        Assignment {
            element: "fill".to_string(),
            stitch_type: "fill".to_string(),
            color_index: 1,
            color: "#c0392b".to_string(),
            reason: "Remplissage tatami 30 × 20 mm avec sous-couche edge run.".to_string(),
        },
    ];
    Json(payload(
        motif,
        default_machine(),
        default_fabric(),
        Vec::new(),
        assignment,
    ))
}

fn sniff_image(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0x89, b'P', b'N', b'G']) {
        return Some("PNG");
    }
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        return Some("JPEG");
    }
    None
}

pub async fn generate_handler(mut multipart: Multipart) -> Result<Json<MotifPayload>, ApiError> {
    let mut artwork: Option<Vec<u8>> = None;
    let mut machine_id = String::new();
    let mut fabric_id = String::new();

    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|err| ApiError::bad_request(format!("Upload illisible : {err}")))?
    {
        let name = field.name().unwrap_or("").to_string();
        match name.as_str() {
            "artwork" => {
                let data = field
                    .bytes()
                    .await
                    .map_err(|err| ApiError::bad_request(format!("Fichier illisible : {err}")))?;
                artwork = Some(data.to_vec());
            }
            "machine_id" => {
                machine_id = field.text().await.unwrap_or_default();
            }
            "fabric_id" => {
                fabric_id = field.text().await.unwrap_or_default();
            }
            _ => {}
        }
    }

    let bytes = artwork.ok_or_else(|| {
        ApiError::bad_request(
            "Aucun artwork reçu : joignez un fichier SVG dans le champ « artwork ».",
        )
    })?;

    if let Some(kind) = sniff_image(&bytes) {
        return Err(ApiError::unprocessable(format!(
            "La génération à partir d'une photo ({kind}) arrive plus tard : \
             l'aperçu est disponible, mais la broderie n'est générée que depuis un SVG."
        )));
    }
    if bytes.is_empty() {
        return Err(ApiError::unprocessable(
            "Le fichier reçu est vide : importez un SVG contenant au moins une forme.",
        ));
    }

    let text = String::from_utf8(bytes).map_err(|_| {
        ApiError::unprocessable(
            "Format d'artwork non reconnu : envoyez un SVG (les PNG/JPEG ne sont pas générés).",
        )
    })?;
    if !text.trim_start().starts_with('<') {
        return Err(ApiError::unprocessable(
            "Format d'artwork non reconnu : envoyez un SVG (les PNG/JPEG ne sont pas générés).",
        ));
    }

    let machine = if machine_id.trim().is_empty() {
        default_machine()
    } else {
        find_machine(machine_id.trim()).ok_or_else(|| {
            ApiError::unprocessable(format!("Profil machine inconnu : « {machine_id} »."))
        })?
    };
    let fabric = if fabric_id.trim().is_empty() {
        default_fabric()
    } else {
        find_fabric(fabric_id.trim())
            .ok_or_else(|| ApiError::unprocessable(format!("Tissu inconnu : « {fabric_id} ».")))?
    };

    let svg = parse_svg(&text).map_err(ApiError::unprocessable)?;
    let mut warnings = svg.warnings.clone();
    if svg.shapes.is_empty() {
        return Err(ApiError::unprocessable(
            "Aucune forme exploitable dans ce SVG : vérifiez qu'il contient des tracés vectoriels.",
        ));
    }

    let generated = assign_artwork(&svg.shapes, fabric, &mut warnings);
    if generated.objects.is_empty() {
        return Err(ApiError::unprocessable(
            "Les formes de ce SVG sont trop petites ou vides pour être brodées.",
        ));
    }

    let motif = assemble("Artwork importé", &generated.objects, generated.area_mm2);
    if motif.stitches.is_empty() {
        return Err(ApiError::unprocessable(
            "La génération n'a produit aucun point : essayez un SVG plus simple.",
        ));
    }

    Ok(Json(payload(
        motif,
        machine,
        fabric,
        warnings,
        generated.assignment,
    )))
}

#[derive(Debug, Deserialize)]
pub struct CorrectRequest {
    pub motif: Motif,
    pub rule: String,
    #[serde(default)]
    pub indices: Vec<usize>,
    #[serde(default)]
    pub machine_id: Option<String>,
    #[serde(default)]
    pub fabric_id: Option<String>,
}

pub async fn correct_handler(
    Json(request): Json<CorrectRequest>,
) -> Result<Json<MotifPayload>, ApiError> {
    let machine = match request.machine_id.as_deref() {
        Some(id) if !id.trim().is_empty() => find_machine(id.trim()).ok_or_else(|| {
            ApiError::unprocessable(format!("Profil machine inconnu : « {id} »."))
        })?,
        _ => default_machine(),
    };
    let fabric = match request.fabric_id.as_deref() {
        Some(id) if !id.trim().is_empty() => find_fabric(id.trim())
            .ok_or_else(|| ApiError::unprocessable(format!("Tissu inconnu : « {id} ».")))?,
        _ => default_fabric(),
    };

    if request.motif.stitches.is_empty() {
        return Err(ApiError::unprocessable(
            "Aucun motif à corriger : générez d'abord un motif.",
        ));
    }

    let rule = request.rule.trim().to_ascii_uppercase();
    let (corrected, added) = match rule.as_str() {
        "T1" | "T10" => {
            split_long_stitches(&request.motif, machine.max_stitch_mm, &request.indices)
                .map_err(ApiError::unprocessable)?
        }
        "T4" => add_missing_underlay(&request.motif, &request.indices)
            .map_err(ApiError::unprocessable)?,
        other => {
            return Err(ApiError::unprocessable(format!(
                "La règle {other} n'est pas corrigeable automatiquement : \
                 aucune correction en un clic n'existe pour elle. \
                 Modifiez le motif ou les presets, puis régénérez."
            )));
        }
    };

    let warnings = vec![match rule.as_str() {
        "T4" => format!(
            "{added} point(s) de sous-couche ajoutés (edge run sur l'emprise des points signalés)."
        ),
        _ => format!(
            "{added} point(s) créés en découpant les segments trop longs (limite {} mm).",
            machine.max_stitch_mm
        ),
    }];

    Ok(Json(payload(
        corrected,
        machine,
        fabric,
        warnings,
        Vec::new(),
    )))
}

#[derive(Debug, Deserialize)]
pub struct ExportRequest {
    pub motif: Motif,
    #[serde(default)]
    pub machine_id: Option<String>,
    #[serde(default)]
    pub fabric_id: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
}

#[derive(Serialize)]
pub struct OptimizePayload {
    pub payload: MotifPayload,
    pub report: OptimizeReport,
}

#[derive(Debug, Deserialize)]
pub struct ComposeRequest {
    #[serde(default)]
    pub name: Option<String>,
    pub elements: Vec<CompositeElement>,
    #[serde(default)]
    pub machine_id: Option<String>,
    #[serde(default)]
    pub fabric_id: Option<String>,
}

pub async fn compose_handler(
    Json(request): Json<ComposeRequest>,
) -> Result<Json<MotifPayload>, ApiError> {
    let machine = resolve_machine(request.machine_id.as_deref())?;
    let fabric = resolve_fabric(request.fabric_id.as_deref())?;
    let name = request
        .name
        .as_deref()
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .unwrap_or("Composition");

    let composed = compose(name, &request.elements, fabric).map_err(ApiError::unprocessable)?;
    Ok(Json(payload(
        composed.motif,
        machine,
        fabric,
        composed.warnings,
        Vec::new(),
    )))
}

#[derive(Debug, Deserialize)]
pub struct EditRequest {
    pub motif: Motif,
    pub operation: EditOp,
    #[serde(default)]
    pub machine_id: Option<String>,
    #[serde(default)]
    pub fabric_id: Option<String>,
}

pub async fn edit_handler(
    Json(request): Json<EditRequest>,
) -> Result<Json<MotifPayload>, ApiError> {
    let machine = resolve_machine(request.machine_id.as_deref())?;
    let fabric = resolve_fabric(request.fabric_id.as_deref())?;
    let (edited, changed) =
        edit_motif(&request.motif, &request.operation).map_err(ApiError::unprocessable)?;
    let message = match &request.operation {
        EditOp::Translate { dx, dy } if *dx == 0.0 && *dy == 0.0 => {
            format!("Motif réévalué pour la machine {}.", machine.name)
        }
        EditOp::Translate { dx, dy } => format!(
            "Motif déplacé de {:.1} mm horizontalement et {:.1} mm verticalement.",
            dx, dy
        ),
        EditOp::Rotate { deg } => {
            format!("Motif tourné de {deg:.0}° : {changed} points conservés.")
        }
        EditOp::Scale { factor } => format!(
            "Motif mis à l'échelle ×{factor:.2} : {changed} points, densité et compensation recalculées."
        ),
        EditOp::Mirror { axis } => {
            format!("Miroir appliqué selon l'axe {axis} : {changed} points.")
        }
        EditOp::DeleteColor { color_index } => format!(
            "Couleur {} supprimée : {changed} point(s) retirés du motif.",
            color_index + 1
        ),
    };

    Ok(Json(payload(
        edited,
        machine,
        fabric,
        vec![message],
        Vec::new(),
    )))
}

pub async fn optimize_handler(
    Json(request): Json<ExportRequest>,
) -> Result<Json<OptimizePayload>, ApiError> {
    let machine = resolve_machine(request.machine_id.as_deref())?;
    let fabric = resolve_fabric(request.fabric_id.as_deref())?;
    if request.motif.stitches.is_empty() {
        return Err(ApiError::unprocessable(
            "Aucun motif à optimiser : générez d'abord un motif.",
        ));
    }

    let optimized = optimize(&request.motif, machine.max_stitch_mm);
    let report = optimized.report;
    let changed = report.merged_stitches
        + report.removed_jumps
        + report.removed_trims
        + report.reordered_objects;
    let warnings = if changed == 0 {
        Vec::new()
    } else {
        vec![format!(
            "Optimisation : {} point(s) fusionné(s), {} saut(s) et {} coupe(s) supprimé(s), {} bloc(s) réordonné(s).",
            report.merged_stitches,
            report.removed_jumps,
            report.removed_trims,
            report.reordered_objects
        )]
    };
    let payload = payload(optimized.motif, machine, fabric, warnings, Vec::new());
    Ok(Json(OptimizePayload { payload, report }))
}

fn resolve_machine(id: Option<&str>) -> Result<&'static MachineProfile, ApiError> {
    match id.map(str::trim) {
        Some(id) if !id.is_empty() => find_machine(id)
            .ok_or_else(|| ApiError::unprocessable(format!("Profil machine inconnu : « {id} »."))),
        _ => Ok(default_machine()),
    }
}

fn resolve_fabric(id: Option<&str>) -> Result<&'static FabricProfile, ApiError> {
    match id.map(str::trim) {
        Some(id) if !id.is_empty() => find_fabric(id)
            .ok_or_else(|| ApiError::unprocessable(format!("Tissu inconnu : « {id} »."))),
        _ => Ok(default_fabric()),
    }
}

/// Refuse l'export si le motif est vide ou qu'une alerte bloquante (T9) subsiste.
fn ensure_exportable(motif: &Motif, machine: &'static MachineProfile) -> Result<(), ApiError> {
    if motif.stitches.is_empty() {
        return Err(ApiError::unprocessable(
            "Aucun motif à exporter : générez d'abord un motif.",
        ));
    }
    let quality = evaluate(motif, machine);
    if !quality.blocking {
        return Ok(());
    }
    let detail = quality
        .blocking_message
        .unwrap_or_else(|| "le motif dépasse le cadre de la machine".to_string());
    let frame = match (machine.max_width_mm, machine.max_height_mm) {
        (Some(w), Some(h)) => format!("{w:.0} × {h:.0} mm"),
        _ => "aucune limite de cadre".to_string(),
    };
    Err(ApiError::unprocessable(format!(
        "Export refusé : {detail} Cadre utile de la {} : {frame}. \
         Choisissez un autre profil machine ou réduisez le motif.",
        machine.name
    )))
}

pub async fn export_dst_handler(Json(request): Json<ExportRequest>) -> Result<Response, ApiError> {
    let machine = resolve_machine(request.machine_id.as_deref())?;
    ensure_exportable(&request.motif, machine)?;

    let mut motif = request.motif.clone();
    if let Some(name) = request.name.as_deref() {
        if !name.trim().is_empty() {
            motif.name = name.trim().to_string();
        }
    }

    let export: DstExport = export_dst(&motif)
        .map_err(|err| ApiError::internal(format!("Export DST impossible : {err}")))?;

    let mut headers = HeaderMap::new();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/octet-stream"),
    );
    let disposition = format!(
        "attachment; filename=\"{}.dst\"",
        sanitize_filename(&motif.name)
    );
    headers.insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_str(&disposition)
            .map_err(|_| ApiError::internal("Nom de fichier DST invalide."))?,
    );
    headers.insert(
        HeaderName::from_static("x-dst-records"),
        HeaderValue::from_str(&export.records.to_string())
            .map_err(|_| ApiError::internal("Valeur d'en-tête invalide."))?,
    );
    headers.insert(
        HeaderName::from_static("x-dst-bytes"),
        HeaderValue::from_str(&export.data.len().to_string())
            .map_err(|_| ApiError::internal("Valeur d'en-tête invalide."))?,
    );
    headers.insert(
        HeaderName::from_static("x-dst-points"),
        HeaderValue::from_str(&export.stitch_count.to_string())
            .map_err(|_| ApiError::internal("Valeur d'en-tête invalide."))?,
    );
    Ok((StatusCode::OK, headers, export.data).into_response())
}

pub async fn export_pes_handler(Json(request): Json<ExportRequest>) -> Result<Response, ApiError> {
    let machine = resolve_machine(request.machine_id.as_deref())?;
    if !machine.export_formats.contains(&"pes") {
        return Err(ApiError::unprocessable(format!(
            "Le profil {} n'accepte pas le PES : choisissez un profil qui le propose (Brother, Pfaff) \
             ou exportez en DST.",
            machine.name
        )));
    }
    ensure_exportable(&request.motif, machine)?;

    let mut motif = request.motif.clone();
    if let Some(name) = request.name.as_deref() {
        if !name.trim().is_empty() {
            motif.name = name.trim().to_string();
        }
    }

    let export = export_pes(&motif)
        .map_err(|err| ApiError::internal(format!("Export PES impossible : {err}")))?;

    let mut headers = HeaderMap::new();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/octet-stream"),
    );
    let disposition = format!(
        "attachment; filename=\"{}.pes\"",
        sanitize_filename(&motif.name)
    );
    headers.insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_str(&disposition)
            .map_err(|_| ApiError::internal("Nom de fichier PES invalide."))?,
    );
    for (name, value) in [
        ("x-pes-bytes", export.data.len()),
        ("x-pes-points", export.stitches),
        ("x-pes-colors", export.color_count as usize),
        ("x-pes-color-changes", export.color_changes as usize),
    ] {
        headers.insert(
            HeaderName::from_static(name),
            HeaderValue::from_str(&value.to_string())
                .map_err(|_| ApiError::internal("Valeur d'en-tête invalide."))?,
        );
    }
    Ok((StatusCode::OK, headers, export.data).into_response())
}

fn sanitize_filename(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.is_empty() {
        "motif".to_string()
    } else {
        cleaned
    }
}

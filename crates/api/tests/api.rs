//! Tests des endpoints (sans serveur : appel direct du routeur Axum).

use std::io::Cursor;
use std::path::PathBuf;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use broderie_api::app;
use http_body_util::BodyExt;
use image::{ImageFormat, Rgba, RgbaImage};
use tower::ServiceExt;

fn router() -> Router {
    app(PathBuf::from("crates/api/tests/no-dist"))
}

async fn json_response(response: axum::response::Response) -> (StatusCode, serde_json::Value) {
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let value = serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null);
    (status, value)
}

async fn post_json(uri: &str, body: serde_json::Value) -> axum::response::Response {
    router()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(uri)
                .header("content-type", "application/json")
                .body(Body::from(body.to_string()))
                .unwrap(),
        )
        .await
        .unwrap()
}

fn multipart_body(parts: &[(&str, Option<&str>, &[u8])]) -> (String, Vec<u8>) {
    let boundary = "BRODERIE-BOUNDARY";
    let mut body: Vec<u8> = Vec::new();
    for (name, filename, data) in parts {
        body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
        match filename {
            Some(file) => body.extend_from_slice(
                format!(
                    "Content-Disposition: form-data; name=\"{name}\"; filename=\"{file}\"\r\n\
                     Content-Type: application/octet-stream\r\n\r\n"
                )
                .as_bytes(),
            ),
            None => body.extend_from_slice(
                format!("Content-Disposition: form-data; name=\"{name}\"\r\n\r\n").as_bytes(),
            ),
        }
        body.extend_from_slice(data);
        body.extend_from_slice(b"\r\n");
    }
    body.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
    (boundary.to_string(), body)
}

async fn post_multipart(parts: &[(&str, Option<&str>, &[u8])]) -> axum::response::Response {
    let (boundary, body) = multipart_body(parts);
    router()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/generate")
                .header(
                    "content-type",
                    format!("multipart/form-data; boundary={boundary}"),
                )
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .unwrap()
}

const SVG_SIMPLE: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg">
  <rect x="0" y="0" width="40" height="20" fill="#ff0000"/>
  <path d="M0 30 L40 30" stroke="#0000ff" fill="none"/>
</svg>"##;

fn bitmap_fixture() -> RgbaImage {
    let mut image = RgbaImage::from_pixel(100, 100, Rgba([0, 0, 0, 0]));
    for y in 10..90 {
        for x in 10..45 {
            image.put_pixel(x, y, Rgba([220, 40, 60, 255]));
        }
        for x in 55..90 {
            image.put_pixel(x, y, Rgba([30, 80, 180, 255]));
        }
    }
    image
}

fn png_fixture() -> Vec<u8> {
    let mut bytes = Vec::new();
    bitmap_fixture()
        .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
        .expect("PNG de test");
    bytes
}

fn jpeg_fixture() -> Vec<u8> {
    let mut bytes = Vec::new();
    image::DynamicImage::ImageRgba8(bitmap_fixture())
        .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Jpeg)
        .expect("JPEG de test");
    bytes
}

#[tokio::test]
async fn health_repond_ok() {
    let response = router()
        .oneshot(
            Request::builder()
                .uri("/api/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let (status, body) = json_response(response).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "ok");
}

#[tokio::test]
async fn presets_contiennent_machines_et_tissus() {
    let response = router()
        .oneshot(
            Request::builder()
                .uri("/api/presets")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let (status, body) = json_response(response).await;
    assert_eq!(status, StatusCode::OK);
    let machines = body["machines"].as_array().expect("machines");
    let fabrics = body["fabrics"].as_array().expect("fabrics");
    assert!(machines.len() >= 3);
    assert_eq!(fabrics.len(), 3);
    assert!(
        machines
            .iter()
            .any(|m| m["id"] == "pfaff_creative_expression_750")
    );
    assert!(fabrics.iter().any(|f| f["id"] == "jersey"));
}

#[tokio::test]
async fn demo_motif_a_739_points() {
    let response = router()
        .oneshot(
            Request::builder()
                .uri("/api/demo-motif")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let (status, body) = json_response(response).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["indicators"]["total_points"], 739);
    assert_eq!(body["motif"]["stitches"].as_array().unwrap().len(), 739);
    assert_eq!(body["quality"]["blocking"], false);
    assert_eq!(
        body["machine"]["id"],
        "pfaff_creative_expression_750_120_square"
    );
}

#[tokio::test]
async fn generate_svg_donne_deux_couleurs() {
    let (boundary, body) = multipart_body(&[
        ("artwork", Some("logo.svg"), SVG_SIMPLE),
        ("machine_id", None, b"pfaff_creative_expression_750"),
        ("fabric_id", None, b"coton"),
    ]);
    let response = router()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/generate")
                .header(
                    "content-type",
                    format!("multipart/form-data; boundary={boundary}"),
                )
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .unwrap();
    let (status, body) = json_response(response).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["indicators"]["color_count"], 2);
    assert!(body["indicators"]["total_points"].as_u64().unwrap() > 100);
    let types: Vec<String> = body["assignment"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| a["stitch_type"].as_str().unwrap().to_string())
        .collect();
    assert!(types.contains(&"fill".to_string()));
    assert!(types.contains(&"run".to_string()));
    assert_eq!(body["quality"]["results"].as_array().unwrap().len(), 11);
}

#[tokio::test]
async fn generate_png_donne_un_motif() {
    let png = png_fixture();
    let response = post_multipart(&[
        ("artwork", Some("logo.png"), &png),
        (
            "machine_id",
            None,
            b"pfaff_creative_expression_750_120_square",
        ),
        ("fabric_id", None, b"coton"),
        ("max_colors", None, b"4"),
        ("target_width_mm", None, b"60"),
        ("simplify_mm", None, b"0.4"),
    ])
    .await;
    let (status, body) = json_response(response).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body["indicators"]["total_points"].as_u64().unwrap() > 0);
    assert!(body["indicators"]["color_count"].as_u64().unwrap() <= 4);
    assert_eq!(body["quality"]["results"].as_array().unwrap().len(), 11);
    assert!(!body["assignment"].as_array().unwrap().is_empty());
}

#[tokio::test]
async fn generate_jpeg_donne_un_motif() {
    let jpeg = jpeg_fixture();
    let response = post_multipart(&[
        ("artwork", Some("logo.jpg"), &jpeg),
        (
            "machine_id",
            None,
            b"pfaff_creative_expression_750_120_square",
        ),
        ("fabric_id", None, b"coton"),
        ("target_width_mm", None, b"60"),
    ])
    .await;
    let (status, body) = json_response(response).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body["indicators"]["total_points"].as_u64().unwrap() > 0);
    assert_eq!(body["quality"]["results"].as_array().unwrap().len(), 11);
}

#[tokio::test]
async fn generate_png_corrompu_refuse_en_422_francais() {
    let png = [0x89u8, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A, 0, 0, 0];
    let response = post_multipart(&[
        ("artwork", Some("photo.png"), &png),
        ("machine_id", None, b"pfaff_creative_expression_750"),
        ("fabric_id", None, b"coton"),
    ])
    .await;
    let (status, body) = json_response(response).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let message = body["message"].as_str().unwrap();
    assert!(
        message.contains("illisible") || message.contains("corrompue"),
        "{message}"
    );
    assert!(!message.contains("plus tard"), "{message}");
}

#[tokio::test]
async fn generate_max_colors_hors_bornes_refuse_en_422() {
    let png = png_fixture();
    let response = post_multipart(&[
        ("artwork", Some("logo.png"), &png),
        (
            "machine_id",
            None,
            b"pfaff_creative_expression_750_120_square",
        ),
        ("fabric_id", None, b"coton"),
        ("max_colors", None, b"99"),
    ])
    .await;
    let (status, body) = json_response(response).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let message = body["message"].as_str().unwrap();
    assert!(message.contains("couleurs"), "{message}");
    assert!(message.contains("16"), "{message}");
}

#[tokio::test]
async fn generate_hors_cadre_reste_genere_puis_export_refuse() {
    let png = png_fixture();
    let response = post_multipart(&[
        ("artwork", Some("logo.png"), &png),
        (
            "machine_id",
            None,
            b"pfaff_creative_expression_750_120_square",
        ),
        ("fabric_id", None, b"coton"),
        ("target_width_mm", None, b"200"),
        // Deux aplats de couleur : le mode zones conserve l'emprise réelle
        // (le mode lignes, résolu automatiquement, suit le squelette).
        ("digitize_mode", None, b"zones"),
    ])
    .await;
    let (status, body) = json_response(response).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["quality"]["blocking"], true);
    let t9 = body["quality"]["results"]
        .as_array()
        .unwrap()
        .iter()
        .find(|rule| rule["id"] == "T9")
        .expect("règle T9");
    assert_eq!(t9["ok"], false);

    let export = post_json(
        "/api/export/dst",
        serde_json::json!({
            "motif": body["motif"],
            "machine_id": "pfaff_creative_expression_750_120_square"
        }),
    )
    .await;
    let (status, body) = json_response(export).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(body["message"].as_str().unwrap().contains("Export refusé"));
}

#[tokio::test]
async fn generate_artwork_trop_volumineux_refuse_avant_decodage() {
    let mut bytes = vec![0x89u8, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    bytes.resize(10 * 1024 * 1024 + 1, 0);
    let response = post_multipart(&[("artwork", Some("trop.png"), &bytes)]).await;
    let (status, body) = json_response(response).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(body["message"].as_str().unwrap().contains("volumineux"));
}

#[tokio::test]
async fn export_hors_cadre_refuse_en_422() {
    let motif = serde_json::json!({
        "name": "trop grand",
        "width_mm": 400.0,
        "height_mm": 400.0,
        "area_mm2": 0.0,
        "metadata_complete": true,
        "stitches": [
            {"x": 0.0, "y": 0.0, "length": 2.0, "stitch_type": "run"},
            {"x": 10.0, "y": 10.0, "length": 2.0, "stitch_type": "run"}
        ]
    });
    let response = post_json(
        "/api/export/dst",
        serde_json::json!({
            "motif": motif,
            "machine_id": "pfaff_creative_expression_750"
        }),
    )
    .await;
    let (status, body) = json_response(response).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let message = body["message"].as_str().unwrap();
    assert!(message.contains("Export refusé"), "{message}");
    assert!(message.contains("360"), "{message}");
}

#[tokio::test]
async fn export_nominal_commence_par_la() {
    let motif = broderie_engine::demo::demo_motif();
    let payload = serde_json::json!({
        "motif": motif,
        "machine_id": "pfaff_creative_expression_750"
    });
    let response = post_json("/api/export/dst", payload).await;
    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response
            .headers()
            .get("x-dst-records")
            .unwrap()
            .to_str()
            .unwrap(),
        "743"
    );
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(bytes.len(), 2741);
    assert!(bytes.starts_with(b"LA:"));
}

#[tokio::test]
async fn correction_t4_fonctionne_et_reevalue() {
    let motif = broderie_engine::demo::demo_motif();
    let payload = serde_json::json!({
        "motif": motif,
        "machine_id": "pfaff_creative_expression_750",
        "rule": "T4",
        "indices": []
    });
    let response = post_json("/api/correct", payload).await;
    let (status, body) = json_response(response).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(
        body["message"]
            .as_str()
            .unwrap()
            .contains("aucun point de couverture")
    );
}

#[tokio::test]
async fn correction_inconnue_explique_en_francais() {
    let motif = broderie_engine::demo::demo_motif();
    let payload = serde_json::json!({
        "motif": motif,
        "machine_id": "pfaff_creative_expression_750",
        "rule": "T2",
        "indices": [0]
    });
    let (status, body) = json_response(post_json("/api/correct", payload).await).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let message = body["message"].as_str().unwrap();
    assert!(message.contains("T2"), "{message}");
    assert!(
        message.contains("pas corrigeable automatiquement"),
        "{message}"
    );
}

#[tokio::test]
async fn correction_t10_decoupe_et_reevalue() {
    let motif = serde_json::json!({
        "name": "long",
        "width_mm": 15.0,
        "height_mm": 1.0,
        "area_mm2": 0.0,
        "metadata_complete": true,
        "stitches": [
            {"x": 0.0, "y": 0.0, "length": 2.0, "stitch_type": "run"},
            {"x": 15.0, "y": 0.0, "length": 15.0, "stitch_type": "run"}
        ]
    });
    let payload = serde_json::json!({
        "motif": motif,
        "machine_id": "pfaff_creative_expression_750",
        "rule": "T10",
        "indices": [1]
    });
    let (status, body) = json_response(post_json("/api/correct", payload).await).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["motif"]["stitches"].as_array().unwrap().len(), 4);
    let t10 = body["quality"]["results"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["id"] == "T10")
        .unwrap();
    assert_eq!(t10["ok"], true);
}

#[tokio::test]
async fn presets_exposent_les_formats_exportables() {
    let response = router()
        .oneshot(
            Request::builder()
                .uri("/api/presets")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let (status, body) = json_response(response).await;
    assert_eq!(status, StatusCode::OK);
    let machines = body["machines"].as_array().unwrap();
    let brother = machines
        .iter()
        .find(|m| m["id"] == "brother_pe800")
        .expect("profil Brother");
    assert_eq!(brother["export_formats"], serde_json::json!(["dst", "pes"]));
    let janome = machines
        .iter()
        .find(|m| m["id"] == "janome_mc500e")
        .expect("profil Janome");
    assert_eq!(janome["export_formats"], serde_json::json!(["dst"]));
}

#[tokio::test]
async fn export_pes_nominal_conserve_les_couleurs() {
    let motif = broderie_engine::demo::demo_motif();
    let response = post_json(
        "/api/export/pes",
        serde_json::json!({
            "motif": motif,
            "machine_id": "pfaff_creative_expression_750"
        }),
    )
    .await;
    assert_eq!(response.status(), StatusCode::OK);
    let headers = response.headers().clone();
    assert_eq!(headers.get("x-pes-points").unwrap(), "739");
    assert_eq!(headers.get("x-pes-colors").unwrap(), "2");
    assert_eq!(headers.get("x-pes-color-changes").unwrap(), "1");
    assert!(
        headers
            .get("content-disposition")
            .unwrap()
            .to_str()
            .unwrap()
            .ends_with(".pes\"")
    );
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    assert!(bytes.starts_with(b"#PES0001"));
    assert_eq!(u32::from_le_bytes(bytes[8..12].try_into().unwrap()), 12);
    assert_eq!(
        headers.get("x-pes-bytes").unwrap(),
        bytes.len().to_string().as_str()
    );
    assert_eq!(&bytes[bytes.len() - 2..], &[0xFF, 0x00]);
}

#[tokio::test]
async fn export_pes_refuse_sur_un_profil_sans_pes() {
    let motif = broderie_engine::demo::demo_motif();
    let response = post_json(
        "/api/export/pes",
        serde_json::json!({
            "motif": motif,
            "machine_id": "generic_dst"
        }),
    )
    .await;
    let (status, body) = json_response(response).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(
        body["message"]
            .as_str()
            .unwrap()
            .contains("n'accepte pas le PES")
    );
}

#[tokio::test]
async fn export_pes_bloque_par_le_cadre() {
    let motif = serde_json::json!({
        "name": "trop grand",
        "width_mm": 400.0,
        "height_mm": 400.0,
        "area_mm2": 0.0,
        "metadata_complete": true,
        "stitches": [
            {"x": 0.0, "y": 0.0, "length": 2.0, "stitch_type": "run"},
            {"x": 10.0, "y": 10.0, "length": 2.0, "stitch_type": "run"}
        ]
    });
    let response = post_json(
        "/api/export/pes",
        serde_json::json!({ "motif": motif, "machine_id": "brother_pe800" }),
    )
    .await;
    let (status, body) = json_response(response).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    let message = body["message"].as_str().unwrap();
    assert!(message.contains("Export refusé"), "{message}");
    assert!(message.contains("130"), "{message}");
}

#[tokio::test]
async fn optimise_reduit_une_polyligne_dense() {
    let mut stitches = Vec::new();
    for index in 0..12 {
        stitches.push(serde_json::json!({
            "x": index as f64 * 0.5,
            "y": 0.0,
            "length": 0.5,
            "stitch_type": "run",
            "underlayer": true,
            "color_index": 0
        }));
    }
    let motif = serde_json::json!({
        "name": "polyligne",
        "width_mm": 5.5,
        "height_mm": 0.0,
        "area_mm2": 0.0,
        "metadata_complete": true,
        "stitches": stitches
    });
    let response = post_json(
        "/api/optimize",
        serde_json::json!({
            "motif": motif,
            "machine_id": "pfaff_creative_expression_750"
        }),
    )
    .await;
    let (status, body) = json_response(response).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let before = body["report"]["before"]["points"].as_u64().unwrap();
    let after = body["report"]["after"]["points"].as_u64().unwrap();
    assert_eq!(before, 12);
    assert!(after < before, "points après {after}");
    assert_eq!(body["report"]["improved"], true);
    assert_eq!(
        body["payload"]["motif"]["stitches"]
            .as_array()
            .unwrap()
            .len() as u64,
        after
    );
    assert!(
        body["payload"]["warnings"][0]
            .as_str()
            .unwrap()
            .contains("Optimisation")
    );
}

#[tokio::test]
async fn optimise_laisse_un_motif_deja_optimal() {
    let motif = broderie_engine::demo::demo_motif();
    let response = post_json(
        "/api/optimize",
        serde_json::json!({
            "motif": motif,
            "machine_id": "pfaff_creative_expression_750"
        }),
    )
    .await;
    let (status, body) = json_response(response).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["report"]["after"]["points"], 739);
    assert_eq!(body["report"]["improved"], false);
    assert_eq!(body["payload"]["quality"]["failed_count"], 0);
}

#[tokio::test]
async fn motif_de_40_000_points_n_est_pas_refuse_413() {
    let stitches: Vec<serde_json::Value> = (0..40_000)
        .map(|index| {
            serde_json::json!({
                "x": (index % 100) as f64,
                "y": (index / 400) as f64,
                "length": 1.0,
                "stitch_type": "run",
                "underlayer": false,
                "color_index": 0
            })
        })
        .collect();
    let motif = serde_json::json!({
        "name": "grand motif",
        "width_mm": 100.0,
        "height_mm": 100.0,
        "area_mm2": 10_000.0,
        "metadata_complete": true,
        "stitches": stitches
    });
    let body = serde_json::to_vec(&serde_json::json!({
        "motif": motif,
        "machine_id": "pfaff_creative_expression_750_120_square"
    }))
    .unwrap();
    assert!(
        body.len() > 2 * 1024 * 1024,
        "le motif de test doit dépasser l'ancienne limite Axum de 2 Mio ({} octets)",
        body.len()
    );

    let response = router()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/optimize")
                .header("content-type", "application/json")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .unwrap();
    let (status, body) = json_response(response).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["report"]["before"]["points"], 40_000);
}

#[tokio::test]
async fn optimise_refuse_un_motif_vide() {
    let motif = serde_json::json!({
        "name": "vide",
        "width_mm": 0.0,
        "height_mm": 0.0,
        "area_mm2": 0.0,
        "metadata_complete": true,
        "stitches": []
    });
    let response = post_json(
        "/api/optimize",
        serde_json::json!({ "motif": motif, "machine_id": "pfaff_creative_expression_750" }),
    )
    .await;
    let (status, body) = json_response(response).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(
        body["message"]
            .as_str()
            .unwrap()
            .contains("Aucun motif à optimiser")
    );
}

#[tokio::test]
async fn compose_forme_et_lettrage_donnent_un_motif() {
    let response = post_json(
        "/api/compose",
        serde_json::json!({
            "name": "Badge studio",
            "machine_id": "pfaff_creative_expression_750",
            "fabric_id": "coton",
            "elements": [
                {
                    "type": "frame",
                    "width_mm": 40.0,
                    "height_mm": 24.0,
                    "thickness_mm": 2.0,
                    "color_index": 1
                },
                {
                    "type": "text",
                    "text": "AB",
                    "height_mm": 10.0,
                    "stroke_width_mm": 1.6,
                    "letter_spacing_mm": 0.4,
                    "style": "satin",
                    "color_index": 0
                }
            ]
        }),
    )
    .await;
    let (status, body) = json_response(response).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["motif"]["name"], "Badge studio");
    assert_eq!(body["indicators"]["color_count"], 2);
    assert!(body["indicators"]["total_points"].as_u64().unwrap() > 100);
    assert_eq!(body["quality"]["results"].as_array().unwrap().len(), 11);
    assert_eq!(body["machine"]["id"], "pfaff_creative_expression_750");
}

#[tokio::test]
async fn compose_vide_est_refuse_en_422_francais() {
    let response = post_json(
        "/api/compose",
        serde_json::json!({
            "elements": [],
            "machine_id": "pfaff_creative_expression_750",
            "fabric_id": "coton"
        }),
    )
    .await;
    let (status, body) = json_response(response).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(
        body["message"]
            .as_str()
            .unwrap()
            .contains("composition est vide")
    );
}

#[tokio::test]
async fn edit_rotation_90_echange_largeur_et_hauteur() {
    let motif = broderie_engine::demo::demo_motif();
    let (width, height) = (motif.width_mm, motif.height_mm);
    let response = post_json(
        "/api/edit",
        serde_json::json!({
            "motif": motif,
            "machine_id": "pfaff_creative_expression_750",
            "fabric_id": "coton",
            "operation": { "op": "rotate", "deg": 90.0 }
        }),
    )
    .await;
    let (status, body) = json_response(response).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let edited_width = body["motif"]["width_mm"].as_f64().unwrap();
    let edited_height = body["motif"]["height_mm"].as_f64().unwrap();
    assert!((edited_width - height).abs() < 1e-6);
    assert!((edited_height - width).abs() < 1e-6);
    assert!(
        body["warnings"][0]
            .as_str()
            .unwrap()
            .contains("tourné de 90")
    );
    assert_eq!(body["quality"]["results"].as_array().unwrap().len(), 11);
}

#[tokio::test]
async fn presets_exposent_tous_les_cadres_pfaff_750() {
    let response = router()
        .oneshot(
            Request::builder()
                .uri("/api/presets")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let (status, body) = json_response(response).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body["default_machine_id"],
        "pfaff_creative_expression_750_120_square"
    );

    let machines = body["machines"].as_array().expect("machines");
    let hoops: Vec<&serde_json::Value> = machines
        .iter()
        .filter(|machine| {
            machine["name"]
                .as_str()
                .map(|name| name.contains("creative expression 750"))
                .unwrap_or(false)
        })
        .collect();

    let labels: Vec<&str> = hoops
        .iter()
        .map(|hoop| hoop["hoop_label"].as_str().expect("hoop_label"))
        .collect();
    let expected = [
        "Grand Dream 360 × 350 mm",
        "Deluxe 360 × 200 mm",
        "Elite 260 × 200 mm",
        "Grand Endless 260 × 150 mm",
        "Master 240 × 150 mm",
        "Grand Metal 240 × 150 mm",
        "Quilters 200 × 200 mm",
        "Metal 180 × 130 mm",
        "Endless II 180 × 100 mm",
        "All Fabric II 150 × 150 mm",
        "120 Square 120 × 120 mm",
        "Petite Metal 100 × 100 mm",
        "Petite Square 80 × 80 mm",
        "Petite Spring 40 × 40 mm",
    ];
    assert_eq!(hoops.len(), expected.len(), "nombre de cadres Pfaff 750");
    for label in expected {
        assert!(labels.contains(&label), "cadre manquant : {label}");
    }
    for hoop in &hoops {
        assert_eq!(hoop["max_stitch_mm"], serde_json::json!(6.0));
        assert_eq!(hoop["export_formats"], serde_json::json!(["dst", "pes"]));
        assert!(hoop["max_width_mm"].as_f64().unwrap() > 0.0);
        assert!(hoop["max_height_mm"].as_f64().unwrap() > 0.0);
    }
}

#[tokio::test]
async fn edit_refuse_une_operation_inconnue() {
    let motif = broderie_engine::demo::demo_motif();
    let response = post_json(
        "/api/edit",
        serde_json::json!({
            "motif": motif,
            "operation": { "op": "teleport", "where": "mars" }
        }),
    )
    .await;
    assert_eq!(response.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

fn ring_png() -> Vec<u8> {
    let mut image = RgbaImage::from_pixel(200, 200, Rgba([0, 0, 0, 0]));
    for y in 0..200 {
        for x in 0..200 {
            let dx = x as f64 + 0.5 - 100.0;
            let dy = y as f64 + 0.5 - 100.0;
            let radius = dx.hypot(dy);
            if radius < 60.0 {
                image.put_pixel(x, y, Rgba([221, 170, 204, 255]));
            } else if radius <= 80.0 {
                image.put_pixel(x, y, Rgba([20, 40, 90, 255]));
            }
        }
    }
    let mut bytes = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut bytes), ImageFormat::Png)
        .expect("PNG de test");
    bytes
}

#[tokio::test]
async fn generate_png_retire_le_fond_interieur_explicite() {
    let png = ring_png();
    let response = post_multipart(&[
        ("artwork", Some("anneau.png"), &png),
        ("machine_id", None, b"pfaff_creative_expression_750"),
        ("fabric_id", None, b"coton"),
        ("target_width_mm", None, b"60"),
        ("background_mode", None, b"color"),
        ("background_color", None, b"#ddaacc"),
        ("background_scope", None, b"all"),
        ("background_tolerance", None, b"24"),
    ])
    .await;
    let (status, body) = json_response(response).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body["indicators"]["total_points"].as_u64().unwrap() > 0);
    let assignment = body["assignment"].as_array().unwrap();
    assert_eq!(assignment.len(), 1, "{assignment:?}");
    assert!(
        !assignment[0]["color"]
            .as_str()
            .unwrap()
            .eq_ignore_ascii_case("#ddaacc"),
        "le fond intérieur ne doit produire aucune zone : {assignment:?}"
    );
    assert_eq!(body["quality"]["results"].as_array().unwrap().len(), 11);
}

#[tokio::test]
async fn generate_parametres_bitmap_invalides_refuses_en_422() {
    let png = png_fixture();
    let cases: Vec<(&str, &[u8], &str)> = vec![
        ("background_mode", b"color", "couleur"),
        ("background_color", b"bleu", "invalide"),
        ("satin_limit_mm", b"20", "satin"),
        ("exclude_colors", b"rouge", "exclue"),
    ];
    for (name, value, expected) in cases {
        let response = post_multipart(&[
            ("artwork", Some("logo.png"), &png),
            (
                "machine_id",
                None,
                b"pfaff_creative_expression_750_120_square",
            ),
            ("fabric_id", None, b"coton"),
            (name, None, value),
        ])
        .await;
        let (status, body) = json_response(response).await;
        assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{name} : {body}");
        let message = body["message"].as_str().unwrap_or("");
        assert!(
            message.to_lowercase().contains(expected),
            "{name} → {message}"
        );
    }
}

#[tokio::test]
async fn generate_exclude_colors_retire_la_zone_visee() {
    let png = png_fixture();
    let response = post_multipart(&[
        ("artwork", Some("logo.png"), &png),
        (
            "machine_id",
            None,
            b"pfaff_creative_expression_750_120_square",
        ),
        ("fabric_id", None, b"coton"),
        ("target_width_mm", None, b"60"),
        ("background_mode", None, b"none"),
        ("exclude_colors", None, b"#dc283c"),
    ])
    .await;
    let (status, body) = json_response(response).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let assignment = body["assignment"].as_array().unwrap();
    assert_eq!(assignment.len(), 1, "{assignment:?}");
    assert_eq!(body["indicators"]["color_count"], 1);
}

#[tokio::test]
async fn engines_exposent_le_moteur_classique() {
    let response = router()
        .oneshot(
            Request::builder()
                .uri("/api/engines")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let (status, body) = json_response(response).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["default_id"], "classique");
    let engines = body["engines"].as_array().expect("engines");
    assert!(
        engines
            .iter()
            .any(|engine| engine["id"] == "classique" && engine["name"].is_string()),
        "{engines:?}"
    );
    assert!(
        engines
            .iter()
            .any(|engine| engine["id"] == "moteur-h" && engine["name"].is_string()),
        "{engines:?}"
    );
}

#[tokio::test]
async fn health_expose_le_moteur_actif() {
    let response = router()
        .oneshot(
            Request::builder()
                .uri("/api/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let (status, body) = json_response(response).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["digitizer"], "classique");
}

#[tokio::test]
async fn generate_accepte_le_moteur_demande() {
    let response = post_multipart(&[
        ("artwork", Some("logo.svg"), SVG_SIMPLE),
        ("fabric_id", None, b"coton"),
        ("digitizer", None, b"classique"),
    ])
    .await;
    let (status, body) = json_response(response).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body["indicators"]["total_points"].as_u64().unwrap() > 100);
}

#[tokio::test]
async fn generate_png_avec_le_moteur_h() {
    let png = png_fixture();
    let response = post_multipart(&[
        ("artwork", Some("logo.png"), &png),
        ("fabric_id", None, b"coton"),
        ("digitizer", None, b"moteur-h"),
    ])
    .await;
    let (status, body) = json_response(response).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(body["indicators"]["total_points"].as_u64().unwrap() > 100);
    let assignment = body["assignment"].as_array().expect("assignment");
    assert!(!assignment.is_empty());
    let stitch_type = assignment[0]["stitch_type"].as_str().unwrap_or("");
    assert!(
        stitch_type == "fill+satin" || stitch_type == "satin" || stitch_type == "run",
        "{stitch_type}"
    );
}

#[tokio::test]
async fn generate_refuse_un_moteur_inconnu() {
    let response = post_multipart(&[
        ("artwork", Some("logo.svg"), SVG_SIMPLE),
        ("fabric_id", None, b"coton"),
        ("digitizer", None, b"inexistant"),
    ])
    .await;
    let (status, body) = json_response(response).await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
    let message = body["message"].as_str().unwrap_or("");
    assert!(
        message.contains("Moteur de numérisation inconnu"),
        "{message}"
    );
    assert!(message.contains("classique"), "{message}");
}

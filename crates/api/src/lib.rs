//! Service HTTP Axum : API JSON, export DST et service du frontend compilé.

pub mod error;
pub mod routes;

use std::path::PathBuf;

use axum::extract::{DefaultBodyLimit, Request};
use axum::http::StatusCode;
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::json;
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::services::{ServeDir, ServeFile};
use tower_http::trace::TraceLayer;

use crate::routes::{
    compose_handler, correct_handler, demo_handler, edit_handler, engines_handler,
    export_dst_handler, export_pes_handler, generate_handler, health_handler, optimize_handler,
    presets_handler,
};

/// Taille maximale d'une requête JSON ou multipart (motif complet renvoyé à
/// chaque correction, édition, optimisation ou export).
pub const MAX_REQUEST_BYTES: usize = 64 * 1024 * 1024;

/// Remplace la réponse 413 brute d'Axum/tower-http par le contrat d'erreur
/// français de l'API.
async fn payload_trop_volumineux(request: Request, next: Next) -> Response {
    let response = next.run(request).await;
    if response.status() == StatusCode::PAYLOAD_TOO_LARGE {
        return (
            StatusCode::PAYLOAD_TOO_LARGE,
            Json(json!({
                "erreur": true,
                "message": "Requête trop volumineuse : le motif dépasse la limite de 64 Mo. Réduisez le nombre de points ou la taille de la composition, puis réessayez."
            })),
        )
            .into_response();
    }
    response
}

/// Construit uniquement les routes de l'API (sans service de fichiers).
///
/// L'enveloppe desktop Tauri s'en sert et sert elle-même le front embarqué.
pub fn api_router() -> Router {
    Router::new()
        .route("/health", get(health_handler))
        .route("/engines", get(engines_handler))
        .route("/presets", get(presets_handler))
        .route("/demo-motif", get(demo_handler))
        .route("/generate", post(generate_handler))
        .route("/correct", post(correct_handler))
        .route("/optimize", post(optimize_handler))
        .route("/compose", post(compose_handler))
        .route("/edit", post(edit_handler))
        .route("/export/dst", post(export_dst_handler))
        .route("/export/pes", post(export_pes_handler))
        .layer(DefaultBodyLimit::max(MAX_REQUEST_BYTES))
        .layer(RequestBodyLimitLayer::new(MAX_REQUEST_BYTES))
        .layer(middleware::from_fn(payload_trop_volumineux))
}

/// Construit le routeur complet (API + fichiers statiques du front).
pub fn app(web_dir: PathBuf) -> Router {
    let index = web_dir.join("index.html");
    let static_files = ServeDir::new(&web_dir).not_found_service(ServeFile::new(index));

    Router::new()
        .nest("/api", api_router())
        .fallback_service(static_files)
        .layer(TraceLayer::new_for_http())
}

/// Répertoire du frontend compilé (variable d'environnement `WEB_DIR`, sinon
/// `apps/web/dist`).
pub fn web_dir_from_env() -> PathBuf {
    std::env::var("WEB_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("apps/web/dist"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Request as HttpRequest;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    #[tokio::test]
    async fn erreur_de_taille_est_en_francais() {
        let app = Router::new()
            .route("/", get(|| async { StatusCode::PAYLOAD_TOO_LARGE }))
            .layer(middleware::from_fn(payload_trop_volumineux));

        let response = app
            .oneshot(HttpRequest::builder().uri("/").body(Body::empty()).unwrap())
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
        let body = response.into_body().collect().await.unwrap().to_bytes();
        let body: serde_json::Value = serde_json::from_slice(&body).unwrap();
        assert_eq!(body["erreur"], true);
        assert!(body["message"].as_str().unwrap().contains("64 Mo"));
    }
}

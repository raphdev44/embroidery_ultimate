//! Fenêtre desktop : l'API Axum tourne dans le processus Tauri sur un port
//! loopback éphémère ; le front compilé est servi par ce même serveur, donc
//! l'interface et `/api` restent de même origine.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use axum::{
    body::Body,
    http::{HeaderValue, StatusCode, Uri, header},
    response::{IntoResponse, Response},
    Router,
};
use tauri::{AppHandle, AssetResolver, Wry};

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            // Le socket est réservé tout de suite : la fenêtre peut se connecter
            // pendant que la tâche Axum démarre.
            let listener = std::net::TcpListener::bind(("127.0.0.1", 0))?;
            listener.set_nonblocking(true)?;
            let port = listener.local_addr()?.port();
            let handle = app.handle().clone();

            std::thread::spawn(move || {
                let runtime = tokio::runtime::Builder::new_multi_thread()
                    .enable_all()
                    .build()
                    .expect("runtime Tokio du serveur desktop");
                runtime.block_on(async move {
                    let listener = match tokio::net::TcpListener::from_std(listener) {
                        Ok(listener) => listener,
                        Err(err) => {
                            eprintln!("Serveur desktop : socket invalide ({err}).");
                            return;
                        }
                    };
                    println!("Atelier de broderie — interface locale sur http://127.0.0.1:{port}");
                    if let Err(err) = axum::serve(listener, router(handle)).await {
                        eprintln!("Le serveur desktop s'est arrêté : {err}");
                    }
                });
            });

            let url = tauri::Url::parse(&format!("http://127.0.0.1:{port}"))?;
            tauri::WebviewWindowBuilder::new(app, "main", tauri::WebviewUrl::External(url))
                .title("Atelier de broderie")
                .inner_size(1440.0, 900.0)
                .min_inner_size(1024.0, 700.0)
                .center()
                .build()?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("impossible de lancer Atelier de broderie");
}

/// Routes API + front embarqué par Tauri (`frontendDist`).
fn router(app: AppHandle) -> Router {
    Router::new()
        .nest("/api", broderie_api::api_router())
        .fallback(move |uri: Uri| {
            let app = app.clone();
            async move { serve_asset(app.asset_resolver(), uri).await }
        })
}

async fn serve_asset(resolver: AssetResolver<Wry>, uri: Uri) -> Response {
    let mut path = uri.path().trim_start_matches('/').to_string();
    if path.is_empty() {
        path = "index.html".to_string();
    }

    let asset = resolver.get(path.clone()).or_else(|| {
        // Les routes du SPA (sans extension) retombent sur index.html ; un
        // asset manquant garde un 404 au lieu de renvoyer du HTML.
        if path.contains('.') {
            None
        } else {
            resolver.get("index.html".to_string())
        }
    });

    match asset {
        Some(asset) => {
            let mime = asset.mime_type().to_string();
            let mut response = Response::new(Body::from(asset.bytes().to_vec()));
            response.headers_mut().insert(
                header::CONTENT_TYPE,
                HeaderValue::from_str(&mime)
                    .unwrap_or_else(|_| HeaderValue::from_static("application/octet-stream")),
            );
            response
        }
        None => (
            StatusCode::NOT_FOUND,
            "Interface introuvable : compilez d'abord apps/web.",
        )
            .into_response(),
    }
}

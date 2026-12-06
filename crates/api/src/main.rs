//! Serveur local : API + frontend sur http://127.0.0.1:8080 (port configurable).

use std::net::SocketAddr;

use broderie_api::{app, web_dir_from_env};

#[tokio::main]
async fn main() {
    let port: u16 = match std::env::var("PORT") {
        Ok(value) => match value.trim().parse::<u16>() {
            // Un port 0 laisserait le système choisir un port imprévisible :
            // on revient sur le port par défaut avec un avertissement clair.
            Ok(0) => {
                eprintln!(
                    "PORT=0 n'est pas utilisable pour cette application : démarrage sur le port 8080."
                );
                8080
            }
            Ok(port) => port,
            Err(_) => {
                eprintln!(
                    "Le port « {value} » n'est pas valide : utilisez un nombre entre 1 et 65535."
                );
                std::process::exit(2);
            }
        },
        Err(_) => 8080,
    };

    let web_dir = web_dir_from_env();
    let address = SocketAddr::from(([127, 0, 0, 1], port));

    let listener = match tokio::net::TcpListener::bind(address).await {
        Ok(listener) => listener,
        Err(err) => {
            eprintln!(
                "Impossible de démarrer sur http://127.0.0.1:{port} : {err}. \
                 Le port est peut-être déjà utilisé ; choisissez-en un autre avec PORT=8081."
            );
            std::process::exit(1);
        }
    };

    if !web_dir.join("index.html").exists() {
        eprintln!(
            "Attention : le frontend compilé est introuvable dans « {} ». \
             Lancez « npm --prefix apps/web run build » (ou définissez WEB_DIR).",
            web_dir.display()
        );
    }

    let bound = listener
        .local_addr()
        .map(|addr| addr.port())
        .unwrap_or(port);
    println!("Broderie MVP — serveur local prêt sur http://127.0.0.1:{bound}");
    println!("Interface : http://127.0.0.1:{bound}/   ·   API : /api/health");

    if let Err(err) = axum::serve(listener, app(web_dir)).await {
        eprintln!("Le serveur s'est arrêté sur une erreur : {err}");
        std::process::exit(1);
    }
}

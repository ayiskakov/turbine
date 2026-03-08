//! Turbine server binary — Axum-based HTTP + WebSocket server.
//!
//! Starts the server on `0.0.0.0:8080`, optionally connects to NATS for
//! cross-node pub/sub, and serves WebSocket and REST endpoints.

mod app;
mod config;
mod http;
mod nats;
mod ws;

use std::net::SocketAddr;
use std::sync::Arc;
use turbine_core::{Engine, EngineConfig};

#[tokio::main]
async fn main() {
    let addr: SocketAddr = "0.0.0.0:8080".parse().unwrap();

    // Dev secrets — replace with environment-based config for production.
    let jwt_hs256_secret = Arc::new("devsecret".to_string());
    let publish_key = Arc::new("devkey".to_string());

    // NATS broker connection settings (from env or defaults).
    let nats_url =
        std::env::var("NATS_URL").unwrap_or_else(|_| "nats://127.0.0.1:4222".to_string());
    let nats_prefix = std::env::var("NATS_PREFIX").unwrap_or_else(|_| "turbine".to_string());

    // Attempt to connect to NATS; fall back to single-node mode on failure.
    let nats_broker = match nats::NatsBroker::connect(&nats_url, &nats_prefix).await {
        Ok(b) => Some(Arc::new(b)),
        Err(e) => {
            eprintln!("NATS disabled (connect failed): {}", e);
            // run without broker

            let engine = Arc::new(Engine::new(EngineConfig::default()));
            let state = app::AppState {
                engine,
                publish_key,
                jwt_hs256_secret,
            };

            let app = app::build_app(state);

            let listener = tokio::net::TcpListener::bind(addr).await.unwrap();

            println!("turbine listening on: http://{}", addr);

            axum::serve(listener, app).await.unwrap();

            return;
        }
    }
    .unwrap();

    // engine with broker publisher
    let engine = Arc::new(Engine::new(EngineConfig::default()).with_broker(nats_broker.clone()));

    // Spawn subscriber loop
    {
        let engine_for_loop = engine.clone();
        let broker_for_loop = nats_broker.clone();

        tokio::spawn(async move {
            if let Err(e) = broker_for_loop.subscribe_loop(engine_for_loop).await {
                eprintln!("NATS subscribe loop stopped: {}", e);
            }
        });
    }

    let state = app::AppState {
        engine,
        publish_key,
        jwt_hs256_secret,
    };

    let app = app::build_app(state);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    println!("turbine listening on: http://{}", addr);

    axum::serve(listener, app).await.unwrap();
}

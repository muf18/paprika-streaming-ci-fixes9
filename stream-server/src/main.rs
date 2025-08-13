use axum::{routing::get, Router};
use axum::extract::State;
use axum::response::IntoResponse;
use axum::extract::ws::{WebSocketUpgrade, Message, WebSocket};
use std::sync::Arc;
use tokio::sync::broadcast;
use tokio::task;
use futures::{StreamExt, SinkExt};
use stream_core::{adapter::{Dummy, ExchangeAdapter}, aggregator::Aggregator};
use proto;

#[derive(Clone)]
struct AppState {
    tx: broadcast::Sender<Vec<u8>>,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt().with_env_filter("info").init();
    let (tx, _rx) = broadcast::channel::<Vec<u8>>(64);
    let state = AppState { tx };

    // Spawn a background task that generates synthetic ticks
    task::spawn(generator(state.clone()));

    let app = Router::new()
        .route("/ws", get(ws_handler))
        .with_state(state);

    let addr = std::net::SocketAddr::from(([0,0,0,0], 8080));
    tracing::info!("listening on {}", addr);
    axum::Server::bind(&addr).serve(app.into_make_service()).await.unwrap();
}

async fn generator(state: AppState) {
    let adapter = Dummy::default();
    let mut agg = Aggregator::new();
    let stream = adapter.stream_trades(vec!["BTC/USD".to_string()]).await.unwrap();
    tokio::pin!(stream);
    while let Some(tick) = stream.next().await {
        for up in agg.on_tick(&tick) {
            let mut buf = Vec::new();
            prost::Message::encode(&up, &mut buf).unwrap();
            let _ = state.tx.send(buf);
        }
    }
}

async fn ws_handler(State(state): State<AppState>, ws: WebSocketUpgrade) -> impl IntoResponse {
    ws.on_upgrade(move |socket| client_ws(state, socket))
}

async fn client_ws(state: AppState, mut socket: WebSocket) {
    let mut rx = state.tx.subscribe();
    // ignore incoming client messages
    tokio::spawn(async move {
        while let Some(Ok(_m)) = socket.recv().await { /* ignore */ }
    });
    while let Ok(bytes) = rx.recv().await {
        if socket.send(Message::Binary(bytes)).await.is_err() { break; }
    }
}

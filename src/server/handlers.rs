use crate::database::AsnStore;
use crate::server::response::LookupResponse;
use axum::http::Method;
use axum::{
    Router,
    extract::{Path, State},
    http::StatusCode,
    response::{Html, IntoResponse, Json, Response},
    routing::get,
};
use std::net::IpAddr;
use std::sync::Arc;
use tokio::sync::RwLock;
use tower_http::cors::{Any, CorsLayer};
use tracing::{debug, warn};

/// Application state shared across handlers
#[derive(Clone)]
pub struct AppState {
    pub store: Arc<RwLock<AsnStore>>, // Changed to RwLock
}

/// Create the router with all routes
pub fn create_router(store: Arc<RwLock<AsnStore>>) -> Router {
    let state = AppState { store };

    let cors = CorsLayer::new()
        .allow_origin(Any) // Allow any origin
        .allow_methods([Method::GET]); // Allow only GET

    Router::new()
        .route("/", get(index))
        .route("/health", get(health))
        .route("/v1/as/ip/{ip}", get(lookup_ip))
        .layer(cors)
        .with_state(Arc::new(state))
}

/// Index page - simple info
async fn index() -> Html<&'static str> {
    Html(
        r#"
        <!DOCTYPE html>
        <html>
        <head>
            <title>iptoasn-server</title>
            <style>
                body { font-family: sans-serif; max-width: 800px; margin: 50px auto; padding: 20px; }
                code { background: #f4f4f4; padding: 2px 6px; border-radius: 3px; }
                h1 { color: #333; }
            </style>
        </head>
        <body>
            <h1>IP to ASN Lookup Service</h1>
            <p>This service provides IP to ASN lookups.</p>

            <h2>API Endpoints</h2>
            <ul>
                <li><code>GET /v1/as/ip/{ip}</code> - Look up an IP address</li>
                <li><code>GET /health</code> - Health check</li>
            </ul>

            <h2>Example</h2>
            <p><a href="/v1/as/ip/8.8.8.8">GET /v1/as/ip/8.8.8.8</a></p>
        </body>
        </html>
        "#,
    )
}

/// Health check endpoint
async fn health(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let store = state.store.read().await; // Read lock
    let record_count = store.len();

    let response = serde_json::json!({
        "status": "healthy",
        "records": record_count,
    });

    (StatusCode::OK, Json(response))
}

/// Look up an IP address
async fn lookup_ip(State(state): State<Arc<AppState>>, Path(ip_str): Path<String>) -> Response {
    debug!("Looking up IP: {}", ip_str);

    // Parse IP address
    let ip = match ip_str.parse::<IpAddr>() {
        Ok(ip) => ip,
        Err(_) => {
            warn!("Invalid IP address: {}", ip_str);
            let response = LookupResponse::not_found(ip_str);
            return (StatusCode::BAD_REQUEST, Json(response)).into_response();
        }
    };

    // Acquire read lock and look up
    let store = state.store.read().await; // Read lock
    match store.lookup(ip) {
        Some(record) => {
            debug!("Found record for {}: AS{}", ip, record.number);
            let response = LookupResponse::found(ip.to_string(), record);
            (StatusCode::OK, Json(response)).into_response()
        }
        None => {
            debug!("No record found for {}", ip);
            let response = LookupResponse::not_found(ip.to_string());
            (StatusCode::NOT_FOUND, Json(response)).into_response()
        }
    }
}

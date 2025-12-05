use axum::{
    routing::{get, post},
    Router,
    extract::Path,
    Json,
};
use serde::{Serialize, Deserialize};
use std::net::SocketAddr;

#[derive(Serialize, Deserialize)]
struct ProposalRequest {
    new_program_buffer: String,
    description: String,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let app = Router::new()
        .route("/upgrade/propose", post(propose_upgrade))
        .route("/upgrade/:id/approve", post(approve_upgrade))
        .route("/upgrade/:id/execute", post(execute_upgrade))
        .route("/upgrade/:id/cancel", post(cancel_upgrade))
        .route("/upgrade/proposals", get(list_proposals))
        .route("/upgrade/:id/status", get(get_status))
        .route("/migration/start", post(start_migration))
        .route("/migration/progress", get(get_migration_progress));

    let addr = SocketAddr::from(([127,0,0,1],3000));
    println!("Backend running on {}", addr);

    axum::Server::bind(&addr)
        .serve(app.into_make_service())
        .await
        .unwrap();
}

async fn propose_upgrade(Json(body): Json<ProposalRequest>) -> Json<String> {
    Json("proposal-created-id-1".to_string())
}

async fn approve_upgrade(Path(id): Path<String>) -> Json<String> {
    Json(format!("approved proposal {}", id))
}

async fn execute_upgrade(Path(id): Path<String>) -> Json<String> {
    Json(format!("executed proposal {}", id))
}

async fn cancel_upgrade(Path(id): Path<String>) -> Json<String> {
    Json(format!("cancelled proposal {}", id))
}

async fn list_proposals() -> Json<String> {
    Json("[]".to_string())
}

async fn get_status(Path(id): Path<String>) -> Json<String> {
    Json(format!("status of {}", id))
}

async fn start_migration() -> Json<String> {
    Json("migration started".to_string())
}

async fn get_migration_progress() -> Json<String> {
    Json("migration progress 0%".to_string())
}

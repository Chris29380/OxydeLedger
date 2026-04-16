use axum::{
    extract::{Path, State},
    routing::{get, post},
    Json, Router,
};
use oxide_core::{in_memory::InMemoryEventStore, Repository};
use oxide_types::{account::{Account, AccountEvent}, EntityId};
use serde::Deserialize;
use std::sync::Arc;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use tokio::sync::RwLock;

struct AppState {
    repo: RwLock<Repository<Account, InMemoryEventStore<Account>>>,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "info".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let store = InMemoryEventStore::<Account>::default();
    let repo = Repository::new(store);
    let state = Arc::new(AppState { repo: RwLock::new(repo) });

    let app = Router::new()
        .route("/accounts/:id", get(get_account))
        .route("/accounts/:id/create", post(create_account))
        .route("/accounts/:id/deposit", post(deposit))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    tracing::info!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}

async fn get_account(
    Path(id): Path<uuid::Uuid>,
    State(state): State<Arc<AppState>>,
) -> Json<Account> {
    let repo = state.repo.read().await;
    let (account, _) = repo.get(&EntityId(id)).await.unwrap();
    Json(account)
}

#[derive(Deserialize)]
struct CreateAccount {
    name: String,
}

async fn create_account(
    Path(id): Path<uuid::Uuid>,
    State(state): State<Arc<AppState>>,
    Json(payload): Json<CreateAccount>,
) {
    let mut repo = state.repo.write().await;
    repo.save(
            &EntityId(id),
            vec![AccountEvent::Created { name: payload.name }],
            0,
        )
        .await
        .unwrap();
}

#[derive(Deserialize)]
struct Deposit {
    amount: i64,
}

async fn deposit(
    Path(id): Path<uuid::Uuid>,
    State(state): State<Arc<AppState>>,
    Json(payload): Json<Deposit>,
) {
    let mut repo = state.repo.write().await;
    let (_, version) = repo.get(&EntityId(id)).await.unwrap();
    repo.save(
            &EntityId(id),
            vec![AccountEvent::Deposited { amount: payload.amount }],
            version,
        )
        .await
        .unwrap();
}

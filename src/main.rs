mod db;
mod error;
mod handlers;
mod models;
mod state;
mod utils;

use std::env;

use axum::{
    Router,
    routing::{
        delete,
        get,
        patch,
        post,
        put,
    },
};

use tower_http::{
    cors::{
        Any,
        CorsLayer,
    },
    trace::TraceLayer,
};

use tracing::info;

use tracing_subscriber::{
    EnvFilter,
    layer::SubscriberExt,
    util::SubscriberInitExt,
};

use crate::{
    handlers::{
        analytics,
        create_snippet,
        delete_snippet,
        export_markdown,
        get_snippet,
        health,
        languages,
        list_snippets,
        update_favorite,
        update_snippet,
    },
    state::AppState,
};

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| {
                    EnvFilter::new(
                        "snippetvault_rust=debug,tower_http=debug"
                    )
                }),
        )
        .with(
            tracing_subscriber::fmt::layer()
        )
        .init();

    let database_url =
        env::var("DATABASE_URL")
            .unwrap_or_else(|_| {
                "sqlite://snippetvault.db"
                    .to_string()
            });

    let host =
        env::var("APP_HOST")
            .unwrap_or_else(|_| {
                "127.0.0.1".to_string()
            });

    let port =
        env::var("APP_PORT")
            .unwrap_or_else(|_| {
                "8080".to_string()
            });

    let pool =
        db::connect(&database_url)
            .await
            .expect(
                "Unable to connect to SQLite."
            );

    db::migrate(&pool)
        .await
        .expect(
            "Unable to run database migrations."
        );

    db::seed(&pool)
        .await
        .expect(
            "Unable to seed database."
        );

    let state =
        AppState {
            pool,
        };

    let cors =
        CorsLayer::new()
            .allow_origin(Any)
            .allow_methods(Any)
            .allow_headers(Any);

    let app =
        Router::new()

            .route(
                "/",
                get(root),
            )

            .route(
                "/api/health",
                get(health),
            )

            .route(
                "/api/snippets",
                get(list_snippets)
                    .post(create_snippet),
            )

            .route(
                "/api/snippets/{id}",
                get(get_snippet)
                    .put(update_snippet)
                    .delete(delete_snippet),
            )

            .route(
                "/api/snippets/{id}/favorite",
                patch(update_favorite),
            )

            .route(
                "/api/languages",
                get(languages),
            )

            .route(
                "/api/analytics/summary",
                get(analytics),
            )

            .route(
                "/api/export/markdown",
                get(export_markdown),
            )

            .layer(cors)

            .layer(
                TraceLayer::new_for_http()
            )

            .with_state(state);

    let address =
        format!(
            "{}:{}",
            host,
            port
        );

    let listener =
        tokio::net::TcpListener::bind(
            &address
        )
        .await
        .expect(
            "Unable to bind server address."
        );

    info!(
        "SnippetVault running at http://{}",
        address
    );

    info!(
        "API health check: http://{}/api/health",
        address
    );

    axum::serve(
        listener,
        app,
    )
    .await
    .expect(
        "Server failed."
    );
}

async fn root() -> &'static str {
    "SnippetVault Rust API is running."
}

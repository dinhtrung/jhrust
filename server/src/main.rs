use axum::Json;
use axum::{
    http::{header, HeaderValue, Method},
    middleware,
    routing::get,
    Router,
};
use jhrust::config::{MetricsConfig, PrometheusMetricLayer};
use std::net::SocketAddr;
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::ServeDir;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use utoipa::OpenApi;
use utoipa_scalar::{Scalar, Servable};

use jhrust::config::AppConfig;
use jhrust::db::create_pool;
use jhrust::handlers;
use jhrust::middleware::auth::auth_middleware;
use jhrust::openapi::ApiDoc;
use jhrust::AppState;

#[tokio::main]
async fn main() {
    // Load .env file first so RUST_LOG is available for tracing initialization
    dotenvy::dotenv().ok();

    // Initialize tracing (reads RUST_LOG from environment)
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "info,jhrust=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Load configuration
    let config = AppConfig::from_env();

    // Defense-in-depth: refuse to start if JWT_SECRET is set to a known-default
    // sentinel value. The docker-entrypoint.sh script catches this earlier in the
    // boot path for `docker run` workflows, but K8s static-manifest users (kubectl
    // apply -f without modifying app-secret.yml) can still get here with the
    // sentinel literal injected via envFrom: secretRef.
    if jhrust::config::sentinels::is_sentinel(&config.jwt_secret) {
        eprintln!(
            "FATAL: JWT_SECRET is set to a known-default sentinel value. \
             Refusing to start. See RELEASE_NOTES.md for migration guidance."
        );
        std::process::exit(1);
    }

    // Establish MongoDB connection
    tracing::info!("Connecting to MongoDB at {}", config.mongodb_uri);
    let db = create_pool(&config.mongodb_uri, &config.mongodb_database)
        .await
        .expect("Failed to connect to MongoDB");
    tracing::info!("Connected to MongoDB database: {}", config.mongodb_database);

    // Initialize Prometheus metrics
    let metrics_config = MetricsConfig::from_env();
    let metrics_handle = if metrics_config.enabled {
        tracing::info!(
            "Prometheus metrics enabled at {}",
            metrics_config.metrics_path
        );
        let (prometheus_layer, handle) = PrometheusMetricLayer::pair();
        Some((prometheus_layer, handle))
    } else {
        tracing::info!("Prometheus metrics disabled (METRICS_ENABLED=false)");
        None
    };

    // Build CORS layer.
    // Development: permissive (Any) so local frontends on arbitrary ports work.
    // Production: allowlist origins from CORS_ALLOWED_ORIGINS (comma-separated),
    // restrict methods/headers, refuse to start if the env var is missing or empty.
    let cors = if config.is_production() {
        let raw = std::env::var("CORS_ALLOWED_ORIGINS").unwrap_or_else(|_| {
            eprintln!("FATAL: CORS_ALLOWED_ORIGINS must be set in production. Refusing to start.");
            std::process::exit(1);
        });
        let allowed: Vec<HeaderValue> = raw
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .filter_map(|s| s.parse::<HeaderValue>().ok())
            .collect();
        if allowed.is_empty() {
            eprintln!("FATAL: CORS_ALLOWED_ORIGINS produced an empty allowlist (raw value: {:?}). Refusing to start.", raw);
            std::process::exit(1);
        }
        CorsLayer::new()
            .allow_origin(allowed)
            .allow_methods([
                Method::GET,
                Method::POST,
                Method::PUT,
                Method::DELETE,
                Method::OPTIONS,
            ])
            .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE])
    } else {
        CorsLayer::new()
            .allow_origin(Any)
            .allow_methods(Any)
            .allow_headers(Any)
    };

    // Build application state
    let state = AppState {
        db,
        config: config.clone(),
    };

    // Build application routes
    let mut app = Router::new()
        .nest("/api", api_routes(state.clone()))
        .nest("/management", handlers::management::routes())
        // OpenAPI documentation endpoints
        // Note: /swagger-ui/* is served from static files (JHipster's custom Swagger UI)
        // Scalar provides an alternative API documentation viewer
        .merge(Scalar::with_url("/scalar", ApiDoc::openapi()))
        // Spring Boot compatible endpoint for JHipster Angular UI
        .route("/v3/api-docs", get(openapi_json))
        .layer(TraceLayer::new_for_http())
        .layer(cors);

    // Add Prometheus metrics layer and endpoint
    if let Some((prometheus_layer, metrics_handle)) = metrics_handle {
        // Add the metrics endpoint at /management/prometheus
        app = app.route(
            "/management/prometheus",
            get(move || async move { metrics_handle.render() }),
        );
        // Add the layer to collect metrics from all routes
        app = app.layer(prometheus_layer);
    }

    // Add static file serving if configured
    if config.serve_static_files {
        let static_dir = config
            .static_files_dir
            .clone()
            .unwrap_or_else(|| "./static".to_string());

        tracing::info!("Serving static files from: {}", static_dir);

        // Serve static files with SPA fallback for Angular routes
        let static_service = ServeDir::new(&static_dir).fallback(
            handlers::static_files::spa_fallback_handler(static_dir.clone()),
        );

        app = app.fallback_service(static_service);
    } else {
        // Simple welcome message when not serving static files
        app = app.route("/", get(|| async { "Welcome to jhrust!" }));
    }

    let app = app.with_state(state);

    // Start server
    let addr = SocketAddr::from(([0, 0, 0, 0], config.app_port));
    tracing::info!("Starting {} server on {}", "jhrust", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

fn api_routes(state: AppState) -> Router<AppState> {
    // Routes that require authentication
    let protected_routes = Router::new()
        .nest("/users", handlers::user::routes())
        .nest("/admin/users", handlers::user::admin_routes())
        .nest("/authorities", handlers::user::authority_routes())
        .nest("/account", handlers::account::routes())
        .nest("/currencies", handlers::currency::routes())
        .nest("/wallets", handlers::wallet::routes())
        .nest("/categories", handlers::category::routes())
        .nest("/events", handlers::event::routes())
        .nest("/transactions", handlers::transaction::routes())
        .nest("/budgets", handlers::budget::routes())
        .nest(
            "/recurring-transactions",
            handlers::recurring_transaction::routes(),
        )
        // jhipster-needle-add-entity-route - JHipster will add entity routes here
        .layer(middleware::from_fn_with_state(
            state.clone(),
            auth_middleware,
        ));

    // Public routes (no authentication required)
    let public_routes = Router::new()
        .nest("/health", handlers::health::routes())
        // Registration routes (public for JWT authentication)
        .merge(handlers::account::public_routes())
        .nest("/authenticate", handlers::account::auth_routes());

    Router::new().merge(protected_routes).merge(public_routes)
}

/// Serve OpenAPI JSON at /v3/api-docs for JHipster Angular UI compatibility
async fn openapi_json() -> Json<utoipa::openapi::OpenApi> {
    Json(ApiDoc::openapi())
}

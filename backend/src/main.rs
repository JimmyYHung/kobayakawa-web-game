#![allow(dead_code, unused_variables, unused_mut)]
use kobayakawa_web::config::AppConfig;
use kobayakawa_web::repositories::{game_repository::GameRepository, room_repository::RoomRepository};
use kobayakawa_web::health;
use kobayakawa_web::routes::{games, rooms, ws as ws_routes};
use kobayakawa_web::services::{
    game_service::GameService, persistence::PersistenceService, room_service::RoomService,
};
use kobayakawa_web::ws::hub::WsHub;
use axum::{
    middleware,
    routing::{get, post},
    Router,
};
use tokio::signal;
use tower::ServiceBuilder;
use tower_http::{
    compression::CompressionLayer,
    cors::CorsLayer,
    services::{ServeDir, ServeFile},
    trace::TraceLayer,
};
use tracing::info;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Load configuration FIRST (before initializing tracing)
    let config = AppConfig::load().unwrap_or_default();
    let debug_enabled = config.debug.enabled;

    // Initialize tracing based on debug config
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| config.debug.get_rust_log_filter()),
        ))
        .with(tracing_subscriber::fmt::layer().json())
        .init();

    if debug_enabled {
        info!("Configuration loaded (debug: {})", debug_enabled);
    }

    // Initialize database
    let db_url =
        if config.database.url.starts_with("sqlite:") && !config.database.url.contains("mode=") {
            format!("{}?mode=rwc", config.database.url)
        } else {
            config.database.url.clone()
        };
    let pool = sqlx::SqlitePool::connect(&db_url).await?;
    
    if debug_enabled {
        info!("Database connected: {}", config.database.url);
    }

    // Run migrations
    sqlx::migrate!("./migrations").run(&pool).await?;
    
    if debug_enabled {
        info!("Migrations completed");
    }

    // Initialize services
    let persistence = PersistenceService::new(pool.clone());
    let room_repo = RoomRepository::new(persistence.clone());
    let game_repo = GameRepository::new(persistence.clone());
    let ws_hub = WsHub::new();
    let game_service = GameService::new(
        game_repo,
        RoomRepository::new(persistence.clone()),
        persistence.clone(),
    )
    .with_debug(debug_enabled)
    .with_ws_hub(ws_hub.clone());
    let room_service = RoomService::new(room_repo, persistence.clone())
        .with_ws_hub(ws_hub.clone())
        .with_game_service(game_service.clone());
    // Build CORS layer
    let origins: Vec<axum::http::HeaderValue> = config
        .cors
        .allowed_origins
        .iter()
        .filter_map(|o| o.parse().ok())
        .collect();
    let cors = CorsLayer::new()
        .allow_origin(origins)
        .allow_methods([
            axum::http::Method::GET,
            axum::http::Method::POST,
            axum::http::Method::PUT,
            axum::http::Method::DELETE,
            axum::http::Method::OPTIONS,
        ])
        .allow_headers([
            axum::http::header::CONTENT_TYPE,
            axum::http::header::AUTHORIZATION,
            "x-requested-with".parse().unwrap(),
            "x-player-id".parse().unwrap(),
        ])
        .allow_credentials(config.cors.allow_credentials);

    // Build router
    let room_router = Router::new()
        .route("/api/rooms", post(rooms::create_room))
        .route("/api/rooms/:room_id", get(rooms::get_room))
        .route("/api/rooms/code/:code", get(rooms::get_room_by_code))
        .route("/api/rooms/:room_id/join", post(rooms::join_room))
        .route("/api/rooms/code/:code/join", post(rooms::join_room_by_code))
        .route(
            "/api/rooms/code/:code/join-ai",
            post(rooms::join_ai_by_code),
        )
        .route("/api/rooms/:room_id/leave", post(rooms::leave_room))
        .route("/api/rooms/:room_id/ready", post(rooms::set_ready))
        .route("/api/rooms/:room_id/start", post(rooms::start_game))
        .route("/api/rooms/:room_id/settings", post(rooms::update_settings))
        .with_state(room_service.clone());

    let game_router = Router::new()
        .route("/api/games/:game_id/action", post(games::process_action))
        .route("/api/games/:game_id/bet", post(games::process_bet))
        .route("/api/games/:game_id/resolve", post(games::resolve_round))
        .route("/api/games/:game_id/continue", post(games::continue_round))
        .route("/api/games/:game_id/state", get(games::get_game_state))
        .route(
            "/api/games/:game_id/action/timeout",
            post(games::handle_action_timeout),
        )
        .route(
            "/api/games/:game_id/bet/timeout",
            post(games::handle_bet_timeout),
        )
        .route(
            "/api/games/:game_id/controller",
            post(games::set_player_controller),
        )
        .with_state(game_service.clone());

    let ws_router = Router::new()
        .route("/ws/rooms/:room_id", get(ws_routes::ws_handler))
        .with_state(ws_hub.clone());

    // Static frontend: serve the built SPAs from STATIC_DIR (default "static").
    // Layout: <STATIC_DIR>/portal/* (game lobby) and <STATIC_DIR>/kobayakawa/*
    // (the game). Each SPA falls back to its own index.html for client-side
    // routing; everything else falls back to the portal.
    let static_dir = std::env::var("STATIC_DIR").unwrap_or_else(|_| "static".to_string());
    let portal_index = format!("{static_dir}/portal/index.html");
    let game_index = format!("{static_dir}/kobayakawa/index.html");
    let static_service = ServeDir::new(&static_dir)
        .fallback(ServeFile::new(portal_index.clone()));

    let app = Router::new()
        // Health checks
        .route("/healthz", get(health::health_check))
        .route("/readyz", get(health::readiness_check))
        .nest("/", room_router)
        .nest("/", game_router)
        .nest("/", ws_router)
        // Kobayakawa SPA: /kobayakawa and /kobayakawa/* -> its index.html.
        .nest_service(
            "/kobayakawa",
            ServeDir::new(format!("{static_dir}/kobayakawa"))
                .fallback(ServeFile::new(game_index)),
        )
        // Portal SPA: /portal and /portal/* -> its index.html.
        .nest_service(
            "/portal",
            ServeDir::new(format!("{static_dir}/portal"))
                .fallback(ServeFile::new(portal_index.clone())),
        )
        // Everything else: static files, defaulting to the portal index.
        .fallback_service(static_service)
        // Add middleware
        .layer(
            ServiceBuilder::new()
                .layer(TraceLayer::new_for_http())
                .layer(CompressionLayer::new())
                .layer(cors)
                .layer(middleware::from_fn(add_request_id))
                .layer(middleware::from_fn(player_id_middleware)),
        );

    // Start server
    let addr = config.server_addr();
    
    if debug_enabled {
        info!("Starting server on {}", addr);
    }

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    if debug_enabled {
        info!("Server stopped");
    }
    Ok(())
}

async fn player_id_middleware(
    mut request: axum::http::Request<axum::body::Body>,
    next: axum::middleware::Next,
) -> axum::response::Response {
    if let Some(value) = request
        .headers()
        .get(axum::http::header::HeaderName::from_static("x-player-id"))
    {
        if let Ok(s) = value.to_str() {
            if let Ok(player_id) = uuid::Uuid::parse_str(s) {
                request.extensions_mut().insert(player_id);
            }
        }
    }
    next.run(request).await
}

async fn add_request_id(
    mut request: axum::http::Request<axum::body::Body>,
    next: axum::middleware::Next,
) -> axum::response::Response {
    let request_id = uuid::Uuid::new_v4().to_string();
    request
        .headers_mut()
        .insert("x-request-id", request_id.parse().unwrap());
    next.run(request).await
}

async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("Failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("Failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {
            info!("Received Ctrl+C, shutting down");
        },
        _ = terminate => {
            info!("Received terminate signal, shutting down");
        },
    }
}

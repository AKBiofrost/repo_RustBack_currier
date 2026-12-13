//! Punto de entrada principal de AMLEX Courier (Florida USA -> LATAM).
//!
//! #PASO-01-ARRANQUE
//! 1. Carga `.env`.
//! 2. Inicializa `tracing` para ver cada paso en la consola.
//! 3. Abre SQLite y ejecuta las migraciones en `./migrations_sqlite`.
//! 4. Configura la autenticación de administrador (`AdminAuthStore`).
//! 5. Arranca el servidor Axum sirviendo la API REST + Vue Router desde `./static`.

use std::{net::SocketAddr, str::FromStr};

use amlex::{
    auth::AdminAuthStore,
    config::Config,
    repository::CourierRepository,
    routes::{AppState, build_router},
};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "amlex=debug,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    tracing::info!("[#PASO-01-ARRANQUE] Iniciando AMLEX Courier (Florida USA -> LATAM)...");

    let config = Config::from_env().unwrap_or_else(|err| {
        tracing::error!("[#PASO-01-ARRANQUE] Error de configuracion: {err}");
        std::process::exit(1);
    });

    // #PASO-02-CONEXION-DB
    tracing::info!(database_url = %config.database_url, "[#PASO-02-CONEXION-DB] Abriendo SQLite...");
    let connect_opts = SqliteConnectOptions::from_str(&config.database_url)
        .unwrap_or_else(|err| {
            tracing::error!("[#PASO-02-CONEXION-DB] DATABASE_URL invalida: {err}");
            std::process::exit(1);
        })
        .create_if_missing(true)
        .foreign_keys(true);

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(connect_opts)
        .await
        .unwrap_or_else(|err| {
            tracing::error!("[#PASO-02-CONEXION-DB] Error abriendo SQLite: {err}");
            std::process::exit(1);
        });

    tracing::info!("[#PASO-02-CONEXION-DB] Ejecutando migraciones SQLite...");
    sqlx::migrate!("./migrations_sqlite")
        .run(&pool)
        .await
        .unwrap_or_else(|err| {
            tracing::error!("[#PASO-02-CONEXION-DB] Error en migraciones SQLite: {err}");
            std::process::exit(1);
        });

    let repo = CourierRepository::new(pool);
    let auth = AdminAuthStore::new(config.admin_user, config.admin_password);
    let app = build_router(AppState { repo, auth });

    let addr: SocketAddr = format!("{}:{}", config.host, config.port)
        .parse()
        .expect("HOST:PORT invalido");

    tracing::info!("[#PASO-02-RUTAS-AXUM] Servidor escuchando en http://{addr}");
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("No se pudo enlazar el puerto");

    axum::serve(listener, app)
        .await
        .expect("Error en servidor HTTP");
}

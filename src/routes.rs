//! Rutas HTTP de Axum para AMLEX Courier (Florida USA -> LATAM).
//!
//! #PASO-02-RUTAS-AXUM
//! #PASO-15-AUTH-ADMIN
//! Separa estrictamente las rutas públicas (consulta de tracking y login)
//! de las rutas administrativas protegidas por el middleware `require_admin`.
//! Además configura el fallback SPA (`ServeFile::new("static/index.html")`) para Vue Router.

use axum::{
    Json, Router,
    extract::{Path, State},
    http::{HeaderValue, StatusCode, header},
    middleware,
    response::IntoResponse,
    routing::{get, post},
};
use serde_json::{Value, json};
use tower_http::{
    cors::CorsLayer,
    services::{ServeDir, ServeFile},
    trace::TraceLayer,
};
use uuid::Uuid;

use crate::{
    auth::{AdminAuthStore, admin_login, admin_logout, admin_me, require_admin},
    error::AppError,
    models::{
        CreateLockerRequest, CreateShipmentRequest, LatamCountry, Locker, QuoteRequest,
        QuoteResponse, ShipmentDetail, TrackingLookupResponse, UpsertTrackingRequest,
        UpsertTrackingResponse,
    },
    pdf::generate_shipment_invoice_pdf,
    repository::CourierRepository,
    tracking_rules::ESTATUS_PERMITIDOS,
};

#[derive(Clone)]
pub struct AppState {
    pub repo: CourierRepository,
    pub auth: AdminAuthStore,
}

pub fn build_router(state: AppState) -> Router {
    // Rutas públicas: cualquiera puede consultar una guía o iniciar sesión admin.
    let public_routes = Router::new()
        .route("/health", get(health))
        .route("/api/tracking/{guia}", get(lookup_tracking))
        .route("/api/admin/login", post(admin_login))
        .route("/api/admin/logout", post(admin_logout));

    // Rutas protegidas: requieren `Authorization: Bearer <token>` de administrador.
    let admin_routes = Router::new()
        .route("/api/admin/me", get(admin_me))
        .route("/api/countries", get(list_countries))
        .route("/api/statuses", get(list_statuses))
        .route("/api/quote", post(quote_shipment))
        .route("/api/lockers", get(list_lockers).post(create_locker))
        .route("/api/shipments", get(list_shipments).post(create_shipment))
        .route("/api/shipments/{id}", get(get_shipment))
        .route(
            "/api/shipments/{id}/invoice/pdf",
            get(download_shipment_invoice_pdf),
        )
        .route("/api/tracking", post(update_tracking))
        .layer(middleware::from_fn_with_state(state.clone(), require_admin));

    let spa_service =
        ServeDir::new("static").fallback(ServeFile::new("static/index.html"));

    Router::new()
        .merge(public_routes)
        .merge(admin_routes)
        .with_state(state)
        .fallback_service(spa_service)
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
}

async fn health() -> Json<Value> {
    Json(json!({ "status": "ok", "service": "amlex-courier" }))
}

async fn list_countries(State(state): State<AppState>) -> Result<Json<Vec<LatamCountry>>, AppError> {
    tracing::debug!("[#PASO-05-COTIZADOR-TARIFAS] Listando paises LATAM permitidos");
    Ok(Json(state.repo.list_latam_countries().await?))
}

async fn list_statuses() -> Json<Vec<&'static str>> {
    Json(ESTATUS_PERMITIDOS.to_vec())
}

async fn quote_shipment(
    State(state): State<AppState>,
    Json(req): Json<QuoteRequest>,
) -> Result<Json<QuoteResponse>, AppError> {
    tracing::info!(country = %req.country_code, tipo = %req.tipo_envio, "[#PASO-05-COTIZADOR-TARIFAS] Cotizando envio");
    Ok(Json(state.repo.quote_shipment(req).await?))
}

async fn list_lockers(State(state): State<AppState>) -> Result<Json<Vec<Locker>>, AppError> {
    Ok(Json(state.repo.list_lockers().await?))
}

async fn create_locker(
    State(state): State<AppState>,
    Json(req): Json<CreateLockerRequest>,
) -> Result<(StatusCode, Json<Locker>), AppError> {
    let locker = state.repo.create_locker(req).await?;
    Ok((StatusCode::CREATED, Json(locker)))
}

async fn list_shipments(
    State(state): State<AppState>,
) -> Result<Json<Vec<ShipmentDetail>>, AppError> {
    Ok(Json(state.repo.list_shipments().await?))
}

async fn create_shipment(
    State(state): State<AppState>,
    Json(req): Json<CreateShipmentRequest>,
) -> Result<(StatusCode, Json<ShipmentDetail>), AppError> {
    tracing::info!(
        cliente = %req.cliente_nombre,
        receptor = %req.receptor_nombre,
        pais = %req.pais_destino_code,
        "[#PASO-08-CREAR-ENVIO-Y-FACTURA] Solicitud de registro de envio"
    );
    let detail = state.repo.create_shipment(req).await?;
    Ok((StatusCode::CREATED, Json(detail)))
}

async fn get_shipment(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ShipmentDetail>, AppError> {
    Ok(Json(state.repo.get_shipment_by_id(id).await?))
}

async fn lookup_tracking(
    State(state): State<AppState>,
    Path(guia): Path<String>,
) -> Result<Json<TrackingLookupResponse>, AppError> {
    tracing::info!(%guia, "[#PASO-06-REGLAS-TRACKING-LATAM] Consulta publica de tracking por guia");
    Ok(Json(state.repo.lookup_tracking(&guia).await?))
}

async fn update_tracking(
    State(state): State<AppState>,
    Json(req): Json<UpsertTrackingRequest>,
) -> Result<Json<UpsertTrackingResponse>, AppError> {
    tracing::info!(guia = %req.guia, estatus = %req.estatus, "[#PASO-06-REGLAS-TRACKING-LATAM] Actualizando estatus de tracking");
    Ok(Json(state.repo.update_tracking(req).await?))
}

async fn download_shipment_invoice_pdf(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<impl IntoResponse, AppError> {
    tracing::info!(%id, "[#PASO-09-FACTURA-PDF] Descargando factura PDF");
    let detail = state.repo.get_shipment_by_id(id).await?;
    let filename = format!("{}-{}.pdf", detail.shipment.invoice_number, detail.shipment.guia);
    let pdf_bytes = generate_shipment_invoice_pdf(&detail)?;

    let content_disposition =
        HeaderValue::from_str(&format!("attachment; filename=\"{filename}\""))
            .map_err(|e| AppError::Internal(format!("Header invalido: {e}")))?;

    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, HeaderValue::from_static("application/pdf")),
            (header::CONTENT_DISPOSITION, content_disposition),
        ],
        pdf_bytes,
    ))
}

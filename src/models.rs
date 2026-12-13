//! Modelos de dominio para AMLEX Courier (Florida USA -> LATAM).
//!
//! #PASO-03-MODELOS-Y-ERRORES
//! Incluye:
//! - `LatamCountry`: países LATAM permitidos y sus tarifas Aérea / Marítima.
//! - `Locker`: casillero en Miami, Florida (con DNI y celular del cliente).
//! - `QuoteRequest` / `QuoteResponse`: cotizador por peso real vs volumétrico.
//! - `Shipment`: envío con datos del cliente (DNI + celular), receptor en destino (DNI + celular)
//!   y las reglas de tracking equivalentes a la hoja `Envíos`.
//! - `TrackingEvent`: historial paso a paso con hora de Miami (`America/New_York`).

use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LatamCountry {
    pub code: String,
    pub name: String,
    pub air_rate_cents_per_lb: i64,
    pub sea_rate_cents_per_cuft: i64,
    pub min_billable_lbs: f64,
    pub customs_fee_cents: i64,
    pub insurance_bps: i32,
    pub estimated_air_days: String,
    pub estimated_sea_days: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Locker {
    pub id: Uuid,
    pub locker_code: String,
    pub full_name: String,
    pub dni: String,
    pub phone: String,
    pub email: String,
    pub destination_country_code: String,
    pub destination_city: String,
    pub created_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateLockerRequest {
    pub full_name: String,
    pub dni: String,
    pub phone: String,
    pub email: String,
    pub destination_country_code: String,
    pub destination_city: String,
}

#[derive(Debug, Deserialize)]
pub struct QuoteRequest {
    pub country_code: String,
    pub tipo_envio: String,
    pub weight_lbs: f64,
    pub length_in: f64,
    pub width_in: f64,
    pub height_in: f64,
    pub declared_value_cents: i64,
    pub include_insurance: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuoteResponse {
    pub country_code: String,
    pub country_name: String,
    pub tipo_envio: String,
    pub weight_lbs: f64,
    pub volumetric_lbs: f64,
    pub cubic_feet: f64,
    pub billable_units: f64,
    pub unit_label: String,
    pub freight_cents: i64,
    pub customs_fee_cents: i64,
    pub insurance_cents: i64,
    pub total_cents: i64,
    pub estimated_days: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Shipment {
    pub id: Uuid,
    pub guia: String,
    pub invoice_number: String,
    pub locker_id: Option<Uuid>,
    pub cliente_nombre: String,
    pub cliente_dni: String,
    pub cliente_celular: String,
    pub receptor_nombre: String,
    pub receptor_dni: String,
    pub receptor_celular: String,
    pub pais_destino_code: String,
    pub pais_destino_nombre: String,
    pub ubicacion_destino: String,
    pub tipo_envio: String,
    pub estatus: String,
    pub ubicacion: String,
    pub fecha_miami: String,
    pub fecha_llegada_aproximada: String,
    pub updated_at: String,
    pub package_description: String,
    pub weight_lbs: f64,
    pub length_in: f64,
    pub width_in: f64,
    pub height_in: f64,
    pub billable_units: f64,
    pub declared_value_cents: i64,
    pub freight_cents: i64,
    pub customs_fee_cents: i64,
    pub insurance_cents: i64,
    pub total_cents: i64,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackingEvent {
    pub id: Uuid,
    pub shipment_id: Uuid,
    pub guia: String,
    pub estatus: String,
    pub ubicacion: String,
    pub nota: String,
    pub fecha_miami: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShipmentDetail {
    pub shipment: Shipment,
    pub events: Vec<TrackingEvent>,
}

/// Respuesta pública compatible con `buscarEnvio(guia)` del sistema de tracking.
/// No expone DNI ni celular para proteger la privacidad en consultas públicas.
#[derive(Debug, Serialize, Deserialize)]
pub struct TrackingLookupResponse {
    pub encontrado: bool,
    pub guia: Option<String>,
    pub cliente: Option<String>,
    pub estatus: Option<String>,
    pub ubicacion: Option<String>,
    pub fecha: Option<String>,
    pub tipo_envio: Option<String>,
    pub pais_destino_nombre: Option<String>,
    pub ubicacion_destino: Option<String>,
    pub fecha_llegada_aproximada: Option<String>,
    pub events: Vec<TrackingEvent>,
}

#[derive(Debug, Deserialize)]
pub struct CreateShipmentRequest {
    pub guia: String,
    pub locker_id: Option<Uuid>,
    pub cliente_nombre: String,
    pub cliente_dni: String,
    pub cliente_celular: String,
    pub receptor_nombre: String,
    pub receptor_dni: String,
    pub receptor_celular: String,
    pub pais_destino_code: String,
    pub ubicacion_destino: String,
    pub tipo_envio: String,
    pub estatus: Option<String>,
    pub ubicacion: Option<String>,
    pub fecha_llegada_aproximada: Option<String>,
    pub package_description: String,
    pub weight_lbs: f64,
    pub length_in: f64,
    pub width_in: f64,
    pub height_in: f64,
    pub declared_value_cents: i64,
    pub include_insurance: bool,
}

/// Payload para guardar o actualizar el tracking por número de guía (`guardarOActualizarEnvio`).
#[derive(Debug, Deserialize)]
pub struct UpsertTrackingRequest {
    pub guia: String,
    pub estatus: String,
    pub ubicacion: Option<String>,
    pub nota: Option<String>,
    pub tipo_envio: Option<String>,
    pub pais_destino_code: Option<String>,
    pub ubicacion_destino: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpsertTrackingResponse {
    pub success: bool,
    pub accion: String,
    pub mensaje: String,
    pub detail: ShipmentDetail,
}

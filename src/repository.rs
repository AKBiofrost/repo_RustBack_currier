//! Repositorio SQLite para AMLEX Courier (Florida USA -> LATAM).
//!
//! #PASO-04-REPOSITORIO-SQLITE
//! #CONCEPTO-TRANSACCION-SQL
//! Todas las operaciones críticas (crear casillero, crear envío con folio secuencial,
//! actualizar tracking con historial) se ejecutan dentro de transacciones ACID de SQLite.

use chrono::{Datelike, Utc};
use sqlx::{FromRow, SqlitePool};
use uuid::Uuid;

use crate::{
    error::AppError,
    models::{
        CreateLockerRequest, CreateShipmentRequest, LatamCountry, Locker, QuoteRequest,
        QuoteResponse, Shipment, ShipmentDetail, TrackingEvent, TrackingLookupResponse,
        UpsertTrackingRequest, UpsertTrackingResponse,
    },
    pricing::calculate_quote,
    tracking_rules::{
        format_miami_now, normalize_tipo_envio, resolver_estatus_y_ubicacion,
    },
};

#[derive(Clone)]
pub struct CourierRepository {
    pool: SqlitePool,
}

impl CourierRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    /// #PASO-05-COTIZADOR-TARIFAS: Lista únicamente los países de LATAM activos.
    pub async fn list_latam_countries(&self) -> Result<Vec<LatamCountry>, AppError> {
        let rows = sqlx::query_as::<_, CountryRow>(
            "SELECT code, name, air_rate_cents_per_lb, sea_rate_cents_per_cuft,
                    min_billable_lbs, customs_fee_cents, insurance_bps,
                    estimated_air_days, estimated_sea_days
             FROM latam_countries
             WHERE active = 1
             ORDER BY name ASC",
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(rows.into_iter().map(LatamCountry::from).collect())
    }

    /// Valida estrictamente que el país destino pertenezca a la tabla LATAM.
    pub async fn get_latam_country(&self, code: &str) -> Result<LatamCountry, AppError> {
        let normalized = code.trim().to_uppercase();
        if normalized.is_empty() {
            return Err(AppError::BadRequest(
                "El pais destino LATAM es obligatorio".to_string(),
            ));
        }

        let row = sqlx::query_as::<_, CountryRow>(
            "SELECT code, name, air_rate_cents_per_lb, sea_rate_cents_per_cuft,
                    min_billable_lbs, customs_fee_cents, insurance_bps,
                    estimated_air_days, estimated_sea_days
             FROM latam_countries
             WHERE code = ?1 AND active = 1",
        )
        .bind(&normalized)
        .fetch_optional(&self.pool)
        .await?
        .ok_or_else(|| {
            AppError::BadRequest(format!(
                "Pais '{normalized}' no permitido: solo se aceptan envios hacia paises de LATAM"
            ))
        })?;

        Ok(LatamCountry::from(row))
    }

    /// #PASO-05-COTIZADOR-TARIFAS: Calcula cotización para un país LATAM.
    pub async fn quote_shipment(&self, req: QuoteRequest) -> Result<QuoteResponse, AppError> {
        let country = self.get_latam_country(&req.country_code).await?;
        calculate_quote(&country, &req)
    }

    /// #PASO-07-CASILLEROS-FLORIDA: Lista los casilleros registrados en Miami.
    pub async fn list_lockers(&self) -> Result<Vec<Locker>, AppError> {
        let rows = sqlx::query_as::<_, LockerRow>(
            "SELECT id, locker_code, full_name, dni, phone, email,
                    destination_country_code, destination_city, created_at
             FROM lockers
             ORDER BY created_at DESC",
        )
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(Locker::try_from).collect()
    }

    /// #PASO-07-CASILLEROS-FLORIDA: Crea un casillero en Florida con DNI, celular y país LATAM.
    pub async fn create_locker(&self, req: CreateLockerRequest) -> Result<Locker, AppError> {
        if req.full_name.trim().is_empty()
            || req.dni.trim().is_empty()
            || req.phone.trim().is_empty()
            || req.email.trim().is_empty()
            || req.destination_city.trim().is_empty()
        {
            return Err(AppError::BadRequest(
                "Nombre, DNI, celular, email y ciudad destino son obligatorios para el casillero"
                    .to_string(),
            ));
        }

        let country = self.get_latam_country(&req.destination_country_code).await?;
        let mut tx = self.pool.begin().await?;

        let seq: i64 = sqlx::query_scalar(
            "UPDATE locker_sequence SET last_val = last_val + 1 WHERE id = 1 RETURNING last_val",
        )
        .fetch_one(&mut *tx)
        .await?;

        let locker_code = format!("AMX-MIA-{seq:04}");
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();

        let row = sqlx::query_as::<_, LockerRow>(
            "INSERT INTO lockers (
                id, locker_code, full_name, dni, phone, email,
                destination_country_code, destination_city, created_at
             )
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
             RETURNING id, locker_code, full_name, dni, phone, email,
                       destination_country_code, destination_city, created_at",
        )
        .bind(&id)
        .bind(&locker_code)
        .bind(req.full_name.trim())
        .bind(req.dni.trim())
        .bind(req.phone.trim())
        .bind(req.email.trim())
        .bind(&country.code)
        .bind(req.destination_city.trim())
        .bind(&now)
        .fetch_one(&mut *tx)
        .await?;

        tx.commit().await?;
        tracing::info!(%locker_code, country = %country.code, "[#PASO-07-CASILLEROS-FLORIDA] Casillero creado en Miami");
        Locker::try_from(row)
    }

    /// #PASO-08-CREAR-ENVIO-Y-FACTURA:
    /// Registra un envío hacia LATAM validando:
    /// - DNI y celular del cliente remitente.
    /// - DNI y celular de quien retira/recibe en el país destino.
    /// - País destino estrictamente perteneciente a LATAM.
    /// - Estatus permitido y ubicación resuelta por reglas de Miami (`America/New_York`).
    pub async fn create_shipment(&self, req: CreateShipmentRequest) -> Result<ShipmentDetail, AppError> {
        let guia = req.guia.trim().to_uppercase();
        if guia.is_empty() {
            return Err(AppError::BadRequest(
                "El numero de guia es obligatorio en el registro.".to_string(),
            ));
        }

        if req.cliente_nombre.trim().is_empty()
            || req.cliente_dni.trim().is_empty()
            || req.cliente_celular.trim().is_empty()
        {
            return Err(AppError::BadRequest(
                "Nombre, DNI y celular del cliente son obligatorios".to_string(),
            ));
        }

        if req.receptor_nombre.trim().is_empty()
            || req.receptor_dni.trim().is_empty()
            || req.receptor_celular.trim().is_empty()
        {
            return Err(AppError::BadRequest(
                "Nombre, DNI y celular de quien retira/recibe en destino son obligatorios"
                    .to_string(),
            ));
        }

        if req.ubicacion_destino.trim().is_empty() || req.package_description.trim().is_empty() {
            return Err(AppError::BadRequest(
                "Ubicacion destino y descripcion del paquete son obligatorios".to_string(),
            ));
        }

        let country = self.get_latam_country(&req.pais_destino_code).await?;
        let quote = calculate_quote(
            &country,
            &QuoteRequest {
                country_code: country.code.clone(),
                tipo_envio: req.tipo_envio.clone(),
                weight_lbs: req.weight_lbs,
                length_in: req.length_in,
                width_in: req.width_in,
                height_in: req.height_in,
                declared_value_cents: req.declared_value_cents,
                include_insurance: req.include_insurance,
            },
        )?;

        let tipo_envio = normalize_tipo_envio(&req.tipo_envio)?;
        let estatus_inicial = req.estatus.as_deref().unwrap_or("En almacén");
        let (estatus_final, ubicacion_final) = resolver_estatus_y_ubicacion(
            estatus_inicial,
            &tipo_envio,
            &req.ubicacion_destino,
            req.ubicacion.as_deref(),
            None,
        )?;

        let mut tx = self.pool.begin().await?;
        let seq: i64 = sqlx::query_scalar(
            "UPDATE shipment_sequence SET last_val = last_val + 1 WHERE id = 1 RETURNING last_val",
        )
        .fetch_one(&mut *tx)
        .await?;

        let year = Utc::now().year();
        let invoice_number = format!("FAC-AMX-{year}-{seq:06}");
        let shipment_id = Uuid::new_v4();
        let shipment_id_str = shipment_id.to_string();
        let locker_id_str = req.locker_id.map(|u| u.to_string());
        let fecha_miami = format_miami_now();
        let fecha_llegada_aproximada = req
            .fecha_llegada_aproximada
            .as_deref()
            .map(str::trim)
            .unwrap_or("")
            .to_string();
        let now_iso = Utc::now().to_rfc3339();

        let row = sqlx::query_as::<_, ShipmentRow>(
            "INSERT INTO shipments (
                id, guia, invoice_number, locker_id,
                cliente_nombre, cliente_dni, cliente_celular,
                receptor_nombre, receptor_dni, receptor_celular,
                pais_destino_code, pais_destino_nombre, ubicacion_destino,
                tipo_envio, estatus, ubicacion, fecha_miami, fecha_llegada_aproximada, updated_at,
                package_description, weight_lbs, length_in, width_in, height_in,
                billable_units, declared_value_cents, freight_cents,
                customs_fee_cents, insurance_cents, total_cents, created_at
             )
             VALUES (
                ?1, ?2, ?3, ?4,
                ?5, ?6, ?7,
                ?8, ?9, ?10,
                ?11, ?12, ?13,
                ?14, ?15, ?16, ?17, ?18, ?19,
                ?20, ?21, ?22, ?23, ?24,
                ?25, ?26, ?27,
                ?28, ?29, ?30, ?19
             )
             RETURNING id, guia, invoice_number, locker_id,
                       cliente_nombre, cliente_dni, cliente_celular,
                       receptor_nombre, receptor_dni, receptor_celular,
                       pais_destino_code, pais_destino_nombre, ubicacion_destino,
                       tipo_envio, estatus, ubicacion, fecha_miami, fecha_llegada_aproximada, updated_at,
                       package_description, weight_lbs, length_in, width_in, height_in,
                       billable_units, declared_value_cents, freight_cents,
                       customs_fee_cents, insurance_cents, total_cents, created_at",
        )
        .bind(&shipment_id_str)
        .bind(&guia)
        .bind(&invoice_number)
        .bind(&locker_id_str)
        .bind(req.cliente_nombre.trim())
        .bind(req.cliente_dni.trim())
        .bind(req.cliente_celular.trim())
        .bind(req.receptor_nombre.trim())
        .bind(req.receptor_dni.trim())
        .bind(req.receptor_celular.trim())
        .bind(&country.code)
        .bind(&country.name)
        .bind(req.ubicacion_destino.trim().to_uppercase())
        .bind(&tipo_envio)
        .bind(estatus_final)
        .bind(&ubicacion_final)
        .bind(&fecha_miami)
        .bind(&fecha_llegada_aproximada)
        .bind(&now_iso)
        .bind(req.package_description.trim())
        .bind(req.weight_lbs)
        .bind(req.length_in)
        .bind(req.width_in)
        .bind(req.height_in)
        .bind(quote.billable_units)
        .bind(req.declared_value_cents)
        .bind(quote.freight_cents)
        .bind(quote.customs_fee_cents)
        .bind(quote.insurance_cents)
        .bind(quote.total_cents)
        .fetch_one(&mut *tx)
        .await
        .map_err(map_unique_guia)?;

        let event_id = Uuid::new_v4().to_string();
        let event_row = sqlx::query_as::<_, TrackingEventRow>(
            "INSERT INTO tracking_events (id, shipment_id, guia, estatus, ubicacion, nota, fecha_miami, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             RETURNING id, shipment_id, guia, estatus, ubicacion, nota, fecha_miami, created_at",
        )
        .bind(&event_id)
        .bind(&shipment_id_str)
        .bind(&guia)
        .bind(estatus_final)
        .bind(&ubicacion_final)
        .bind("Envio registrado en sistema AMLEX (Florida, USA)")
        .bind(&fecha_miami)
        .bind(&now_iso)
        .fetch_one(&mut *tx)
        .await?;

        tx.commit().await?;

        tracing::info!(
            %guia,
            %invoice_number,
            pais = %country.code,
            estatus = estatus_final,
            ubicacion = %ubicacion_final,
            "[#PASO-08-CREAR-ENVIO-Y-FACTURA] Envio y factura registrados en SQLite"
        );

        Ok(ShipmentDetail {
            shipment: Shipment::try_from(row)?,
            events: vec![TrackingEvent::try_from(event_row)?],
        })
    }

    /// Lista todos los envíos ordenados por última actualización (`obtenerTodosLosEnvios`).
    pub async fn list_shipments(&self) -> Result<Vec<ShipmentDetail>, AppError> {
        let rows = sqlx::query_as::<_, ShipmentRow>(
            "SELECT id, guia, invoice_number, locker_id,
                    cliente_nombre, cliente_dni, cliente_celular,
                    receptor_nombre, receptor_dni, receptor_celular,
                    pais_destino_code, pais_destino_nombre, ubicacion_destino,
                    tipo_envio, estatus, ubicacion, fecha_miami, fecha_llegada_aproximada, updated_at,
                    package_description, weight_lbs, length_in, width_in, height_in,
                    billable_units, declared_value_cents, freight_cents,
                    customs_fee_cents, insurance_cents, total_cents, created_at
             FROM shipments
             ORDER BY updated_at DESC",
        )
        .fetch_all(&self.pool)
        .await?;

        let mut details = Vec::with_capacity(rows.len());
        for row in rows {
            let shipment = Shipment::try_from(row)?;
            let events = self.load_events(shipment.id).await?;
            details.push(ShipmentDetail { shipment, events });
        }
        Ok(details)
    }

    pub async fn get_shipment_by_id(&self, shipment_id: Uuid) -> Result<ShipmentDetail, AppError> {
        let row = sqlx::query_as::<_, ShipmentRow>(
            "SELECT id, guia, invoice_number, locker_id,
                    cliente_nombre, cliente_dni, cliente_celular,
                    receptor_nombre, receptor_dni, receptor_celular,
                    pais_destino_code, pais_destino_nombre, ubicacion_destino,
                    tipo_envio, estatus, ubicacion, fecha_miami, fecha_llegada_aproximada, updated_at,
                    package_description, weight_lbs, length_in, width_in, height_in,
                    billable_units, declared_value_cents, freight_cents,
                    customs_fee_cents, insurance_cents, total_cents, created_at
             FROM shipments
             WHERE id = ?1",
        )
        .bind(shipment_id.to_string())
        .fetch_optional(&self.pool)
        .await?
        .ok_or_else(|| AppError::NotFound(format!("Envio {shipment_id} no encontrado")))?;

        let shipment = Shipment::try_from(row)?;
        let events = self.load_events(shipment.id).await?;
        Ok(ShipmentDetail { shipment, events })
    }

    /// #PASO-06-REGLAS-TRACKING-LATAM:
    /// Busca un envío por número de guía (`buscarEnvio(guia)`).
    pub async fn lookup_tracking(&self, guia: &str) -> Result<TrackingLookupResponse, AppError> {
        let guia_norm = guia.trim().to_uppercase();
        if guia_norm.is_empty() {
            return Ok(TrackingLookupResponse {
                encontrado: false,
                guia: None,
                cliente: None,
                estatus: None,
                ubicacion: None,
                fecha: None,
                tipo_envio: None,
                pais_destino_nombre: None,
                ubicacion_destino: None,
                fecha_llegada_aproximada: None,
                events: vec![],
            });
        }

        let row = sqlx::query_as::<_, ShipmentRow>(
            "SELECT id, guia, invoice_number, locker_id,
                    cliente_nombre, cliente_dni, cliente_celular,
                    receptor_nombre, receptor_dni, receptor_celular,
                    pais_destino_code, pais_destino_nombre, ubicacion_destino,
                    tipo_envio, estatus, ubicacion, fecha_miami, fecha_llegada_aproximada, updated_at,
                    package_description, weight_lbs, length_in, width_in, height_in,
                    billable_units, declared_value_cents, freight_cents,
                    customs_fee_cents, insurance_cents, total_cents, created_at
             FROM shipments
             WHERE guia = ?1",
        )
        .bind(&guia_norm)
        .fetch_optional(&self.pool)
        .await?;

        let Some(row) = row else {
            return Ok(TrackingLookupResponse {
                encontrado: false,
                guia: None,
                cliente: None,
                estatus: None,
                ubicacion: None,
                fecha: None,
                tipo_envio: None,
                pais_destino_nombre: None,
                ubicacion_destino: None,
                fecha_llegada_aproximada: None,
                events: vec![],
            });
        };

        let shipment = Shipment::try_from(row)?;
        let events = self.load_events(shipment.id).await?;
        let fecha_llegada_opt = if shipment.fecha_llegada_aproximada.trim().is_empty() {
            None
        } else {
            Some(shipment.fecha_llegada_aproximada.clone())
        };

        Ok(TrackingLookupResponse {
            encontrado: true,
            guia: Some(shipment.guia.clone()),
            cliente: Some(shipment.cliente_nombre.clone()),
            estatus: Some(shipment.estatus.clone()),
            ubicacion: Some(shipment.ubicacion.clone()),
            fecha: Some(shipment.fecha_miami.clone()),
            tipo_envio: Some(shipment.tipo_envio.clone()),
            pais_destino_nombre: Some(shipment.pais_destino_nombre.clone()),
            ubicacion_destino: Some(shipment.ubicacion_destino.clone()),
            fecha_llegada_aproximada: fecha_llegada_opt,
            events,
        })
    }

    /// #PASO-06-REGLAS-TRACKING-LATAM:
    /// Actualiza el estatus y ubicación de una guía existente siguiendo las reglas de `guardarOActualizarEnvio`.
    /// Si se proporciona `pais_destino_code`, valida que siga siendo un país LATAM permitido.
    pub async fn update_tracking(
        &self,
        req: UpsertTrackingRequest,
    ) -> Result<UpsertTrackingResponse, AppError> {
        let guia_norm = req.guia.trim().to_uppercase();
        if guia_norm.is_empty() {
            return Err(AppError::BadRequest(
                "El numero de guia es obligatorio.".to_string(),
            ));
        }
        if req.estatus.trim().is_empty() {
            return Err(AppError::BadRequest(
                "El estatus es obligatorio.".to_string(),
            ));
        }

        let mut tx = self.pool.begin().await?;
        let existing_row = sqlx::query_as::<_, ShipmentRow>(
            "SELECT id, guia, invoice_number, locker_id,
                    cliente_nombre, cliente_dni, cliente_celular,
                    receptor_nombre, receptor_dni, receptor_celular,
                    pais_destino_code, pais_destino_nombre, ubicacion_destino,
                    tipo_envio, estatus, ubicacion, fecha_miami, fecha_llegada_aproximada, updated_at,
                    package_description, weight_lbs, length_in, width_in, height_in,
                    billable_units, declared_value_cents, freight_cents,
                    customs_fee_cents, insurance_cents, total_cents, created_at
             FROM shipments
             WHERE guia = ?1",
        )
        .bind(&guia_norm)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or_else(|| {
            AppError::NotFound(format!(
                "Guia '{guia_norm}' no encontrada. Registra primero el envio con datos de cliente y receptor."
            ))
        })?;

        let existing = Shipment::try_from(existing_row)?;

        // Validar país LATAM si enviaron un cambio de país
        let (pais_code, pais_nombre) = match req
            .pais_destino_code
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            Some(code) => {
                let c = self.get_latam_country(code).await?;
                (c.code, c.name)
            }
            None => (
                existing.pais_destino_code.clone(),
                existing.pais_destino_nombre.clone(),
            ),
        };

        let tipo_envio = match req
            .tipo_envio
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            Some(t) => normalize_tipo_envio(t)?,
            None => existing.tipo_envio.clone(),
        };

        let ubicacion_destino = req
            .ubicacion_destino
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_uppercase)
            .unwrap_or_else(|| existing.ubicacion_destino.clone());

        let was_delivered = existing.estatus.eq_ignore_ascii_case("entregado");
        let (estatus_final, ubicacion_final) = resolver_estatus_y_ubicacion(
            &req.estatus,
            &tipo_envio,
            &ubicacion_destino,
            req.ubicacion.as_deref(),
            Some((&existing.estatus, &existing.ubicacion)),
        )?;

        if was_delivered {
            tx.commit().await?;
            let events = self.load_events(existing.id).await?;
            return Ok(UpsertTrackingResponse {
                success: true,
                accion: "bloqueado_entregado".to_string(),
                mensaje: "La guia ya estaba Entregada; por regla de negocio no se modifica estatus ni ubicacion."
                    .to_string(),
                detail: ShipmentDetail {
                    shipment: existing,
                    events,
                },
            });
        }

        let fecha_miami = format_miami_now();
        let now_iso = Utc::now().to_rfc3339();
        let shipment_id_str = existing.id.to_string();

        let updated_row = sqlx::query_as::<_, ShipmentRow>(
            "UPDATE shipments
             SET pais_destino_code = ?1,
                 pais_destino_nombre = ?2,
                 ubicacion_destino = ?3,
                 tipo_envio = ?4,
                 estatus = ?5,
                 ubicacion = ?6,
                 fecha_miami = ?7,
                 updated_at = ?8
             WHERE id = ?9
             RETURNING id, guia, invoice_number, locker_id,
                       cliente_nombre, cliente_dni, cliente_celular,
                       receptor_nombre, receptor_dni, receptor_celular,
                       pais_destino_code, pais_destino_nombre, ubicacion_destino,
                       tipo_envio, estatus, ubicacion, fecha_miami, fecha_llegada_aproximada, updated_at,
                       package_description, weight_lbs, length_in, width_in, height_in,
                       billable_units, declared_value_cents, freight_cents,
                       customs_fee_cents, insurance_cents, total_cents, created_at",
        )
        .bind(&pais_code)
        .bind(&pais_nombre)
        .bind(&ubicacion_destino)
        .bind(&tipo_envio)
        .bind(estatus_final)
        .bind(&ubicacion_final)
        .bind(&fecha_miami)
        .bind(&now_iso)
        .bind(&shipment_id_str)
        .fetch_one(&mut *tx)
        .await?;

        let nota = req
            .nota
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("Actualizacion de estatus de tracking")
            .to_string();

        sqlx::query(
            "INSERT INTO tracking_events (id, shipment_id, guia, estatus, ubicacion, nota, fecha_miami, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(&shipment_id_str)
        .bind(&guia_norm)
        .bind(estatus_final)
        .bind(&ubicacion_final)
        .bind(&nota)
        .bind(&fecha_miami)
        .bind(&now_iso)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;

        tracing::info!(
            guia = %guia_norm,
            estatus = estatus_final,
            ubicacion = %ubicacion_final,
            %fecha_miami,
            "[#PASO-06-REGLAS-TRACKING-LATAM] Tracking actualizado"
        );

        let shipment = Shipment::try_from(updated_row)?;
        let events = self.load_events(shipment.id).await?;
        Ok(UpsertTrackingResponse {
            success: true,
            accion: "actualizado".to_string(),
            mensaje: "¡Estatus de guia actualizado correctamente!".to_string(),
            detail: ShipmentDetail { shipment, events },
        })
    }

    async fn load_events(&self, shipment_id: Uuid) -> Result<Vec<TrackingEvent>, AppError> {
        let rows = sqlx::query_as::<_, TrackingEventRow>(
            "SELECT id, shipment_id, guia, estatus, ubicacion, nota, fecha_miami, created_at
             FROM tracking_events
             WHERE shipment_id = ?1
             ORDER BY created_at ASC",
        )
        .bind(shipment_id.to_string())
        .fetch_all(&self.pool)
        .await?;

        rows.into_iter().map(TrackingEvent::try_from).collect()
    }
}

// ============================================================================
// Row structs + conversions
// ============================================================================

#[derive(FromRow)]
struct CountryRow {
    code: String,
    name: String,
    air_rate_cents_per_lb: i64,
    sea_rate_cents_per_cuft: i64,
    min_billable_lbs: f64,
    customs_fee_cents: i64,
    insurance_bps: i32,
    estimated_air_days: String,
    estimated_sea_days: String,
}

impl From<CountryRow> for LatamCountry {
    fn from(r: CountryRow) -> Self {
        Self {
            code: r.code,
            name: r.name,
            air_rate_cents_per_lb: r.air_rate_cents_per_lb,
            sea_rate_cents_per_cuft: r.sea_rate_cents_per_cuft,
            min_billable_lbs: r.min_billable_lbs,
            customs_fee_cents: r.customs_fee_cents,
            insurance_bps: r.insurance_bps,
            estimated_air_days: r.estimated_air_days,
            estimated_sea_days: r.estimated_sea_days,
        }
    }
}

#[derive(FromRow)]
struct LockerRow {
    id: String,
    locker_code: String,
    full_name: String,
    dni: String,
    phone: String,
    email: String,
    destination_country_code: String,
    destination_city: String,
    created_at: String,
}

impl TryFrom<LockerRow> for Locker {
    type Error = AppError;
    fn try_from(r: LockerRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: parse_uuid(&r.id)?,
            locker_code: r.locker_code,
            full_name: r.full_name,
            dni: r.dni,
            phone: r.phone,
            email: r.email,
            destination_country_code: r.destination_country_code,
            destination_city: r.destination_city,
            created_at: r.created_at,
        })
    }
}

#[derive(FromRow)]
struct ShipmentRow {
    id: String,
    guia: String,
    invoice_number: String,
    locker_id: Option<String>,
    cliente_nombre: String,
    cliente_dni: String,
    cliente_celular: String,
    receptor_nombre: String,
    receptor_dni: String,
    receptor_celular: String,
    pais_destino_code: String,
    pais_destino_nombre: String,
    ubicacion_destino: String,
    tipo_envio: String,
    estatus: String,
    ubicacion: String,
    fecha_miami: String,
    fecha_llegada_aproximada: String,
    updated_at: String,
    package_description: String,
    weight_lbs: f64,
    length_in: f64,
    width_in: f64,
    height_in: f64,
    billable_units: f64,
    declared_value_cents: i64,
    freight_cents: i64,
    customs_fee_cents: i64,
    insurance_cents: i64,
    total_cents: i64,
    created_at: String,
}

impl TryFrom<ShipmentRow> for Shipment {
    type Error = AppError;
    fn try_from(r: ShipmentRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: parse_uuid(&r.id)?,
            guia: r.guia,
            invoice_number: r.invoice_number,
            locker_id: r.locker_id.as_deref().map(parse_uuid).transpose()?,
            cliente_nombre: r.cliente_nombre,
            cliente_dni: r.cliente_dni,
            cliente_celular: r.cliente_celular,
            receptor_nombre: r.receptor_nombre,
            receptor_dni: r.receptor_dni,
            receptor_celular: r.receptor_celular,
            pais_destino_code: r.pais_destino_code,
            pais_destino_nombre: r.pais_destino_nombre,
            ubicacion_destino: r.ubicacion_destino,
            tipo_envio: r.tipo_envio,
            estatus: r.estatus,
            ubicacion: r.ubicacion,
            fecha_miami: r.fecha_miami,
            fecha_llegada_aproximada: r.fecha_llegada_aproximada,
            updated_at: r.updated_at,
            package_description: r.package_description,
            weight_lbs: r.weight_lbs,
            length_in: r.length_in,
            width_in: r.width_in,
            height_in: r.height_in,
            billable_units: r.billable_units,
            declared_value_cents: r.declared_value_cents,
            freight_cents: r.freight_cents,
            customs_fee_cents: r.customs_fee_cents,
            insurance_cents: r.insurance_cents,
            total_cents: r.total_cents,
            created_at: r.created_at,
        })
    }
}

#[derive(FromRow)]
struct TrackingEventRow {
    id: String,
    shipment_id: String,
    guia: String,
    estatus: String,
    ubicacion: String,
    nota: String,
    fecha_miami: String,
    created_at: String,
}

impl TryFrom<TrackingEventRow> for TrackingEvent {
    type Error = AppError;
    fn try_from(r: TrackingEventRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: parse_uuid(&r.id)?,
            shipment_id: parse_uuid(&r.shipment_id)?,
            guia: r.guia,
            estatus: r.estatus,
            ubicacion: r.ubicacion,
            nota: r.nota,
            fecha_miami: r.fecha_miami,
            created_at: r.created_at,
        })
    }
}

fn parse_uuid(s: &str) -> Result<Uuid, AppError> {
    Uuid::parse_str(s).map_err(|e| AppError::Internal(format!("UUID invalido: {e}")))
}

fn map_unique_guia(err: sqlx::Error) -> AppError {
    if let sqlx::Error::Database(db_err) = &err
        && matches!(db_err.code().as_deref(), Some("2067") | Some("1555"))
    {
        return AppError::Conflict("Ya existe un envio con ese numero de guia".to_string());
    }
    AppError::Database(err)
}

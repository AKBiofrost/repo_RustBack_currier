use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use std::str::FromStr;
use tower::ServiceExt;

use amlex::{
    auth::{AdminAuthStore, LoginResponse},
    models::{Locker, ShipmentDetail, TrackingLookupResponse, UpsertTrackingResponse},
    repository::CourierRepository,
    routes::{AppState, build_router},
};

async fn test_app() -> axum::Router {
    let opts = SqliteConnectOptions::from_str("sqlite::memory:")
        .unwrap()
        .foreign_keys(true);
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(opts)
        .await
        .unwrap();

    sqlx::migrate!("./migrations_sqlite")
        .run(&pool)
        .await
        .unwrap();

    let repo = CourierRepository::new(pool);
    let auth = AdminAuthStore::new("admin".to_string(), "amlex2026".to_string());
    build_router(AppState { repo, auth })
}

#[tokio::test]
async fn full_florida_to_latam_courier_tracking_and_pdf_flow() {
    let app = test_app().await;

    // 0. Protected admin endpoints reject unauthenticated callers
    let res = app
        .clone()
        .oneshot(Request::get("/api/shipments").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

    // Reject wrong admin password
    let bad_login = json!({ "username": "admin", "password": "wrong" });
    let res = app
        .clone()
        .oneshot(
            Request::post("/api/admin/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(bad_login.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

    // Valid admin login
    let good_login = json!({ "username": "admin", "password": "amlex2026" });
    let res = app
        .clone()
        .oneshot(
            Request::post("/api/admin/login")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(good_login.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let login_res: LoginResponse =
        serde_json::from_slice(&res.into_body().collect().await.unwrap().to_bytes()).unwrap();
    let bearer = format!("Bearer {}", login_res.token);

    // 1. Reject missing/empty guia
    let missing_guia_shipment = json!({
        "guia": "   ",
        "cliente_nombre": "Pedro Perez",
        "cliente_dni": "123456",
        "cliente_celular": "+1 305 111 2222",
        "receptor_nombre": "Maria Diaz",
        "receptor_dni": "999888",
        "receptor_celular": "+58 412 111 2222",
        "pais_destino_code": "VE",
        "ubicacion_destino": "CARACAS, VENEZUELA",
        "tipo_envio": "Aereo",
        "package_description": "Ropa",
        "weight_lbs": 3.0,
        "length_in": 10.0,
        "width_in": 10.0,
        "height_in": 10.0,
        "declared_value_cents": 10000,
        "include_insurance": true
    });
    let res = app
        .clone()
        .oneshot(
            Request::post("/api/shipments")
                .header(header::CONTENT_TYPE, "application/json")
                .header(header::AUTHORIZATION, &bearer)
                .body(Body::from(missing_guia_shipment.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);

    // 2. Reject non-LATAM country (e.g. ES / US)
    let bad_shipment = json!({
        "guia": "AMX-BAD-001",
        "cliente_nombre": "Pedro Perez",
        "cliente_dni": "123456",
        "cliente_celular": "+1 305 111 2222",
        "receptor_nombre": "Maria Diaz",
        "receptor_dni": "999888",
        "receptor_celular": "+34 600 111 222",
        "pais_destino_code": "ES",
        "ubicacion_destino": "MADRID, ESPANA",
        "tipo_envio": "Aereo",
        "package_description": "Ropa",
        "weight_lbs": 3.0,
        "length_in": 10.0,
        "width_in": 10.0,
        "height_in": 10.0,
        "declared_value_cents": 10000,
        "include_insurance": true
    });
    let res = app
        .clone()
        .oneshot(
            Request::post("/api/shipments")
                .header(header::CONTENT_TYPE, "application/json")
                .header(header::AUTHORIZATION, &bearer)
                .body(Body::from(bad_shipment.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);

    // 3. Create Miami Locker for LATAM client (admin)
    let locker_req = json!({
        "full_name": "Carlos Mendoza",
        "dni": "V-18123456",
        "phone": "+1 305 555 0101",
        "email": "carlos@ejemplo.com",
        "destination_country_code": "VE",
        "destination_city": "Caracas"
    });
    let res = app
        .clone()
        .oneshot(
            Request::post("/api/lockers")
                .header(header::CONTENT_TYPE, "application/json")
                .header(header::AUTHORIZATION, &bearer)
                .body(Body::from(locker_req.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::CREATED);
    let locker: Locker =
        serde_json::from_slice(&res.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(locker.locker_code, "AMX-MIA-0001");

    // 4. Create Shipment (Aereo -> Venezuela)
    let shipment_req = json!({
        "guia": "amx-ve-1001",
        "locker_id": locker.id,
        "cliente_nombre": "Carlos Mendoza",
        "cliente_dni": "V-18123456",
        "cliente_celular": "+1 305 555 0101",
        "receptor_nombre": "Laura Mendoza",
        "receptor_dni": "V-20999888",
        "receptor_celular": "+58 412 555 9090",
        "pais_destino_code": "VE",
        "ubicacion_destino": "Caracas, Venezuela",
        "tipo_envio": "Aéreo",
        "fecha_llegada_aproximada": "2026-12-20",
        "package_description": "Laptop y accesorios",
        "weight_lbs": 6.0,
        "length_in": 12.0,
        "width_in": 10.0,
        "height_in": 6.0,
        "declared_value_cents": 40000,
        "include_insurance": true
    });
    let res = app
        .clone()
        .oneshot(
            Request::post("/api/shipments")
                .header(header::CONTENT_TYPE, "application/json")
                .header(header::AUTHORIZATION, &bearer)
                .body(Body::from(shipment_req.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::CREATED);
    let created: ShipmentDetail =
        serde_json::from_slice(&res.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(created.shipment.guia, "AMX-VE-1001");
    assert_eq!(created.shipment.estatus, "En almacén");
    assert_eq!(created.shipment.ubicacion, "ALMACEN EN FLORIDA");
    assert_eq!(created.shipment.cliente_dni, "V-18123456");
    assert_eq!(created.shipment.receptor_dni, "V-20999888");
    assert_eq!(created.shipment.fecha_llegada_aproximada, "2026-12-20");

    // 5. Update tracking -> "En tránsito" (Aereo) must become "EN EL AVION"
    let transit_req = json!({
        "guia": "amx-ve-1001",
        "estatus": "En tránsito",
        "ubicacion": "CUALQUIER TEXTO",
        "nota": "Despachado en vuelo MIA-CCS"
    });
    let res = app
        .clone()
        .oneshot(
            Request::post("/api/tracking")
                .header(header::CONTENT_TYPE, "application/json")
                .header(header::AUTHORIZATION, &bearer)
                .body(Body::from(transit_req.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let transit_res: UpsertTrackingResponse =
        serde_json::from_slice(&res.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(transit_res.detail.shipment.ubicacion, "EN EL AVION");

    // 6. Update tracking -> "Entregado"
    let delivered_req = json!({
        "guia": "AMX-VE-1001",
        "estatus": "Entregado",
        "nota": "Retirado por Laura Mendoza con DNI V-20999888"
    });
    let res = app
        .clone()
        .oneshot(
            Request::post("/api/tracking")
                .header(header::CONTENT_TYPE, "application/json")
                .header(header::AUTHORIZATION, &bearer)
                .body(Body::from(delivered_req.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let delivered_res: UpsertTrackingResponse =
        serde_json::from_slice(&res.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(
        delivered_res.detail.shipment.ubicacion,
        "ENTREGADO EN CARACAS, VENEZUELA"
    );

    // 7. Attempt to change after "Entregado" -> must remain locked
    let post_delivered_req = json!({
        "guia": "AMX-VE-1001",
        "estatus": "En almacén",
        "ubicacion": "MIAMI"
    });
    let res = app
        .clone()
        .oneshot(
            Request::post("/api/tracking")
                .header(header::CONTENT_TYPE, "application/json")
                .header(header::AUTHORIZATION, &bearer)
                .body(Body::from(post_delivered_req.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let locked_res: UpsertTrackingResponse =
        serde_json::from_slice(&res.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(locked_res.accion, "bloqueado_entregado");
    assert_eq!(locked_res.detail.shipment.estatus, "Entregado");

    // 8. Public lookup tracking by guia (NO Authorization header needed!)
    let res = app
        .clone()
        .oneshot(
            Request::get("/api/tracking/amx-ve-1001")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let lookup: TrackingLookupResponse =
        serde_json::from_slice(&res.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert!(lookup.encontrado);
    assert_eq!(lookup.events.len(), 3);
    assert_eq!(lookup.pais_destino_nombre.as_deref(), Some("Venezuela"));
    assert_eq!(lookup.fecha_llegada_aproximada.as_deref(), Some("2026-12-20"));

    // 9. PDF Invoice requires auth, and works with admin Bearer token
    let unauth_pdf = app
        .clone()
        .oneshot(
            Request::get(format!(
                "/api/shipments/{}/invoice/pdf",
                created.shipment.id
            ))
            .body(Body::empty())
            .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(unauth_pdf.status(), StatusCode::UNAUTHORIZED);

    let res = app
        .clone()
        .oneshot(
            Request::get(format!(
                "/api/shipments/{}/invoice/pdf",
                created.shipment.id
            ))
            .header(header::AUTHORIZATION, &bearer)
            .body(Body::empty())
            .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(
        res.headers().get(header::CONTENT_TYPE).unwrap(),
        "application/pdf"
    );
    let pdf_bytes = res.into_body().collect().await.unwrap().to_bytes();
    assert!(pdf_bytes.starts_with(b"%PDF-"));

    // 10. Verify countries list returns only LATAM countries (with admin auth)
    let res = app
        .oneshot(
            Request::get("/api/countries")
                .header(header::AUTHORIZATION, &bearer)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let countries: Vec<Value> =
        serde_json::from_slice(&res.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(countries.len(), 17);
}

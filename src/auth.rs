//! Autenticación de usuario Administrador y middleware Axum.
//!
//! #PASO-15-AUTH-ADMIN
//! Gestiona sesiones de administrador con tokens Bearer aleatorios en memoria
//! (expiración de 12 horas) y protege todas las rutas administrativas de la API.

use std::{collections::HashMap, sync::Arc};

use axum::{
    Json,
    body::Body,
    extract::State,
    http::{Request, header},
    middleware::Next,
    response::Response,
};
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::{error::AppError, routes::AppState};

#[derive(Clone, Debug)]
pub struct AdminSession {
    pub username: String,
    pub expires_at: DateTime<Utc>,
}

#[derive(Clone)]
pub struct AdminAuthStore {
    admin_user: String,
    admin_password: String,
    sessions: Arc<RwLock<HashMap<String, AdminSession>>>,
}

impl AdminAuthStore {
    pub fn new(admin_user: String, admin_password: String) -> Self {
        Self {
            admin_user,
            admin_password,
            sessions: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn login(&self, username: &str, password: &str) -> Result<LoginResponse, AppError> {
        if username.trim() != self.admin_user || password != self.admin_password {
            tracing::warn!(
                username = %username.trim(),
                "[#PASO-15-AUTH-ADMIN] Intento de inicio de sesion fallido"
            );
            return Err(AppError::Unauthorized(
                "Usuario o contraseña de administrador incorrectos".to_string(),
            ));
        }

        let token = format!("amx_adm_{}", Uuid::new_v4().simple());
        let expires_at = Utc::now() + Duration::hours(12);
        let session = AdminSession {
            username: self.admin_user.clone(),
            expires_at,
        };

        self.sessions.write().await.insert(token.clone(), session);
        tracing::info!(
            username = %self.admin_user,
            "[#PASO-15-AUTH-ADMIN] Sesion de administrador iniciada"
        );

        Ok(LoginResponse {
            token,
            username: self.admin_user.clone(),
            expires_at: expires_at.to_rfc3339(),
        })
    }

    pub async fn validate_token(&self, token: &str) -> Option<AdminSession> {
        let mut sessions = self.sessions.write().await;
        let session = sessions.get(token)?.clone();
        if session.expires_at < Utc::now() {
            sessions.remove(token);
            return None;
        }
        Some(session)
    }

    pub async fn logout(&self, token: &str) {
        self.sessions.write().await.remove(token);
    }
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct LoginResponse {
    pub token: String,
    pub username: String,
    pub expires_at: String,
}

/// Middleware de Axum que exige `Authorization: Bearer <token>` válido para rutas admin.
pub async fn require_admin(
    State(state): State<AppState>,
    mut req: Request<Body>,
    next: Next,
) -> Result<Response, AppError> {
    let auth_header = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|h| h.to_str().ok())
        .ok_or_else(|| {
            AppError::Unauthorized("Acceso restringido a administrador (falta token)".to_string())
        })?;

    let token = auth_header.strip_prefix("Bearer ").ok_or_else(|| {
        AppError::Unauthorized("Formato de autorizacion invalido (usa Bearer <token>)".to_string())
    })?;

    let session = state.auth.validate_token(token).await.ok_or_else(|| {
        AppError::Unauthorized("Sesion de administrador invalida o expirada".to_string())
    })?;

    req.extensions_mut().insert(session);
    Ok(next.run(req).await)
}

pub async fn admin_login(
    State(state): State<AppState>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, AppError> {
    let res = state.auth.login(&req.username, &req.password).await?;
    Ok(Json(res))
}

pub async fn admin_me(req: Request<Body>) -> Result<Json<serde_json::Value>, AppError> {
    let session = req
        .extensions()
        .get::<AdminSession>()
        .ok_or_else(|| AppError::Unauthorized("No autenticado".to_string()))?;

    Ok(Json(serde_json::json!({
        "authenticated": true,
        "username": session.username,
        "expires_at": session.expires_at.to_rfc3339(),
    })))
}

pub async fn admin_logout(
    State(state): State<AppState>,
    req: Request<Body>,
) -> Json<serde_json::Value> {
    if let Some(token) = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "))
    {
        state.auth.logout(token).await;
    }
    Json(serde_json::json!({ "ok": true }))
}

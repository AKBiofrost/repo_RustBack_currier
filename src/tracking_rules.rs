//! Reglas de negocio de Tracking y Zona Horaria Miami (`America/New_York`).
//!
//! #PASO-06-REGLAS-TRACKING-LATAM
//! Replica con exactitud las reglas de negocio definidas para la hoja `Envíos`:
//! - Zona horaria automática EST/EDT de Miami (`America/New_York`) en formato `dd/MM/yyyy HH:mm:ss`.
//! - Solo 6 estatus permitidos (`ESTATUS_PERMITIDOS`).
//! - Si un envío ya está en `"Entregado"`, no permite modificar su estatus ni ubicación actual.
//! - Si el estatus es `"En tránsito"`, fuerza `"EN EL AVION"` (Aéreo) o `"EN EL BUQUE"` (Marítimo).
//! - Para `"En almacén"`, `"Proceso de aduana"`, `"Listo para entrega"`, `"Retenido"` y `"Entregado"`,
//!   aplica los textos por defecto en MAYÚSCULAS cuando no se ingresa ubicación manual.

use chrono::Utc;
use chrono_tz::America::New_York;

use crate::error::AppError;

pub const ESTATUS_PERMITIDOS: [&str; 6] = [
    "En almacén",
    "En tránsito",
    "Proceso de aduana",
    "Listo para entrega",
    "Entregado",
    "Retenido",
];

/// Devuelve la fecha/hora actual en Miami (`America/New_York`, EST/EDT automático)
/// formateada como `dd/MM/yyyy HH:mm:ss`.
pub fn format_miami_now() -> String {
    Utc::now()
        .with_timezone(&New_York)
        .format("%d/%m/%Y %H:%M:%S")
        .to_string()
}

pub fn limpiar_texto(valor: Option<&str>) -> String {
    valor.unwrap_or("").trim().to_string()
}

pub fn quitar_tildes_minusculas(valor: &str) -> String {
    valor
        .trim()
        .to_lowercase()
        .replace('á', "a")
        .replace('é', "e")
        .replace('í', "i")
        .replace('ó', "o")
        .replace('ú', "u")
}

/// Normaliza `"Aéreo"`/`"aereo"` -> `"Aereo"` y `"Marítimo"`/`"maritimo"` -> `"Maritimo"`.
pub fn normalize_tipo_envio(valor: &str) -> Result<String, AppError> {
    match quitar_tildes_minusculas(valor).as_str() {
        "aereo" => Ok("Aereo".to_string()),
        "maritimo" => Ok("Maritimo".to_string()),
        _ => Err(AppError::BadRequest(format!(
            "Tipo de envio invalido '{valor}'. Valores permitidos: Aereo o Maritimo"
        ))),
    }
}

/// Valida y devuelve el estatus canónico dentro de `ESTATUS_PERMITIDOS`.
pub fn normalize_estatus(valor: &str) -> Result<&'static str, AppError> {
    let limpio = quitar_tildes_minusculas(valor);
    for permitido in ESTATUS_PERMITIDOS {
        if quitar_tildes_minusculas(permitido) == limpio {
            return Ok(permitido);
        }
    }
    Err(AppError::BadRequest(format!(
        "Estatus '{valor}' no permitido. Permitidos: {}",
        ESTATUS_PERMITIDOS.join(", ")
    )))
}

pub fn es_estatus_en_transito(estatus: &str) -> bool {
    quitar_tildes_minusculas(estatus) == "en transito"
}

pub fn obtener_ubicacion_transito_por_tipo(tipo_envio: &str) -> &'static str {
    if quitar_tildes_minusculas(tipo_envio) == "aereo" {
        "EN EL AVION"
    } else {
        "EN EL BUQUE"
    }
}

/// Resuelve `(estatus_final, ubicacion_final)` aplicando las reglas exactas del sistema `Envíos`.
pub fn resolver_estatus_y_ubicacion(
    estatus_solicitado: &str,
    tipo_envio: &str,
    ubicacion_destino: &str,
    ubicacion_ingresada: Option<&str>,
    estado_anterior: Option<(&str, &str)>,
) -> Result<(&'static str, String), AppError> {
    let estatus_canonico = normalize_estatus(estatus_solicitado)?;
    let destino_clean = ubicacion_destino.trim();
    let destino_upper = if destino_clean.is_empty() {
        "PAIS DE DESTINO".to_string()
    } else {
        destino_clean.to_uppercase()
    };

    // Regla de bloqueo: si la guía ya estaba en "Entregado", no se modifica ni estatus ni ubicación.
    if let Some((estatus_ant, ubicacion_ant)) = estado_anterior
        && estatus_ant.trim().eq_ignore_ascii_case("entregado")
    {
        let ubicacion_fija = if ubicacion_ant.trim().is_empty() {
            format!("ENTREGADO EN {destino_upper}")
        } else {
            ubicacion_ant.trim().to_string()
        };
        tracing::info!(
            ubicacion_fija = %ubicacion_fija,
            "[#PASO-06-REGLAS-TRACKING-LATAM] Guia ya entregada; estatus y ubicacion permanecen bloqueados"
        );
        return Ok(("Entregado", ubicacion_fija));
    }

    // Regla solicitada: si el estatus es "En tránsito", la ubicación actual depende del tipo de envío.
    if es_estatus_en_transito(estatus_canonico) {
        let loc = obtener_ubicacion_transito_por_tipo(tipo_envio).to_string();
        tracing::debug!(
            tipo_envio,
            ubicacion = %loc,
            "[#PASO-06-REGLAS-TRACKING-LATAM] Ubicacion automatica por transito"
        );
        return Ok((estatus_canonico, loc));
    }

    let ubicacion_final = limpiar_texto(ubicacion_ingresada).to_uppercase();

    let resuelta = match estatus_canonico {
        "Entregado" => format!("ENTREGADO EN {destino_upper}"),
        "En almacén" => {
            if ubicacion_final.is_empty() {
                "ALMACEN EN FLORIDA".to_string()
            } else {
                ubicacion_final
            }
        }
        "Proceso de aduana" => {
            if ubicacion_final.is_empty() {
                format!("ADUANA EN {destino_upper}")
            } else {
                ubicacion_final
            }
        }
        "Retenido" => {
            if ubicacion_final.is_empty() {
                "RETENIDO EN ADUANA FLORIDA".to_string()
            } else {
                ubicacion_final
            }
        }
        "Listo para entrega" => {
            if ubicacion_final.is_empty() {
                format!("CENTRO DE ENTREGA EN {destino_upper}")
            } else {
                ubicacion_final
            }
        }
        _ => ubicacion_final,
    };

    tracing::debug!(
        estatus = estatus_canonico,
        ubicacion = %resuelta,
        "[#PASO-06-REGLAS-TRACKING-LATAM] Ubicacion resuelta por reglas"
    );

    Ok((estatus_canonico, resuelta))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_in_transit_location_by_shipping_type() {
        let (st, loc_air) =
            resolver_estatus_y_ubicacion("En tránsito", "Aéreo", "Bogota, Colombia", Some("MIAMI"), None)
                .unwrap();
        assert_eq!(st, "En tránsito");
        assert_eq!(loc_air, "EN EL AVION");

        let (_, loc_sea) =
            resolver_estatus_y_ubicacion("En transito", "Marítimo", "La Guaira", None, None)
                .unwrap();
        assert_eq!(loc_sea, "EN EL BUQUE");
    }

    #[test]
    fn locks_delivered_shipment_against_changes() {
        let (st, loc) = resolver_estatus_y_ubicacion(
            "En almacén",
            "Aereo",
            "Lima, Peru",
            Some("MIAMI"),
            Some(("Entregado", "ENTREGADO EN LIMA, PERU")),
        )
        .unwrap();

        assert_eq!(st, "Entregado");
        assert_eq!(loc, "ENTREGADO EN LIMA, PERU");
    }

    #[test]
    fn applies_default_locations_for_each_status() {
        assert_eq!(
            resolver_estatus_y_ubicacion("En almacén", "Aereo", "Quito", None, None)
                .unwrap()
                .1,
            "ALMACEN EN FLORIDA"
        );
        assert_eq!(
            resolver_estatus_y_ubicacion("Proceso de aduana", "Aereo", "Quito", None, None)
                .unwrap()
                .1,
            "ADUANA EN QUITO"
        );
        assert_eq!(
            resolver_estatus_y_ubicacion("Listo para entrega", "Aereo", "Quito", None, None)
                .unwrap()
                .1,
            "CENTRO DE ENTREGA EN QUITO"
        );
        assert_eq!(
            resolver_estatus_y_ubicacion("Retenido", "Aereo", "Quito", None, None)
                .unwrap()
                .1,
            "RETENIDO EN ADUANA FLORIDA"
        );
        assert_eq!(
            resolver_estatus_y_ubicacion("Entregado", "Aereo", "Quito", Some("OTRO LUGAR"), None)
                .unwrap()
                .1,
            "ENTREGADO EN QUITO"
        );
    }
}

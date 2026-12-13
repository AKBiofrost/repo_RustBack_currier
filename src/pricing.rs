//! Cotizador y liquidación de tarifas Florida (USA) -> LATAM.
//!
//! #PASO-05-COTIZADOR-TARIFAS
//! #CONCEPTO-ARITMETICA-CENTAVOS
//! Calcula el flete en centavos USD (`i64`) según modalidad:
//! - **Aéreo**: peso volumétrico = `(L * W * H) / 166`, se cobra `max(peso_real, peso_volumetrico, min_billable_lbs)` en libras.
//! - **Marítimo**: pies cúbicos = `(L * W * H) / 1728` (mínimo `1.0 ft³`).
//!
//! Además suma el manejo aduanal (`customs_fee_cents`) y el seguro opcional (`insurance_bps` sobre valor declarado).

use crate::{
    error::AppError,
    models::{LatamCountry, QuoteRequest, QuoteResponse},
    tracking_rules::normalize_tipo_envio,
};

pub fn calculate_quote(country: &LatamCountry, req: &QuoteRequest) -> Result<QuoteResponse, AppError> {
    if req.weight_lbs <= 0.0 || req.length_in <= 0.0 || req.width_in <= 0.0 || req.height_in <= 0.0 {
        return Err(AppError::BadRequest(
            "Peso y dimensiones deben ser mayores a cero".to_string(),
        ));
    }
    if req.declared_value_cents < 0 {
        return Err(AppError::BadRequest(
            "El valor declarado no puede ser negativo".to_string(),
        ));
    }

    let tipo_envio = normalize_tipo_envio(&req.tipo_envio)?;
    let volume_cuin = req.length_in * req.width_in * req.height_in;
    let volumetric_lbs = round2(volume_cuin / 166.0);
    let cubic_feet = round2(volume_cuin / 1728.0);

    let (billable_units, unit_label, freight_cents, estimated_days) = if tipo_envio == "Aereo" {
        let billable = req
            .weight_lbs
            .max(volumetric_lbs)
            .max(country.min_billable_lbs);
        let billable_rounded = round2(billable);
        let freight = (billable_rounded * country.air_rate_cents_per_lb as f64).round() as i64;
        (
            billable_rounded,
            "lb".to_string(),
            freight,
            country.estimated_air_days.clone(),
        )
    } else {
        let billable_cuft = round2(cubic_feet.max(1.0));
        let freight = (billable_cuft * country.sea_rate_cents_per_cuft as f64).round() as i64;
        (
            billable_cuft,
            "ft³".to_string(),
            freight,
            country.estimated_sea_days.clone(),
        )
    };

    let insurance_cents = if req.include_insurance && req.declared_value_cents > 0 {
        (req.declared_value_cents * i64::from(country.insurance_bps) + 5_000) / 10_000
    } else {
        0
    };

    let customs_fee_cents = country.customs_fee_cents;
    let total_cents = freight_cents + customs_fee_cents + insurance_cents;

    tracing::debug!(
        country = %country.code,
        tipo_envio = %tipo_envio,
        billable_units,
        freight_cents,
        customs_fee_cents,
        insurance_cents,
        total_cents,
        "[#PASO-05-COTIZADOR-TARIFAS] Cotizacion calculada"
    );

    Ok(QuoteResponse {
        country_code: country.code.clone(),
        country_name: country.name.clone(),
        tipo_envio,
        weight_lbs: round2(req.weight_lbs),
        volumetric_lbs,
        cubic_feet,
        billable_units,
        unit_label,
        freight_cents,
        customs_fee_cents,
        insurance_cents,
        total_cents,
        estimated_days,
    })
}

pub fn format_usd(cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let abs = cents.unsigned_abs();
    format!("{sign}${}.{:02} USD", abs / 100, abs % 100)
}

fn round2(val: f64) -> f64 {
    (val * 100.0).round() / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_country() -> LatamCountry {
        LatamCountry {
            code: "CO".to_string(),
            name: "Colombia".to_string(),
            air_rate_cents_per_lb: 480,
            sea_rate_cents_per_cuft: 1950,
            min_billable_lbs: 1.0,
            customs_fee_cents: 400,
            insurance_bps: 250,
            estimated_air_days: "3-5 dias".to_string(),
            estimated_sea_days: "12-18 dias".to_string(),
        }
    }

    #[test]
    fn calculates_air_quote_using_greater_of_actual_or_volumetric() {
        let country = sample_country();
        let quote = calculate_quote(
            &country,
            &QuoteRequest {
                country_code: "CO".to_string(),
                tipo_envio: "Aéreo".to_string(),
                weight_lbs: 3.0,
                length_in: 12.0,
                width_in: 12.0,
                height_in: 10.0, // 1440 / 166 = 8.67 lb
                declared_value_cents: 20_000,
                include_insurance: true,
            },
        )
        .unwrap();

        assert_eq!(quote.tipo_envio, "Aereo");
        assert_eq!(quote.billable_units, 8.67);
        // 8.67 * 480 = 4161.6 -> 4162
        assert_eq!(quote.freight_cents, 4162);
        assert_eq!(quote.customs_fee_cents, 400);
        // 20_000 * 2.5% = 500
        assert_eq!(quote.insurance_cents, 500);
        assert_eq!(quote.total_cents, 5062);
    }

    #[test]
    fn calculates_sea_quote_by_cubic_feet() {
        let country = sample_country();
        let quote = calculate_quote(
            &country,
            &QuoteRequest {
                country_code: "CO".to_string(),
                tipo_envio: "Marítimo".to_string(),
                weight_lbs: 15.0,
                length_in: 24.0,
                width_in: 12.0,
                height_in: 12.0, // 3456 / 1728 = 2.00 ft3
                declared_value_cents: 10_000,
                include_insurance: false,
            },
        )
        .unwrap();

        assert_eq!(quote.tipo_envio, "Maritimo");
        assert_eq!(quote.billable_units, 2.0);
        assert_eq!(quote.freight_cents, 3900);
        assert_eq!(quote.insurance_cents, 0);
        assert_eq!(quote.total_cents, 4300);
    }
}

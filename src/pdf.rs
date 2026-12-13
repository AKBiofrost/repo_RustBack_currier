//! Generador de Factura / Guía Internacional en PDF para AMLEX Courier.
//!
//! #PASO-09-FACTURA-PDF
//! Incluye todos los datos solicitados:
//! - Emisor AMLEX CARGO LLC (Doral / Miami, Florida, USA)
//! - Número de Factura, Número de Guía, Fecha hora Miami (`America/New_York`), Tipo de envío y Estatus
//! - Datos del Cliente remitente (Nombre, **DNI**, **Celular**)
//! - Datos de quien retira/recibe en el país LATAM destino (Nombre, **DNI**, **Celular**, Destino)
//! - Detalle físico del paquete y liquidación en USD (Flete, Manejo Aduanal, Seguro, Total).

use printpdf::{BuiltinFont, Color, Line, Mm, PdfDocument, PdfLayerReference, Point, Rgb};
use std::io::BufWriter;

use crate::{error::AppError, models::ShipmentDetail, pricing::format_usd};

pub fn generate_shipment_invoice_pdf(detail: &ShipmentDetail) -> Result<Vec<u8>, AppError> {
    let s = &detail.shipment;
    let title = format!("Factura {} - Guia {}", s.invoice_number, s.guia);

    tracing::debug!(
        invoice_number = %s.invoice_number,
        guia = %s.guia,
        "[#PASO-09-FACTURA-PDF] Generando factura PDF de paqueteria"
    );

    let (doc, page1, layer1) = PdfDocument::new(&title, Mm(210.0), Mm(297.0), "Factura AMLEX");
    let layer = doc.get_page(page1).get_layer(layer1);

    let font_regular = doc
        .add_builtin_font(BuiltinFont::Helvetica)
        .map_err(|e| AppError::Internal(format!("Error cargando fuente PDF: {e}")))?;
    let font_bold = doc
        .add_builtin_font(BuiltinFont::HelveticaBold)
        .map_err(|e| AppError::Internal(format!("Error cargando fuente bold PDF: {e}")))?;

    // Encabezado AMLEX Florida
    layer.use_text("AMLEX CARGO LLC", 18.0, Mm(20.0), Mm(275.0), &font_bold);
    layer.use_text(
        "Almacen Principal: 8400 NW 25th St, Doral, FL 33122, USA",
        9.5,
        Mm(20.0),
        Mm(268.0),
        &font_regular,
    );
    layer.use_text(
        "Envios Internacionales USA -> LATAM | ops@amlexcargo.local",
        9.0,
        Mm(20.0),
        Mm(262.0),
        &font_regular,
    );

    layer.use_text("FACTURA Y GUIA", 14.0, Mm(135.0), Mm(275.0), &font_bold);
    layer.use_text(
        format!("Factura: {}", s.invoice_number),
        10.0,
        Mm(135.0),
        Mm(268.0),
        &font_bold,
    );
    layer.use_text(
        format!("Guia: {}", s.guia),
        10.0,
        Mm(135.0),
        Mm(262.0),
        &font_bold,
    );
    layer.use_text(
        format!("Fecha Miami: {}", s.fecha_miami),
        8.5,
        Mm(135.0),
        Mm(256.0),
        &font_regular,
    );

    draw_horizontal_line(&layer, 20.0, 190.0, 250.0);

    // Remitente (Cliente) vs Destinatario (Quien retira/recibe en destino)
    layer.use_text("CLIENTE / REMITENTE (ORIGEN)", 10.0, Mm(20.0), Mm(242.0), &font_bold);
    layer.use_text(
        format!("Nombre: {}", s.cliente_nombre),
        9.5,
        Mm(20.0),
        Mm(235.0),
        &font_regular,
    );
    layer.use_text(
        format!("DNI Cliente: {}", s.cliente_dni),
        9.5,
        Mm(20.0),
        Mm(229.0),
        &font_bold,
    );
    layer.use_text(
        format!("Celular Cliente: {}", s.cliente_celular),
        9.5,
        Mm(20.0),
        Mm(223.0),
        &font_regular,
    );

    layer.use_text(
        "QUIEN RETIRA / RECIBE (DESTINO LATAM)",
        10.0,
        Mm(108.0),
        Mm(242.0),
        &font_bold,
    );
    layer.use_text(
        format!("Nombre: {}", s.receptor_nombre),
        9.5,
        Mm(108.0),
        Mm(235.0),
        &font_regular,
    );
    layer.use_text(
        format!("DNI Receptor: {}", s.receptor_dni),
        9.5,
        Mm(108.0),
        Mm(229.0),
        &font_bold,
    );
    layer.use_text(
        format!("Celular Receptor: {}", s.receptor_celular),
        9.5,
        Mm(108.0),
        Mm(223.0),
        &font_regular,
    );

    draw_horizontal_line(&layer, 20.0, 190.0, 216.0);

    // Datos de ruta y estatus
    layer.use_text("RUTA Y TRACKING ACTUAL", 10.0, Mm(20.0), Mm(208.0), &font_bold);
    layer.use_text(
        format!(
            "Pais LATAM: {} ({}) | Destino: {}",
            s.pais_destino_nombre, s.pais_destino_code, s.ubicacion_destino
        ),
        9.5,
        Mm(20.0),
        Mm(201.0),
        &font_regular,
    );
    let arrival_text = if s.fecha_llegada_aproximada.trim().is_empty() {
        "Por confirmar".to_string()
    } else {
        s.fecha_llegada_aproximada.clone()
    };
    layer.use_text(
        format!(
            "Tipo Envio: {} | Estatus: {} | Ubicacion: {} | Llegada aprox: {}",
            s.tipo_envio, s.estatus, s.ubicacion, arrival_text
        ),
        9.0,
        Mm(20.0),
        Mm(195.0),
        &font_regular,
    );

    draw_horizontal_line(&layer, 20.0, 190.0, 188.0);

    // Detalle del paquete
    layer.use_text("DETALLE DEL PAQUETE", 10.0, Mm(20.0), Mm(180.0), &font_bold);
    layer.use_text(
        format!("Contenido: {}", s.package_description),
        9.5,
        Mm(20.0),
        Mm(173.0),
        &font_regular,
    );
    let unit_label = if s.tipo_envio == "Aereo" { "lb" } else { "ft3" };
    layer.use_text(
        format!(
            "Peso real: {:.2} lb | Dimensiones: {:.1}x{:.1}x{:.1} in | Cobro: {:.2} {} | Valor declarado: {}",
            s.weight_lbs,
            s.length_in,
            s.width_in,
            s.height_in,
            s.billable_units,
            unit_label,
            format_usd(s.declared_value_cents)
        ),
        9.0,
        Mm(20.0),
        Mm(167.0),
        &font_regular,
    );

    draw_horizontal_line(&layer, 20.0, 190.0, 159.0);

    // Liquidación de cargos
    layer.use_text("CONCEPTO", 9.5, Mm(20.0), Mm(151.0), &font_bold);
    layer.use_text("IMPORTE", 9.5, Mm(160.0), Mm(151.0), &font_bold);
    draw_horizontal_line(&layer, 20.0, 190.0, 147.0);

    layer.use_text(
        format!("Flete Internacional Florida -> {} ({})", s.pais_destino_nombre, s.tipo_envio),
        9.5,
        Mm(20.0),
        Mm(140.0),
        &font_regular,
    );
    layer.use_text(format_usd(s.freight_cents), 9.5, Mm(160.0), Mm(140.0), &font_regular);

    layer.use_text("Manejo Aduanal y Documentacion", 9.5, Mm(20.0), Mm(133.0), &font_regular);
    layer.use_text(format_usd(s.customs_fee_cents), 9.5, Mm(160.0), Mm(133.0), &font_regular);

    layer.use_text("Seguro de Carga", 9.5, Mm(20.0), Mm(126.0), &font_regular);
    layer.use_text(format_usd(s.insurance_cents), 9.5, Mm(160.0), Mm(126.0), &font_regular);

    draw_horizontal_line(&layer, 120.0, 190.0, 120.0);
    layer.use_text("TOTAL A PAGAR:", 12.0, Mm(120.0), Mm(112.0), &font_bold);
    layer.use_text(format_usd(s.total_cents), 12.0, Mm(160.0), Mm(112.0), &font_bold);

    // Pie de página
    draw_horizontal_line(&layer, 20.0, 190.0, 32.0);
    layer.use_text(
        "Requisito de entrega en destino: presentar DNI original del receptor registrado en esta guia.",
        8.5,
        Mm(20.0),
        Mm(25.0),
        &font_regular,
    );
    layer.use_text(
        "Documento generado por AMLEX Courier Backend (Rust + Axum + SQLite).",
        8.0,
        Mm(20.0),
        Mm(19.0),
        &font_regular,
    );

    let mut buffer = BufWriter::new(Vec::new());
    doc.save(&mut buffer)
        .map_err(|e| AppError::Internal(format!("Error al serializar PDF: {e}")))?;

    buffer
        .into_inner()
        .map_err(|e| AppError::Internal(format!("Error al extraer bytes del PDF: {e}")))
}

fn draw_horizontal_line(layer: &PdfLayerReference, x1: f32, x2: f32, y: f32) {
    layer.set_outline_color(Color::Rgb(Rgb::new(0.75, 0.78, 0.82, None)));
    layer.set_outline_thickness(0.8);
    let line = Line {
        points: vec![
            (Point::new(Mm(x1), Mm(y)), false),
            (Point::new(Mm(x2), Mm(y)), false),
        ],
        is_closed: false,
    };
    layer.add_line(line);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::Shipment;
    use uuid::Uuid;

    #[test]
    fn generates_valid_amlex_pdf() {
        let shipment = Shipment {
            id: Uuid::new_v4(),
            guia: "AMX-2026-000001".to_string(),
            invoice_number: "FAC-AMX-2026-000001".to_string(),
            locker_id: None,
            cliente_nombre: "Luis Mendoza".to_string(),
            cliente_dni: "V-18456789".to_string(),
            cliente_celular: "+1 305 555 0199".to_string(),
            receptor_nombre: "Ana Mendoza".to_string(),
            receptor_dni: "V-20111222".to_string(),
            receptor_celular: "+58 412 555 8899".to_string(),
            pais_destino_code: "VE".to_string(),
            pais_destino_nombre: "Venezuela".to_string(),
            ubicacion_destino: "CARACAS, VENEZUELA".to_string(),
            tipo_envio: "Aereo".to_string(),
            estatus: "En almacén".to_string(),
            ubicacion: "ALMACEN EN FLORIDA".to_string(),
            fecha_miami: "13/12/2026 14:30:00".to_string(),
            fecha_llegada_aproximada: "2026-12-18".to_string(),
            updated_at: "2026-12-13T19:30:00Z".to_string(),
            package_description: "Repuestos electronicos y laptop".to_string(),
            weight_lbs: 5.0,
            length_in: 12.0,
            width_in: 10.0,
            height_in: 8.0,
            billable_units: 5.78,
            declared_value_cents: 50_000,
            freight_cents: 3179,
            customs_fee_cents: 500,
            insurance_cents: 1500,
            total_cents: 5179,
            created_at: "2026-12-13T19:30:00Z".to_string(),
        };

        let pdf_bytes = generate_shipment_invoice_pdf(&ShipmentDetail {
            shipment,
            events: vec![],
        })
        .unwrap();
        assert!(pdf_bytes.starts_with(b"%PDF-"));
        assert!(pdf_bytes.len() > 1000);
    }
}

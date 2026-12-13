-- #PASO-02-CONEXION-DB: Esquema SQLite para paqueteria Florida USA -> LATAM

CREATE TABLE IF NOT EXISTS latam_countries (
    code TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL UNIQUE,
    air_rate_cents_per_lb INTEGER NOT NULL CHECK (air_rate_cents_per_lb > 0),
    sea_rate_cents_per_cuft INTEGER NOT NULL CHECK (sea_rate_cents_per_cuft > 0),
    min_billable_lbs REAL NOT NULL DEFAULT 1.0,
    customs_fee_cents INTEGER NOT NULL DEFAULT 0 CHECK (customs_fee_cents >= 0),
    insurance_bps INTEGER NOT NULL DEFAULT 300 CHECK (insurance_bps >= 0),
    estimated_air_days TEXT NOT NULL,
    estimated_sea_days TEXT NOT NULL,
    active INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE IF NOT EXISTS lockers (
    id TEXT PRIMARY KEY NOT NULL,
    locker_code TEXT NOT NULL UNIQUE,
    full_name TEXT NOT NULL,
    dni TEXT NOT NULL,
    phone TEXT NOT NULL,
    email TEXT NOT NULL,
    destination_country_code TEXT NOT NULL REFERENCES latam_countries(code),
    destination_city TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS locker_sequence (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    last_val INTEGER NOT NULL DEFAULT 0
);
INSERT OR IGNORE INTO locker_sequence (id, last_val) VALUES (1, 0);

CREATE TABLE IF NOT EXISTS shipment_sequence (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    last_val INTEGER NOT NULL DEFAULT 0
);
INSERT OR IGNORE INTO shipment_sequence (id, last_val) VALUES (1, 0);

CREATE TABLE IF NOT EXISTS shipments (
    id TEXT PRIMARY KEY NOT NULL,
    guia TEXT NOT NULL UNIQUE,
    invoice_number TEXT NOT NULL UNIQUE,
    locker_id TEXT REFERENCES lockers(id),

    -- Datos del cliente / remitente (con DNI y celular obligatorios)
    cliente_nombre TEXT NOT NULL,
    cliente_dni TEXT NOT NULL,
    cliente_celular TEXT NOT NULL,

    -- Datos de quien retira o recibe en el pais destino (con DNI y celular obligatorios)
    receptor_nombre TEXT NOT NULL,
    receptor_dni TEXT NOT NULL,
    receptor_celular TEXT NOT NULL,

    -- Campos equivalentes a la hoja 'Envios': Estatus, Ubicacion, Fecha Miami, Tipo envio, Ubicacion Destino
    pais_destino_code TEXT NOT NULL REFERENCES latam_countries(code),
    pais_destino_nombre TEXT NOT NULL,
    ubicacion_destino TEXT NOT NULL,
    tipo_envio TEXT NOT NULL CHECK (tipo_envio IN ('Aereo', 'Maritimo')),
    estatus TEXT NOT NULL CHECK (estatus IN (
        'En almacén',
        'En tránsito',
        'Proceso de aduana',
        'Listo para entrega',
        'Entregado',
        'Retenido'
    )),
    ubicacion TEXT NOT NULL,
    fecha_miami TEXT NOT NULL,
    updated_at TEXT NOT NULL,

    -- Detalles fisicos y liquidacion en centavos USD
    package_description TEXT NOT NULL,
    weight_lbs REAL NOT NULL CHECK (weight_lbs > 0),
    length_in REAL NOT NULL DEFAULT 10.0,
    width_in REAL NOT NULL DEFAULT 10.0,
    height_in REAL NOT NULL DEFAULT 10.0,
    billable_units REAL NOT NULL CHECK (billable_units > 0),
    declared_value_cents INTEGER NOT NULL DEFAULT 0,
    freight_cents INTEGER NOT NULL CHECK (freight_cents >= 0),
    customs_fee_cents INTEGER NOT NULL CHECK (customs_fee_cents >= 0),
    insurance_cents INTEGER NOT NULL CHECK (insurance_cents >= 0),
    total_cents INTEGER NOT NULL CHECK (total_cents >= 0),
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS tracking_events (
    id TEXT PRIMARY KEY NOT NULL,
    shipment_id TEXT NOT NULL REFERENCES shipments(id) ON DELETE CASCADE,
    guia TEXT NOT NULL,
    estatus TEXT NOT NULL,
    ubicacion TEXT NOT NULL,
    nota TEXT NOT NULL,
    fecha_miami TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_shipments_guia ON shipments(guia);
CREATE INDEX IF NOT EXISTS idx_shipments_updated_at ON shipments(updated_at DESC);
CREATE INDEX IF NOT EXISTS idx_tracking_shipment_id ON tracking_events(shipment_id, created_at ASC);

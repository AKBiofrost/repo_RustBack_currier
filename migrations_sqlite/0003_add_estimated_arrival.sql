-- Agrega columna fecha_llegada_aproximada a envios existentes sin perder datos
ALTER TABLE shipments ADD COLUMN fecha_llegada_aproximada TEXT NOT NULL DEFAULT '';

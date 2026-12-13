-- Tarifas configurables iniciales desde Miami, Florida (USA) hacia LATAM
INSERT OR IGNORE INTO latam_countries (
    code, name, air_rate_cents_per_lb, sea_rate_cents_per_cuft, min_billable_lbs,
    customs_fee_cents, insurance_bps, estimated_air_days, estimated_sea_days, active
) VALUES
    ('VE', 'Venezuela', 550, 2200, 1.0, 500, 300, '4-7 dias habiles', '15-22 dias', 1),
    ('CO', 'Colombia', 480, 1950, 1.0, 400, 250, '3-5 dias habiles', '12-18 dias', 1),
    ('MX', 'Mexico', 420, 1800, 1.0, 350, 250, '2-4 dias habiles', '10-15 dias', 1),
    ('EC', 'Ecuador', 520, 2100, 1.0, 600, 300, '4-6 dias habiles', '14-20 dias', 1),
    ('PE', 'Peru', 540, 2150, 1.0, 500, 300, '4-6 dias habiles', '15-21 dias', 1),
    ('CL', 'Chile', 590, 2350, 1.0, 550, 300, '5-7 dias habiles', '18-25 dias', 1),
    ('PA', 'Panama', 390, 1650, 1.0, 300, 200, '2-4 dias habiles', '8-12 dias', 1),
    ('DO', 'Republica Dominicana', 410, 1750, 1.0, 350, 250, '2-4 dias habiles', '8-14 dias', 1),
    ('CR', 'Costa Rica', 430, 1850, 1.0, 350, 250, '3-5 dias habiles', '10-15 dias', 1),
    ('AR', 'Argentina', 650, 2500, 2.0, 700, 350, '5-8 dias habiles', '20-28 dias', 1),
    ('GT', 'Guatemala', 440, 1850, 1.0, 350, 250, '3-5 dias habiles', '10-15 dias', 1),
    ('HN', 'Honduras', 440, 1850, 1.0, 350, 250, '3-5 dias habiles', '10-15 dias', 1),
    ('SV', 'El Salvador', 440, 1850, 1.0, 350, 250, '3-5 dias habiles', '10-15 dias', 1),
    ('NI', 'Nicaragua', 460, 1950, 1.0, 400, 250, '3-6 dias habiles', '12-16 dias', 1),
    ('BO', 'Bolivia', 610, 2400, 2.0, 600, 300, '5-8 dias habiles', '20-26 dias', 1),
    ('PY', 'Paraguay', 600, 2350, 2.0, 600, 300, '5-8 dias habiles', '20-26 dias', 1),
    ('UY', 'Uruguay', 620, 2450, 2.0, 650, 300, '5-8 dias habiles', '20-26 dias', 1);

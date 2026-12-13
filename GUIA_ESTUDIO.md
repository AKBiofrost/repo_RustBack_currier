# Guía de Estudio — AMLEX Courier (Florida USA -> LATAM)

Busca cualquiera de estas etiquetas en el proyecto (`Ctrl + Shift + F`) para recorrer el código paso a paso y ver los logs correspondientes en consola.

## Etiquetas `#PASO-`

### Backend Rust (`src/`)
| Etiqueta | Archivo(s) | Qué hace |
|---|---|---|
| `#PASO-01-ARRANQUE` | [main.rs](src/main.rs), [config.rs](src/config.rs) | Carga `.env`, configura logs `tracing` y lee `Config` |
| `#PASO-02-CONEXION-DB` | [main.rs](src/main.rs), [migrations_sqlite/0001_init.sql](migrations_sqlite/0001_init.sql) | Abre SQLite (`amlex_courier.db`) y ejecuta migraciones + catálogo LATAM |
| `#PASO-02-RUTAS-AXUM` | [routes.rs](src/routes.rs), [lib.rs](src/lib.rs) | Conecta `/api/...` con los archivos compilados de Vue en `static/` |
| `#PASO-03-MODELOS-Y-ERRORES` | [models.rs](src/models.rs), [error.rs](src/error.rs) | Estructuras JSON (`Locker`, `Shipment`, `Quote`) y errores HTTP |
| `#PASO-04-REPOSITORIO-SQLITE` | [repository.rs](src/repository.rs) | Consultas SQLx, transacciones y validación estricta solo a países LATAM |
| `#PASO-05-COTIZADOR-TARIFAS` | [pricing.rs](src/pricing.rs), [routes.rs](src/routes.rs) | Peso real vs volumétrico (Aéreo) y pies cúbicos (Marítimo) + aduana + seguro |
| `#PASO-06-REGLAS-TRACKING-LATAM` | [tracking_rules.rs](src/tracking_rules.rs), [repository.rs](src/repository.rs) | Zona horaria Miami (`America/New_York`), 6 estatus, regla `EN EL AVION`/`EN EL BUQUE` y bloqueo tras `Entregado` |
| `#PASO-07-CASILLEROS-FLORIDA` | [repository.rs](src/repository.rs) | Apertura de casilleros `AMX-MIA-XXXX` con DNI y celular |
| `#PASO-08-CREAR-ENVIO-Y-FACTURA` | [repository.rs](src/repository.rs), [routes.rs](src/routes.rs) | Registro de envío con DNI/celular de cliente y receptor en destino |
| `#PASO-09-FACTURA-PDF` | [pdf.rs](src/pdf.rs), [routes.rs](src/routes.rs) | Generación de factura PDF A4 con datos de remitente y receptor |
| `#PASO-15-AUTH-ADMIN` | [auth.rs](src/auth.rs), [routes.rs](src/routes.rs), [frontend/src/stores/auth.js](frontend/src/stores/auth.js) | Login de administrador, middleware `require_admin` y tokens Bearer |

### Frontend Vue 3 + Vuetify 3 + Vue Router (`frontend/src/`)
| Etiqueta | Archivo | Qué hace |
|---|---|---|
| `#PASO-10-VUE-ARRANQUE` | [frontend/src/main.js](frontend/src/main.js) | Carga Vuetify 3 (tema blanco Google), Vue Router y montado |
| `#PASO-11-VUE-API` | [frontend/src/api.js](frontend/src/api.js) | Wrapper `fetch` con header `Authorization: Bearer` y descarga PDF autenticada |
| `#PASO-12-VUE-TRACKING` | [frontend/src/views/PublicTrackingView.vue](frontend/src/views/PublicTrackingView.vue), [frontend/src/utils/trackingRules.js](frontend/src/utils/trackingRules.js) | Página pública de consulta por guía y reglas de ubicación |
| `#PASO-13-VUE-ENVIOS` | [frontend/src/views/AdminShipmentsView.vue](frontend/src/views/AdminShipmentsView.vue) | Página oculta Admin: envíos LATAM, sugerencias dinámicas y factura PDF |
| `#PASO-14-VUE-COTIZADOR` | [frontend/src/views/AdminQuoteView.vue](frontend/src/views/AdminQuoteView.vue) | Página oculta Admin: cotizador Aéreo/Marítimo + tarifario LATAM |
| `#PASO-16-VUE-ROUTER` | [frontend/src/router/index.js](frontend/src/router/index.js), [frontend/src/App.vue](frontend/src/App.vue) | Guardia `router.beforeEach` y separación entre página pública y rutas Admin |

## Conceptos clave (`#CONCEPTO-`)
- `#CONCEPTO-TRANSACCION-SQL`: atomicidad al crear casilleros, folios secuenciales y eventos de tracking.
- `#CONCEPTO-ARITMETICA-CENTAVOS`: cálculo exacto de tarifas y seguros en centavos USD (`i64`).

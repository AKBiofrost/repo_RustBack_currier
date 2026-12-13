# AMLEX Courier — Envíos de Paquetería Florida (USA) -> LATAM

Sistema full-stack en **Rust (Axum + SQLite)** y **Vue 3 + Vuetify 3** para gestión de paquetería desde Miami/Doral, Florida hacia países de Latinoamérica.

## Funcionalidades principales
- **Solo destinos LATAM**: catálogo configurable (`latam_countries`) con 17 países LATAM; el backend rechaza envíos o casilleros fuera de LATAM.
- **Casilleros en Miami (`AMX-MIA-XXXX`)**: registro de clientes con DNI, celular, email y ciudad LATAM.
- **Cotizador Florida -> LATAM**: cálculo **Aéreo** (peso real vs volumétrico `(L*W*H)/166`) y **Marítimo** (pies cúbicos `(L*W*H)/1728`), manejo aduanal y seguro opcional.
- **Tracking con reglas de negocio y hora de Miami (`America/New_York`)**:
  - Estatus permitidos: `En almacén`, `En tránsito`, `Proceso de aduana`, `Listo para entrega`, `Entregado`, `Retenido`.
  - Si el estatus es `En tránsito`: asigna `EN EL AVION` (Aéreo) o `EN EL BUQUE` (Marítimo).
  - Si un envío ya está en `Entregado`, su estatus y ubicación quedan bloqueados frente a cambios posteriores.
  - Historial completo paso a paso en `tracking_events` con formato `dd/MM/yyyy HH:mm:ss` en zona `America/New_York` (EST/EDT automático).
- **Factura PDF descargable (`GET /api/shipments/{id}/invoice/pdf`)**: incluye DNI y celular tanto del **cliente remitente** como de **quien retira/recibe en el país destino**.
- **Rutas Públicas vs Administrador (Vue Router + Middleware Axum)**:
  - **Página pública (`/`)**: consulta de tracking por número de guía (sin exponer datos sensibles ni menús de gestión).
  - **Páginas ocultas de Administrador (`/admin/envios`, `/admin/cotizador`, `/admin/casilleros`)**: protegidas con login (`/admin/login`), guardia de navegación en Vue Router y token `Bearer` verificado en Rust.
  - Credenciales por defecto en `.env`: `ADMIN_USER=admin`, `ADMIN_PASSWORD=amlex2026`.

## Ejecución rápida

```powershell
cd c:\Users\DELL\Work_Documents\En_Proceso\Rust\amlex
.\target\debug\amlex.exe
```

Abre `http://127.0.0.1:8090` en tu navegador. Consulta [GUIA_ESTUDIO.md](GUIA_ESTUDIO.md) para estudiar el código con las etiquetas `#PASO-`.
"# repo_RustBack_currier" 

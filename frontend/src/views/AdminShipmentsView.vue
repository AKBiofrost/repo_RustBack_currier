<template>
  <!-- #PASO-13-VUE-ENVIOS: Gestion privada (Admin) de envios LATAM, tracking y facturas PDF -->
  <div>
    <div class="d-flex flex-wrap justify-space-between align-center ga-3 mb-4">
      <div>
        <h2 class="text-h5 font-weight-bold">📦 Envíos Florida &rarr; LATAM</h2>
        <p class="text-body-2 text-medium-emphasis">
          Registro exclusivo a países LATAM, tracking con reglas automáticas y factura PDF con DNI/celular
        </p>
      </div>
      <div class="d-flex ga-2">
        <v-btn
          color="primary"
          class="emoji-btn px-5"
          @click="newShipmentDialog = true"
        >
          <span class="btn-emoji mr-2">📦</span> Registrar Envío
        </v-btn>
        <v-btn
          variant="tonal"
          class="emoji-btn"
          :loading="loadingShipments"
          title="Actualizar lista"
          @click="loadAll"
        >
          <span class="btn-emoji">🔄</span>
        </v-btn>
      </div>
    </div>

    <v-card class="google-card">
      <v-data-table
        :headers="shipmentHeaders"
        :items="shipments"
        :loading="loadingShipments"
        item-value="shipment.id"
        no-data-text="Aún no hay envíos registrados. Haz clic en 'Registrar Envío'."
      >
        <template #item.guia="{ item }">
          <div class="font-weight-bold">{{ item.shipment.guia }}</div>
          <div class="text-caption text-medium-emphasis">{{ item.shipment.invoice_number }}</div>
        </template>

        <template #item.cliente="{ item }">
          <div class="font-weight-medium">{{ item.shipment.cliente_nombre }}</div>
          <div class="text-caption text-medium-emphasis">
            DNI: {{ item.shipment.cliente_dni }} &bull; {{ item.shipment.cliente_celular }}
          </div>
        </template>

        <template #item.receptor="{ item }">
          <div class="font-weight-medium">{{ item.shipment.receptor_nombre }}</div>
          <div class="text-caption text-medium-emphasis">
            DNI: {{ item.shipment.receptor_dni }} &bull; {{ item.shipment.receptor_celular }}
          </div>
        </template>

        <template #item.destino="{ item }">
          <div>{{ item.shipment.pais_destino_nombre }} ({{ item.shipment.pais_destino_code }})</div>
          <div class="text-caption text-medium-emphasis">{{ item.shipment.ubicacion_destino }}</div>
        </template>

        <template #item.estatus="{ item }">
          <v-chip
            size="small"
            :color="statusColor(item.shipment.estatus)"
            variant="flat"
            class="font-weight-bold"
          >
            {{ item.shipment.estatus }}
          </v-chip>
          <div class="text-caption mt-1">{{ item.shipment.ubicacion }}</div>
        </template>

        <template #item.tipo="{ item }">
          <v-chip size="x-small" variant="tonal" color="info">
            {{ item.shipment.tipo_envio }}
          </v-chip>
          <div class="text-caption text-medium-emphasis mt-1">{{ item.shipment.fecha_miami }}</div>
          <div v-if="item.shipment.fecha_llegada_aproximada" class="text-caption text-primary">
            📅 Llegada aprox: {{ item.shipment.fecha_llegada_aproximada }}
          </div>
        </template>

        <template #item.total="{ item }">
          <span class="font-weight-bold text-primary">
            {{ formatUsd(item.shipment.total_cents) }}
          </span>
        </template>

        <template #item.actions="{ item }">
          <div class="d-flex ga-1">
            <v-btn
              size="small"
              color="warning"
              variant="tonal"
              class="emoji-btn"
              title="Actualizar Tracking"
              @click="openTrackingDialog(item.shipment)"
            >
              <span class="btn-emoji">✏️</span>
            </v-btn>
            <v-btn
              size="small"
              color="primary"
              variant="tonal"
              class="emoji-btn"
              title="Descargar Factura PDF"
              @click="handlePdfDownload(item.shipment)"
            >
              <span class="btn-emoji">📄</span>
            </v-btn>
            <v-btn
              size="small"
              variant="text"
              class="emoji-btn"
              title="Ver en Tracking Público"
              @click="router.push({ path: '/', query: { guia: item.shipment.guia } })"
            >
              <span class="btn-emoji">🛰️</span>
            </v-btn>
          </div>
        </template>
      </v-data-table>
    </v-card>

    <!-- DIALOG: REGISTRAR NUEVO ENVIO -->
    <v-dialog v-model="newShipmentDialog" max-width="820">
      <v-card class="google-card">
        <v-card-title class="d-flex justify-space-between align-center">
          <span>📦 Registrar Nuevo Envío (Florida &rarr; LATAM)</span>
          <v-btn variant="text" class="emoji-btn" @click="newShipmentDialog = false">
            <span class="btn-emoji">✖️</span>
          </v-btn>
        </v-card-title>
        <v-divider />
        <v-form ref="shipmentFormRef" @submit.prevent="submitShipment">
          <v-card-text>
            <v-select
              v-model="shipmentForm.locker_id"
              :items="lockers"
              :item-title="l => `${l.locker_code} — ${l.full_name} (DNI: ${l.dni})`"
              item-value="id"
              label="Autocompletar desde Casillero Miami (opcional)"
              clearable
              variant="outlined"
              density="compact"
              class="mb-3"
              @update:model-value="applyLocker"
            />

            <v-row>
              <v-col cols="12" md="6">
                <div class="text-subtitle-2 font-weight-bold mb-2">Cliente / Remitente</div>
                <v-text-field
                  v-model="shipmentForm.cliente_nombre"
                  label="Nombre completo del cliente"
                  variant="outlined"
                  density="compact"
                  class="mb-2"
                  required
                />
                <v-text-field
                  v-model="shipmentForm.cliente_dni"
                  label="DNI del cliente"
                  variant="outlined"
                  density="compact"
                  class="mb-2"
                  required
                />
                <v-text-field
                  v-model="shipmentForm.cliente_celular"
                  label="Celular del cliente"
                  variant="outlined"
                  density="compact"
                  required
                />
              </v-col>

              <v-col cols="12" md="6">
                <div class="text-subtitle-2 font-weight-bold mb-2">
                  Quien Retira / Recibe en País Destino
                </div>
                <v-text-field
                  v-model="shipmentForm.receptor_nombre"
                  label="Nombre de quien retira/recibe"
                  variant="outlined"
                  density="compact"
                  class="mb-2"
                  required
                />
                <v-text-field
                  v-model="shipmentForm.receptor_dni"
                  label="DNI de quien retira/recibe"
                  variant="outlined"
                  density="compact"
                  class="mb-2"
                  required
                />
                <v-text-field
                  v-model="shipmentForm.receptor_celular"
                  label="Celular de quien retira/recibe"
                  variant="outlined"
                  density="compact"
                  required
                />
              </v-col>
            </v-row>

            <v-divider class="my-3" />

            <v-row>
              <v-col cols="12" md="4">
                <v-text-field
                  v-model="shipmentForm.guia"
                  label="Número de Guía *"
                  placeholder="Ej. AMX-2026-000001"
                  variant="outlined"
                  density="compact"
                  :rules="[v => !!v?.trim() || 'El número de guía es obligatorio']"
                  required
                />
              </v-col>
              <v-col cols="12" md="4">
                <v-select
                  v-model="shipmentForm.pais_destino_code"
                  :items="countries"
                  item-title="name"
                  item-value="code"
                  label="País Destino (Solo LATAM)"
                  variant="outlined"
                  density="compact"
                />
              </v-col>
              <v-col cols="12" md="4">
                <v-text-field
                  v-model="shipmentForm.ubicacion_destino"
                  label="Ciudad / Ubicación Destino"
                  placeholder="Ej. Caracas, Venezuela"
                  variant="outlined"
                  density="compact"
                  required
                />
              </v-col>
            </v-row>

            <v-row>
              <v-col cols="12" md="4">
                <v-select
                  v-model="shipmentForm.tipo_envio"
                  :items="[
                    { title: 'Aéreo', value: 'Aereo' },
                    { title: 'Marítimo', value: 'Maritimo' },
                  ]"
                  label="Tipo de Envío"
                  variant="outlined"
                  density="compact"
                />
              </v-col>
              <v-col cols="12" md="4">
                <v-select
                  v-model="shipmentForm.estatus"
                  :items="statuses"
                  label="Estatus Inicial"
                  variant="outlined"
                  density="compact"
                />
              </v-col>
              <v-col cols="12" md="4">
                <v-combobox
                  v-model="shipmentForm.ubicacion"
                  :items="shipmentLocationSuggestions"
                  :disabled="isAutoUbicacion(shipmentForm.estatus)"
                  label="Ubicación Actual (sugerida según estatus)"
                  placeholder="Elige sugerencia o escribe"
                  variant="outlined"
                  density="compact"
                  hide-details="auto"
                />
              </v-col>
            </v-row>

            <div class="d-flex flex-wrap align-center ga-1 mb-3">
              <span class="text-caption text-medium-emphasis mr-1">Sugerencias:</span>
              <v-chip
                v-for="sug in shipmentLocationSuggestions"
                :key="sug"
                size="x-small"
                color="primary"
                variant="tonal"
                :disabled="isAutoUbicacion(shipmentForm.estatus)"
                @click="shipmentForm.ubicacion = sug"
              >
                {{ sug }}
              </v-chip>
              <v-chip size="x-small" color="info" variant="outlined" class="ml-auto">
                Regla final: {{ shipmentResolvedLocation }}
              </v-chip>
            </div>

            <v-row>
              <v-col cols="12" md="6">
                <v-text-field
                  v-model="shipmentForm.package_description"
                  label="Descripción del paquete"
                  placeholder="Ej. Electrónicos y ropa"
                  variant="outlined"
                  density="compact"
                  required
                />
              </v-col>
              <v-col cols="12" md="3">
                <v-text-field
                  v-model="shipmentForm.fecha_llegada_aproximada"
                  label="📅 Llegada Aproximada *"
                  type="date"
                  variant="outlined"
                  density="compact"
                  :rules="[v => !!v?.trim() || 'La fecha de llegada es obligatoria']"
                  required
                />
              </v-col>
              <v-col cols="6" md="1">
                <v-text-field
                  v-model.number="shipmentForm.weight_lbs"
                  label="Peso (lb)"
                  type="number"
                  step="0.1"
                  min="0.1"
                  variant="outlined"
                  density="compact"
                />
              </v-col>
              <v-col cols="6" md="2">
                <v-text-field
                  v-model.number="shipmentForm.declared_value_usd"
                  label="Valor ($)"
                  type="number"
                  min="0"
                  variant="outlined"
                  density="compact"
                />
              </v-col>
            </v-row>

            <v-row>
              <v-col cols="4">
                <v-text-field
                  v-model.number="shipmentForm.length_in"
                  label="Largo (in)"
                  type="number"
                  min="1"
                  variant="outlined"
                  density="compact"
                />
              </v-col>
              <v-col cols="4">
                <v-text-field
                  v-model.number="shipmentForm.width_in"
                  label="Ancho (in)"
                  type="number"
                  min="1"
                  variant="outlined"
                  density="compact"
                />
              </v-col>
              <v-col cols="4">
                <v-text-field
                  v-model.number="shipmentForm.height_in"
                  label="Alto (in)"
                  type="number"
                  min="1"
                  variant="outlined"
                  density="compact"
                />
              </v-col>
            </v-row>

            <v-switch
              v-model="shipmentForm.include_insurance"
              label="Incluir seguro sobre valor declarado"
              color="primary"
              density="compact"
              hide-details
            />
          </v-card-text>
          <v-card-actions class="px-6 pb-4">
            <v-spacer />
            <v-btn variant="text" class="emoji-btn" @click="newShipmentDialog = false">
              <span class="btn-emoji mr-1">❌</span> Cancelar
            </v-btn>
            <v-btn type="submit" color="primary" variant="flat" class="emoji-btn px-5" :loading="savingShipment">
              <span class="btn-emoji mr-2">✅</span> Registrar Envío y Factura
            </v-btn>
          </v-card-actions>
        </v-form>
      </v-card>
    </v-dialog>

    <!-- DIALOG: ACTUALIZAR TRACKING -->
    <v-dialog v-model="trackingDialog.open" max-width="540">
      <v-card class="google-card">
        <v-card-title>🛰️ Actualizar Tracking — {{ trackingDialog.guia }}</v-card-title>
        <v-divider />
        <v-form @submit.prevent="submitTrackingUpdate">
          <v-card-text>
            <v-alert
              v-if="trackingDialog.wasDelivered"
              type="warning"
              variant="tonal"
              class="mb-3"
            >
              Esta guía ya está en estado <strong>Entregado</strong>. Por regla de negocio no se puede modificar su estatus ni ubicación.
            </v-alert>

            <v-select
              v-model="trackingDialog.estatus"
              :items="statuses"
              label="Nuevo Estatus"
              variant="outlined"
              density="compact"
              class="mb-2"
            />
            <v-select
              v-model="trackingDialog.tipo_envio"
              :items="[
                { title: 'Aéreo', value: 'Aereo' },
                { title: 'Marítimo', value: 'Maritimo' },
              ]"
              label="Tipo de Envío"
              variant="outlined"
              density="compact"
              class="mb-2"
            />
            <v-combobox
              v-model="trackingDialog.ubicacion"
              :items="trackingLocationSuggestions"
              :disabled="trackingDialog.wasDelivered || isAutoUbicacion(trackingDialog.estatus)"
              label="Ubicación Actual (sugerida según estatus)"
              placeholder="Elige una sugerencia o escribe ubicación"
              variant="outlined"
              density="compact"
              class="mb-2"
            />
            <div class="d-flex flex-wrap align-center ga-1 mb-3">
              <span class="text-caption text-medium-emphasis mr-1">Sugerencias:</span>
              <v-chip
                v-for="sug in trackingLocationSuggestions"
                :key="sug"
                size="x-small"
                color="primary"
                variant="tonal"
                :disabled="trackingDialog.wasDelivered || isAutoUbicacion(trackingDialog.estatus)"
                @click="trackingDialog.ubicacion = sug"
              >
                {{ sug }}
              </v-chip>
            </div>
            <v-alert type="info" variant="tonal" density="compact" class="mb-3">
              Ubicación final según reglas: <strong>{{ trackingResolvedLocation }}</strong>
            </v-alert>
            <v-text-field
              v-model="trackingDialog.nota"
              label="Nota de bitácora"
              placeholder="Ej. Despachado desde Doral FL"
              variant="outlined"
              density="compact"
            />
          </v-card-text>
          <v-card-actions class="px-6 pb-4">
            <v-spacer />
            <v-btn variant="text" class="emoji-btn" @click="trackingDialog.open = false">
              <span class="btn-emoji mr-1">❌</span> Cancelar
            </v-btn>
            <v-btn type="submit" color="warning" variant="flat" class="emoji-btn px-5" :loading="updatingTracking">
              <span class="btn-emoji mr-2">💾</span> Guardar Estatus
            </v-btn>
          </v-card-actions>
        </v-form>
      </v-card>
    </v-dialog>
  </div>
</template>

<script setup>
import { computed, inject, onMounted, reactive, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { apiRequest, downloadProtectedPdf, formatUsd } from '../api'
import {
  isAutoUbicacion,
  obtenerSugerenciasUbicacion,
  resolverUbicacionPorReglas,
  statusColor,
} from '../utils/trackingRules'

const router = useRouter()
const notify = inject('notify')

const countries = ref([])
const statuses = ref([])
const lockers = ref([])
const shipments = ref([])
const loadingShipments = ref(false)
const savingShipment = ref(false)
const updatingTracking = ref(false)

const newShipmentDialog = ref(false)
const shipmentFormRef = ref(null)

function defaultArrivalDate(tipoEnvio) {
  const days = tipoEnvio === 'Maritimo' ? 15 : 5
  const d = new Date()
  d.setDate(d.getDate() + days)
  return d.toISOString().slice(0, 10)
}

const shipmentForm = reactive({
  guia: '',
  locker_id: null,
  cliente_nombre: '',
  cliente_dni: '',
  cliente_celular: '',
  receptor_nombre: '',
  receptor_dni: '',
  receptor_celular: '',
  pais_destino_code: 'VE',
  ubicacion_destino: '',
  tipo_envio: 'Aereo',
  estatus: 'En almacén',
  ubicacion: '',
  fecha_llegada_aproximada: defaultArrivalDate('Aereo'),
  package_description: '',
  weight_lbs: 4.0,
  length_in: 12.0,
  width_in: 10.0,
  height_in: 8.0,
  declared_value_usd: 200,
  include_insurance: true,
})

const trackingDialog = reactive({
  open: false,
  guia: '',
  estatus: 'En tránsito',
  tipo_envio: 'Aereo',
  ubicacion_destino: '',
  ubicacion: '',
  nota: '',
  wasDelivered: false,
  previousStatus: '',
  previousLocation: '',
})

const shipmentHeaders = [
  { title: 'Guía / Factura', key: 'guia' },
  { title: 'Cliente (DNI/Cel)', key: 'cliente' },
  { title: 'Quien Retira (DNI/Cel)', key: 'receptor' },
  { title: 'Destino LATAM', key: 'destino' },
  { title: 'Estatus / Ubicación', key: 'estatus' },
  { title: 'Tipo / Fecha Miami', key: 'tipo' },
  { title: 'Total', key: 'total' },
  { title: 'Acciones', key: 'actions', sortable: false },
]

const shipmentLocationSuggestions = computed(() =>
  obtenerSugerenciasUbicacion(
    shipmentForm.estatus,
    shipmentForm.tipo_envio,
    shipmentForm.ubicacion_destino,
    null
  )
)

const shipmentResolvedLocation = computed(() =>
  resolverUbicacionPorReglas(
    shipmentForm.estatus,
    shipmentForm.tipo_envio,
    shipmentForm.ubicacion_destino,
    shipmentForm.ubicacion,
    null
  )
)

const trackingLocationSuggestions = computed(() =>
  obtenerSugerenciasUbicacion(
    trackingDialog.estatus,
    trackingDialog.tipo_envio,
    trackingDialog.ubicacion_destino,
    trackingDialog.wasDelivered ? ['', '', trackingDialog.previousStatus, trackingDialog.previousLocation] : null
  )
)

const trackingResolvedLocation = computed(() =>
  resolverUbicacionPorReglas(
    trackingDialog.estatus,
    trackingDialog.tipo_envio,
    trackingDialog.ubicacion_destino,
    trackingDialog.ubicacion,
    trackingDialog.wasDelivered ? ['', '', trackingDialog.previousStatus, trackingDialog.previousLocation] : null
  )
)

watch(
  () => shipmentForm.tipo_envio,
  (tipo) => {
    shipmentForm.fecha_llegada_aproximada = defaultArrivalDate(tipo)
  }
)

watch(
  () => [shipmentForm.estatus, shipmentForm.tipo_envio, shipmentForm.ubicacion_destino],
  () => {
    shipmentForm.ubicacion = resolverUbicacionPorReglas(
      shipmentForm.estatus,
      shipmentForm.tipo_envio,
      shipmentForm.ubicacion_destino,
      '',
      null
    )
  },
  { immediate: true }
)

watch(
  () => [trackingDialog.estatus, trackingDialog.tipo_envio],
  () => {
    if (trackingDialog.wasDelivered) {
      trackingDialog.ubicacion = trackingDialog.previousLocation
      return
    }
    trackingDialog.ubicacion = resolverUbicacionPorReglas(
      trackingDialog.estatus,
      trackingDialog.tipo_envio,
      trackingDialog.ubicacion_destino,
      '',
      null
    )
  }
)

async function loadAll() {
  loadingShipments.value = true
  try {
    const [c, s, l, sh] = await Promise.all([
      apiRequest('/api/countries'),
      apiRequest('/api/statuses'),
      apiRequest('/api/lockers'),
      apiRequest('/api/shipments'),
    ])
    countries.value = c
    statuses.value = s
    lockers.value = l
    shipments.value = sh
  } catch (err) {
    notify(err.message, 'error')
  } finally {
    loadingShipments.value = false
  }
}

function applyLocker(lockerId) {
  const locker = lockers.value.find((l) => l.id === lockerId)
  if (!locker) return
  shipmentForm.cliente_nombre = locker.full_name
  shipmentForm.cliente_dni = locker.dni
  shipmentForm.cliente_celular = locker.phone
  shipmentForm.pais_destino_code = locker.destination_country_code
  shipmentForm.ubicacion_destino = locker.destination_city
}

async function submitShipment() {
  const validation = await shipmentFormRef.value?.validate()
  if (!validation?.valid) return
  if (!shipmentForm.guia.trim()) {
    notify('El número de guía es obligatorio en el registro', 'error')
    return
  }

  savingShipment.value = true
  try {
    const created = await apiRequest('/api/shipments', {
      method: 'POST',
      body: JSON.stringify({
        guia: shipmentForm.guia.trim().toUpperCase(),
        locker_id: shipmentForm.locker_id || null,
        cliente_nombre: shipmentForm.cliente_nombre.trim(),
        cliente_dni: shipmentForm.cliente_dni.trim(),
        cliente_celular: shipmentForm.cliente_celular.trim(),
        receptor_nombre: shipmentForm.receptor_nombre.trim(),
        receptor_dni: shipmentForm.receptor_dni.trim(),
        receptor_celular: shipmentForm.receptor_celular.trim(),
        pais_destino_code: shipmentForm.pais_destino_code,
        ubicacion_destino: shipmentForm.ubicacion_destino.trim(),
        tipo_envio: shipmentForm.tipo_envio,
        estatus: shipmentForm.estatus,
        ubicacion: shipmentForm.ubicacion.trim() || null,
        fecha_llegada_aproximada: shipmentForm.fecha_llegada_aproximada || null,
        package_description: shipmentForm.package_description.trim(),
        weight_lbs: Number(shipmentForm.weight_lbs),
        length_in: Number(shipmentForm.length_in),
        width_in: Number(shipmentForm.width_in),
        height_in: Number(shipmentForm.height_in),
        declared_value_cents: Math.round(Number(shipmentForm.declared_value_usd || 0) * 100),
        include_insurance: shipmentForm.include_insurance,
      }),
    })
    newShipmentDialog.value = false
    notify(`Envío ${created.shipment.guia} registrado con factura ${created.shipment.invoice_number}`)
    await loadAll()
  } catch (err) {
    notify(err.message, 'error')
  } finally {
    savingShipment.value = false
  }
}

function openTrackingDialog(shipment) {
  trackingDialog.guia = shipment.guia
  trackingDialog.estatus = shipment.estatus
  trackingDialog.tipo_envio = shipment.tipo_envio
  trackingDialog.ubicacion_destino = shipment.ubicacion_destino
  trackingDialog.wasDelivered = shipment.estatus === 'Entregado'
  trackingDialog.previousStatus = shipment.estatus
  trackingDialog.previousLocation = shipment.ubicacion
  trackingDialog.ubicacion = shipment.ubicacion
  trackingDialog.nota = ''
  trackingDialog.open = true
}

async function submitTrackingUpdate() {
  updatingTracking.value = true
  try {
    const res = await apiRequest('/api/tracking', {
      method: 'POST',
      body: JSON.stringify({
        guia: trackingDialog.guia,
        estatus: trackingDialog.estatus,
        tipo_envio: trackingDialog.tipo_envio,
        ubicacion: trackingDialog.ubicacion.trim() || null,
        nota: trackingDialog.nota.trim() || null,
      }),
    })
    trackingDialog.open = false
    notify(res.mensaje, res.accion === 'bloqueado_entregado' ? 'warning' : 'success')
    await loadAll()
  } catch (err) {
    notify(err.message, 'error')
  } finally {
    updatingTracking.value = false
  }
}

async function handlePdfDownload(shipment) {
  try {
    await downloadProtectedPdf(shipment.id, `${shipment.invoice_number}-${shipment.guia}.pdf`)
  } catch (err) {
    notify(err.message, 'error')
  }
}

onMounted(loadAll)
</script>

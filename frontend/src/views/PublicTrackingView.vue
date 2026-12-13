<template>
  <!-- #PASO-12-VUE-TRACKING: Vista PUBLICA Mobile-First de consulta de tracking -->
  <v-row justify="center" no-gutters>
    <v-col cols="12" sm="11" md="9" lg="7">
      <!-- Hero Mobile-First con logotipo temporal gratuito y buscador tactil -->
      <v-card class="google-card pa-4 pa-sm-6 mb-4 mb-sm-6">
        <div class="d-flex flex-column align-center text-center mb-4">
          <AmlexLogo :size="56" :show-wordmark="false" class="mb-2" />
          <h1 class="text-h5 text-sm-h4 font-weight-bold text-high-emphasis">
            Rastrea tu Envío
          </h1>
          <p class="text-body-2 text-medium-emphasis mt-1 mb-0">
            🇺🇸 Florida, USA &rarr; 🌎 Latinoamérica &bull; Hora oficial Miami (EST/EDT)
          </p>
        </div>

        <v-form @submit.prevent="searchTracking">
          <div class="d-flex flex-column flex-sm-row ga-3 align-stretch align-sm-center">
            <v-text-field
              v-model="trackingQuery"
              label="Número de Guía"
              placeholder="Ej. AMX-VE-1001"
              variant="outlined"
              density="comfortable"
              prepend-inner-icon="mdi-barcode-scan"
              clearable
              hide-details
              autocapitalize="characters"
              class="flex-grow-1"
            />
            <v-btn
              type="submit"
              color="primary"
              size="large"
              height="48"
              class="emoji-btn px-sm-6"
              :loading="searching"
            >
              <span class="btn-emoji mr-2">🔍</span> Buscar Guía
            </v-btn>
          </div>
        </v-form>
      </v-card>

      <!-- Alerta cuando la guia no existe -->
      <v-alert
        v-if="trackingResult && !trackingResult.encontrado"
        type="warning"
        variant="tonal"
        border="start"
        rounded="xl"
        class="mb-4"
      >
        No encontramos ningún envío con la guía
        <strong>{{ trackingQuery.trim().toUpperCase() }}</strong>. Verifica el código e intenta de nuevo.
      </v-alert>

      <!-- Tarjeta de resultado Mobile-First -->
      <v-card v-if="trackingResult?.encontrado" class="google-card overflow-hidden">
        <div class="pa-4 pa-sm-5">
          <div class="d-flex flex-wrap justify-space-between align-center ga-2 mb-3">
            <div class="d-flex align-center flex-wrap ga-2">
              <span class="text-h6 font-weight-bold">{{ trackingResult.guia }}</span>
              <v-chip
                size="small"
                :color="statusColor(trackingResult.estatus)"
                variant="flat"
                class="font-weight-bold"
              >
                {{ trackingResult.estatus }}
              </v-chip>
            </div>
            <v-chip size="small" color="primary" variant="tonal" class="font-weight-medium">
              {{ trackingResult.tipo_envio === 'Aereo' ? '✈️ Aéreo' : '🚢 Marítimo' }}
            </v-chip>
          </div>

          <!-- Destacado principal para lectura rapida en pantalla movil -->
          <v-sheet
            rounded="xl"
            color="surface-variant"
            class="pa-3 pa-sm-4 mb-4 border"
          >
            <div class="text-caption text-medium-emphasis font-weight-medium">
              📍 UBICACIÓN ACTUAL
            </div>
            <div class="text-subtitle-1 text-sm-h6 font-weight-bold text-primary mt-1">
              {{ trackingResult.ubicacion }}
            </div>
            <div class="text-caption text-medium-emphasis mt-1">
              🕒 Actualizado (Miami): {{ trackingResult.fecha }}
            </div>
            <div v-if="trackingResult.fecha_llegada_aproximada" class="text-caption font-weight-medium text-high-emphasis mt-1">
              📅 Llegada aproximada: {{ trackingResult.fecha_llegada_aproximada }}
            </div>
          </v-sheet>

          <!-- Datos secundarios apilados 1 columna en movil, 2 en tablet/PC -->
          <v-row dense>
            <v-col cols="12" sm="6">
              <v-list density="compact" class="bg-transparent pa-0">
                <v-list-item class="px-0" prepend-icon="mdi-earth">
                  <v-list-item-title class="text-caption text-medium-emphasis">
                    Destino LATAM
                  </v-list-item-title>
                  <v-list-item-subtitle class="text-body-2 font-weight-medium text-high-emphasis text-wrap opacity-100">
                    {{ trackingResult.pais_destino_nombre }} ({{ trackingResult.ubicacion_destino }})
                  </v-list-item-subtitle>
                </v-list-item>
              </v-list>
            </v-col>

            <v-col cols="12" sm="6">
              <v-list density="compact" class="bg-transparent pa-0">
                <v-list-item class="px-0" prepend-icon="mdi-account-outline">
                  <v-list-item-title class="text-caption text-medium-emphasis">
                    Titular del Envío
                  </v-list-item-title>
                  <v-list-item-subtitle class="text-body-2 font-weight-medium text-high-emphasis text-wrap opacity-100">
                    {{ trackingResult.cliente }}
                  </v-list-item-subtitle>
                </v-list-item>
              </v-list>
            </v-col>
          </v-row>
        </div>

        <v-divider />

        <!-- Linea de tiempo optimizada para pantallas pequenas -->
        <div class="pa-4 pa-sm-5">
          <div class="text-subtitle-2 text-sm-subtitle-1 font-weight-bold mb-3">
            🧭 Historial de Movimientos
          </div>
          <v-timeline density="compact" side="end" align="start" truncate-line="both">
            <v-timeline-item
              v-for="ev in trackingResult.events"
              :key="ev.id"
              :dot-color="statusColor(ev.estatus)"
              size="small"
            >
              <div class="d-flex flex-column">
                <span class="text-caption text-medium-emphasis">{{ ev.fecha_miami }}</span>
                <strong class="text-body-2">{{ ev.estatus }} &mdash; {{ ev.ubicacion }}</strong>
                <span class="text-caption text-medium-emphasis mt-1">{{ ev.nota }}</span>
              </div>
            </v-timeline-item>
          </v-timeline>
        </div>
      </v-card>
    </v-col>
  </v-row>
</template>

<script setup>
import { inject, onMounted, ref } from 'vue'
import { useRoute } from 'vue-router'
import { apiRequest } from '../api'
import AmlexLogo from '../components/AmlexLogo.vue'
import { statusColor } from '../utils/trackingRules'

const route = useRoute()
const notify = inject('notify')

const trackingQuery = ref('')
const trackingResult = ref(null)
const searching = ref(false)

async function searchTracking() {
  const guia = (trackingQuery.value || '').trim().toUpperCase()
  if (!guia) {
    notify('Ingresa un número de guía', 'warning')
    return
  }
  trackingQuery.value = guia
  searching.value = true
  console.log('[#PASO-12-VUE-TRACKING] Consulta publica de guia:', guia)
  try {
    trackingResult.value = await apiRequest(`/api/tracking/${encodeURIComponent(guia)}`)
  } catch (err) {
    notify(err.message, 'error')
  } finally {
    searching.value = false
  }
}

onMounted(() => {
  if (route.query.guia) {
    trackingQuery.value = String(route.query.guia)
    searchTracking()
  }
})
</script>

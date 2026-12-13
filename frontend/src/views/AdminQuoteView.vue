<template>
  <!-- #PASO-14-VUE-COTIZADOR: Pagina privada (Admin) de cotizador y tarifario LATAM -->
  <v-row>
    <v-col cols="12" md="5">
      <v-card class="google-card">
        <v-card-title>🧮 Cotizador Florida (Miami) &rarr; LATAM</v-card-title>
        <v-divider />
        <v-card-text>
          <v-form @submit.prevent="runQuote">
            <v-select
              v-model="quoteForm.country_code"
              :items="countries"
              item-title="name"
              item-value="code"
              label="País Destino (Solo LATAM)"
              variant="outlined"
              density="compact"
              class="mb-2"
            />
            <v-select
              v-model="quoteForm.tipo_envio"
              :items="[
                { title: 'Aéreo (por libra / peso volumétrico)', value: 'Aereo' },
                { title: 'Marítimo (por pie cúbico ft³)', value: 'Maritimo' },
              ]"
              label="Tipo de Envío"
              variant="outlined"
              density="compact"
              class="mb-2"
            />
            <v-row>
              <v-col cols="6">
                <v-text-field
                  v-model.number="quoteForm.weight_lbs"
                  label="Peso (lb)"
                  type="number"
                  step="0.1"
                  min="0.1"
                  variant="outlined"
                  density="compact"
                />
              </v-col>
              <v-col cols="6">
                <v-text-field
                  v-model.number="quoteForm.declared_value_usd"
                  label="Valor declarado ($)"
                  type="number"
                  step="1"
                  min="0"
                  variant="outlined"
                  density="compact"
                />
              </v-col>
            </v-row>
            <v-row>
              <v-col cols="4">
                <v-text-field
                  v-model.number="quoteForm.length_in"
                  label="Largo (in)"
                  type="number"
                  min="1"
                  variant="outlined"
                  density="compact"
                />
              </v-col>
              <v-col cols="4">
                <v-text-field
                  v-model.number="quoteForm.width_in"
                  label="Ancho (in)"
                  type="number"
                  min="1"
                  variant="outlined"
                  density="compact"
                />
              </v-col>
              <v-col cols="4">
                <v-text-field
                  v-model.number="quoteForm.height_in"
                  label="Alto (in)"
                  type="number"
                  min="1"
                  variant="outlined"
                  density="compact"
                />
              </v-col>
            </v-row>
            <v-switch
              v-model="quoteForm.include_insurance"
              label="Incluir seguro de carga"
              color="primary"
              density="compact"
              hide-details
              class="mb-3"
            />
            <v-btn
              type="submit"
              block
              color="primary"
              class="emoji-btn"
              :loading="calculating"
            >
              <span class="btn-emoji mr-2">🧮</span> Calcular Tarifa
            </v-btn>
          </v-form>

          <v-card v-if="quoteResult" variant="tonal" color="primary" class="mt-4 pa-3">
            <div class="d-flex justify-space-between text-body-2">
              <span>Peso real / Volumétrico:</span>
              <strong>{{ quoteResult.weight_lbs }} lb / {{ quoteResult.volumetric_lbs }} lb</strong>
            </div>
            <div class="d-flex justify-space-between text-body-2">
              <span>Unidades facturables:</span>
              <strong>{{ quoteResult.billable_units }} {{ quoteResult.unit_label }}</strong>
            </div>
            <div class="d-flex justify-space-between text-body-2">
              <span>Flete Internacional:</span>
              <strong>{{ formatUsd(quoteResult.freight_cents) }}</strong>
            </div>
            <div class="d-flex justify-space-between text-body-2">
              <span>Manejo Aduanal:</span>
              <strong>{{ formatUsd(quoteResult.customs_fee_cents) }}</strong>
            </div>
            <div class="d-flex justify-space-between text-body-2">
              <span>Seguro:</span>
              <strong>{{ formatUsd(quoteResult.insurance_cents) }}</strong>
            </div>
            <v-divider class="my-2" />
            <div class="d-flex justify-space-between text-h6 font-weight-bold">
              <span>Total Estimado:</span>
              <span>{{ formatUsd(quoteResult.total_cents) }}</span>
            </div>
            <div class="text-caption mt-1">
              Tiempo estimado ({{ quoteResult.country_name }}): {{ quoteResult.estimated_days }}
            </div>
          </v-card>
        </v-card-text>
      </v-card>
    </v-col>

    <v-col cols="12" md="7">
      <v-card class="google-card">
        <v-card-title>🌎 Tarifario Oficial LATAM (Salida Doral, FL)</v-card-title>
        <v-data-table
          :headers="countryHeaders"
          :items="countries"
          density="compact"
          items-per-page="10"
        >
          <template #item.air_rate_cents_per_lb="{ item }">
            {{ formatUsd(item.air_rate_cents_per_lb) }}/lb
          </template>
          <template #item.sea_rate_cents_per_cuft="{ item }">
            {{ formatUsd(item.sea_rate_cents_per_cuft) }}/ft³
          </template>
          <template #item.customs_fee_cents="{ item }">
            {{ formatUsd(item.customs_fee_cents) }}
          </template>
        </v-data-table>
      </v-card>
    </v-col>
  </v-row>
</template>

<script setup>
import { inject, onMounted, reactive, ref } from 'vue'
import { apiRequest, formatUsd } from '../api'

const notify = inject('notify')
const countries = ref([])
const calculating = ref(false)
const quoteResult = ref(null)

const quoteForm = reactive({
  country_code: 'VE',
  tipo_envio: 'Aereo',
  weight_lbs: 5.0,
  length_in: 12.0,
  width_in: 10.0,
  height_in: 8.0,
  declared_value_usd: 250,
  include_insurance: true,
})

const countryHeaders = [
  { title: 'Código', key: 'code' },
  { title: 'País LATAM', key: 'name' },
  { title: 'Aéreo', key: 'air_rate_cents_per_lb' },
  { title: 'Marítimo', key: 'sea_rate_cents_per_cuft' },
  { title: 'Aduana', key: 'customs_fee_cents' },
  { title: 'Tránsito Aéreo', key: 'estimated_air_days' },
]

async function runQuote() {
  calculating.value = true
  try {
    quoteResult.value = await apiRequest('/api/quote', {
      method: 'POST',
      body: JSON.stringify({
        country_code: quoteForm.country_code,
        tipo_envio: quoteForm.tipo_envio,
        weight_lbs: Number(quoteForm.weight_lbs),
        length_in: Number(quoteForm.length_in),
        width_in: Number(quoteForm.width_in),
        height_in: Number(quoteForm.height_in),
        declared_value_cents: Math.round(Number(quoteForm.declared_value_usd || 0) * 100),
        include_insurance: quoteForm.include_insurance,
      }),
    })
  } catch (err) {
    notify(err.message, 'error')
  } finally {
    calculating.value = false
  }
}

onMounted(async () => {
  try {
    countries.value = await apiRequest('/api/countries')
  } catch (err) {
    notify(err.message, 'error')
  }
})
</script>

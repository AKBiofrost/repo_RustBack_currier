<template>
  <!-- Pagina privada (Admin) de casilleros en Miami, Florida -->
  <div>
    <v-alert type="info" variant="tonal" class="mb-4" border="start">
      <strong>Dirección de Recepción en Florida (USA):</strong>
      8400 NW 25th St, Suite AMLEX, Doral, FL 33122 &bull; Tel: +1 (305) 555-0140
    </v-alert>

    <v-row>
      <v-col cols="12" md="4">
        <v-card class="google-card">
          <v-card-title>📬 Abrir Casillero en Miami</v-card-title>
          <v-divider />
          <v-card-text>
            <v-form @submit.prevent="createLocker">
              <v-text-field
                v-model="lockerForm.full_name"
                label="Nombre completo"
                variant="outlined"
                density="compact"
                class="mb-2"
                required
              />
              <v-text-field
                v-model="lockerForm.dni"
                label="DNI / Cédula"
                variant="outlined"
                density="compact"
                class="mb-2"
                required
              />
              <v-text-field
                v-model="lockerForm.phone"
                label="Celular"
                variant="outlined"
                density="compact"
                class="mb-2"
                required
              />
              <v-text-field
                v-model="lockerForm.email"
                label="Correo electrónico"
                type="email"
                variant="outlined"
                density="compact"
                class="mb-2"
                required
              />
              <v-select
                v-model="lockerForm.destination_country_code"
                :items="countries"
                item-title="name"
                item-value="code"
                label="País Destino LATAM"
                variant="outlined"
                density="compact"
                class="mb-2"
              />
              <v-text-field
                v-model="lockerForm.destination_city"
                label="Ciudad Destino"
                variant="outlined"
                density="compact"
                class="mb-3"
                required
              />
              <v-btn type="submit" block color="primary" class="emoji-btn" :loading="creating">
                <span class="btn-emoji mr-2">📬</span> Crear Casillero
              </v-btn>
            </v-form>
          </v-card-text>
        </v-card>
      </v-col>

      <v-col cols="12" md="8">
        <v-card class="google-card">
          <v-card-title>📋 Casilleros Registrados</v-card-title>
          <v-data-table
            :headers="lockerHeaders"
            :items="lockers"
            no-data-text="Aún no hay casilleros creados"
          />
        </v-card>
      </v-col>
    </v-row>
  </div>
</template>

<script setup>
import { inject, onMounted, reactive, ref } from 'vue'
import { apiRequest } from '../api'

const notify = inject('notify')
const countries = ref([])
const lockers = ref([])
const creating = ref(false)

const lockerForm = reactive({
  full_name: '',
  dni: '',
  phone: '',
  email: '',
  destination_country_code: 'VE',
  destination_city: '',
})

const lockerHeaders = [
  { title: 'Casillero', key: 'locker_code' },
  { title: 'Cliente', key: 'full_name' },
  { title: 'DNI', key: 'dni' },
  { title: 'Celular', key: 'phone' },
  { title: 'País LATAM', key: 'destination_country_code' },
  { title: 'Ciudad', key: 'destination_city' },
]

async function createLocker() {
  creating.value = true
  try {
    const locker = await apiRequest('/api/lockers', {
      method: 'POST',
      body: JSON.stringify(lockerForm),
    })
    notify(`Casillero ${locker.locker_code} creado en Miami`)
    lockerForm.full_name = ''
    lockerForm.dni = ''
    lockerForm.phone = ''
    lockerForm.email = ''
    lockerForm.destination_city = ''
    lockers.value = await apiRequest('/api/lockers')
  } catch (err) {
    notify(err.message, 'error')
  } finally {
    creating.value = false
  }
}

onMounted(async () => {
  try {
    const [c, l] = await Promise.all([apiRequest('/api/countries'), apiRequest('/api/lockers')])
    countries.value = c
    lockers.value = l
  } catch (err) {
    notify(err.message, 'error')
  }
})
</script>

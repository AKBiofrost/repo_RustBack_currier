<template>
  <!-- #PASO-15-AUTH-ADMIN: Login de Administrador para acceder a las paginas ocultas -->
  <v-row justify="center" class="mt-8">
    <v-col cols="12" sm="8" md="5" lg="4">
      <v-card class="google-card pa-4">
        <v-card-title class="text-h5 font-weight-bold text-center">
          🔐 Acceso Administrador
        </v-card-title>
        <v-card-subtitle class="text-center">
          Área privada para gestionar envíos, cotizador, casilleros y facturas PDF
        </v-card-subtitle>

        <v-card-text class="pt-5">
          <v-form @submit.prevent="handleLogin">
            <v-text-field
              v-model="username"
              label="Usuario Administrador"
              placeholder="admin"
              variant="outlined"
              density="comfortable"
              prepend-inner-icon="mdi-account-lock-outline"
              class="mb-3"
              required
            />
            <v-text-field
              v-model="password"
              label="Contraseña"
              type="password"
              variant="outlined"
              density="comfortable"
              prepend-inner-icon="mdi-key-outline"
              class="mb-4"
              required
            />
            <v-btn
              type="submit"
              block
              color="primary"
              size="large"
              class="emoji-btn"
              :loading="loading"
            >
              <span class="btn-emoji mr-2">🔓</span> Iniciar Sesión Admin
            </v-btn>
          </v-form>
        </v-card-text>
      </v-card>
    </v-col>
  </v-row>
</template>

<script setup>
import { inject, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { loginAdmin } from '../stores/auth'

const router = useRouter()
const route = useRoute()
const notify = inject('notify')

const username = ref('')
const password = ref('')
const loading = ref(false)

async function handleLogin() {
  loading.value = true
  try {
    await loginAdmin(username.value, password.value)
    notify('Sesión de administrador iniciada', 'success')
    const redirect = route.query.redirect ? String(route.query.redirect) : '/admin/envios'
    router.replace(redirect)
  } catch (err) {
    notify(err.message, 'error')
  } finally {
    loading.value = false
  }
}
</script>

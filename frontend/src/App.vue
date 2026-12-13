<template>
  <!-- #PASO-16-VUE-ROUTER: Contenedor Mobile-First con logotipo temporal y rutas ocultas bajo Admin -->
  <v-app>
    <v-app-bar color="surface" elevation="0" border="b" class="google-appbar px-1 px-sm-3">
      <div
        class="d-flex align-center ml-2"
        style="cursor: pointer"
        @click="router.push('/')"
      >
        <AmlexLogo :size="32" />
      </div>

      <!-- Enlaces en escritorio (md+); ocultos en movil xs/sm para priorizar limpieza -->
      <div class="d-none d-md-flex align-center ga-1 ml-4">
        <v-btn to="/" variant="text" color="primary" class="emoji-btn">
          <span class="btn-emoji mr-1">🛰️</span> Tracking
        </v-btn>

        <template v-if="isAdminAuthenticated">
          <v-btn to="/admin/envios" variant="text" color="primary" class="emoji-btn">
            <span class="btn-emoji mr-1">📦</span> Envíos
          </v-btn>
          <v-btn to="/admin/cotizador" variant="text" color="primary" class="emoji-btn">
            <span class="btn-emoji mr-1">🧮</span> Cotizador
          </v-btn>
          <v-btn to="/admin/casilleros" variant="text" color="primary" class="emoji-btn">
            <span class="btn-emoji mr-1">📬</span> Casilleros
          </v-btn>
        </template>
      </div>

      <v-spacer />

      <div class="d-flex align-center ga-1 mr-1">
        <!-- Menu movil compacto cuando el administrador esta autenticado -->
        <v-menu v-if="isAdminAuthenticated">
          <template #activator="{ props }">
            <v-btn
              v-bind="props"
              variant="tonal"
              color="primary"
              size="small"
              class="d-flex d-md-none emoji-btn"
            >
              <span class="btn-emoji mr-1">📋</span> Menú
            </v-btn>
          </template>
          <v-list density="compact" rounded="lg">
            <v-list-item to="/" title="🛰️ Tracking Público" />
            <v-list-item to="/admin/envios" title="📦 Envíos LATAM" />
            <v-list-item to="/admin/cotizador" title="🧮 Cotizador" />
            <v-list-item to="/admin/casilleros" title="📬 Casilleros Miami" />
          </v-list>
        </v-menu>

        <v-btn
          v-if="!isAdminAuthenticated"
          to="/admin/login"
          variant="tonal"
          color="primary"
          size="small"
          class="emoji-btn"
        >
          <span class="btn-emoji mr-1">🔐</span>
          <span class="d-none d-sm-inline">Admin</span>
        </v-btn>

        <v-btn
          v-else
          variant="tonal"
          color="error"
          size="small"
          class="emoji-btn"
          @click="handleLogout"
        >
          <span class="btn-emoji mr-sm-1">🚪</span>
          <span class="d-none d-sm-inline">Salir ({{ authState.username }})</span>
        </v-btn>

        <v-btn
          variant="tonal"
          size="small"
          class="emoji-btn"
          :title="isDark ? 'Cambiar a tema blanco Google' : 'Cambiar a tema oscuro'"
          @click="toggleTheme"
        >
          <span class="btn-emoji">{{ isDark ? '☀️' : '🌙' }}</span>
        </v-btn>
      </div>
    </v-app-bar>

    <v-main>
      <v-container class="px-3 px-sm-6 py-4 py-sm-6" style="max-width: 1320px">
        <router-view />
      </v-container>
    </v-main>

    <v-snackbar v-model="snackbar.show" :color="snackbar.color" timeout="4200" location="bottom center">
      {{ snackbar.message }}
    </v-snackbar>
  </v-app>
</template>

<script setup>
import { computed, onMounted, provide, reactive } from 'vue'
import { useRouter } from 'vue-router'
import { useTheme } from 'vuetify'
import AmlexLogo from './components/AmlexLogo.vue'
import { authState, isAdminAuthenticated, logoutAdmin, verifyAdminSession } from './stores/auth'

const router = useRouter()
const theme = useTheme()
const isDark = computed(() => theme.global.current.value.dark)
const toggleTheme = () => {
  theme.global.name.value = isDark.value ? 'light' : 'dark'
}

const snackbar = reactive({
  show: false,
  message: '',
  color: 'success',
})

function notify(message, color = 'success') {
  snackbar.message = message
  snackbar.color = color
  snackbar.show = true
}

provide('notify', notify)

async function handleLogout() {
  await logoutAdmin()
  notify('Sesión de administrador cerrada', 'info')
  router.push('/')
}

onMounted(() => {
  verifyAdminSession()
})
</script>

<style>
/* Estética minimalista Google: fondo blanco, cards elevados con sombra suave y contraste limpio */
.google-appbar {
  backdrop-filter: blur(8px);
}

.google-card {
  border: 1px solid #e8eaed !important;
  border-radius: 16px !important;
  box-shadow:
    0 1px 2px rgba(60, 64, 67, 0.12),
    0 4px 14px rgba(60, 64, 67, 0.08) !important;
  transition: transform 0.18s ease, box-shadow 0.18s ease !important;
}

.google-card:hover {
  box-shadow:
    0 2px 6px rgba(60, 64, 67, 0.16),
    0 8px 24px rgba(60, 64, 67, 0.12) !important;
}

.v-theme--dark .google-card {
  border-color: rgba(148, 163, 184, 0.18) !important;
  box-shadow:
    0 2px 6px rgba(0, 0, 0, 0.35),
    0 8px 20px rgba(0, 0, 0, 0.28) !important;
}

/* Micro-animación de botones con emoji-iconos */
.emoji-btn {
  transition: transform 0.16s cubic-bezier(0.34, 1.56, 0.64, 1), box-shadow 0.16s ease !important;
}

.emoji-btn:hover {
  transform: translateY(-1px);
}

.btn-emoji {
  display: inline-block;
  transition: transform 0.22s cubic-bezier(0.34, 1.56, 0.64, 1);
}

.emoji-btn:hover .btn-emoji {
  transform: scale(1.22) rotate(-6deg);
}

.emoji-btn:active .btn-emoji {
  transform: scale(0.92);
}
</style>

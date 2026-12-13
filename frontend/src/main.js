// #PASO-10-VUE-ARRANQUE: Inicializa Vue 3 + Vuetify 3 + Vue Router con estética minimalista Google.
import '@mdi/font/css/materialdesignicons.css'
import 'vuetify/styles'
import { createApp } from 'vue'
import { createVuetify } from 'vuetify'
import App from './App.vue'
import router from './router'

console.log('[#PASO-10-VUE-ARRANQUE] Iniciando AMLEX Courier UI (Vue Router + Google Minimalista)...')

const vuetify = createVuetify({
  defaults: {
    VCard: {
      rounded: 'xl',
      elevation: 0,
    },
    VBtn: {
      rounded: 'pill',
    },
    VTextField: {
      rounded: 'lg',
    },
    VSelect: {
      rounded: 'lg',
    },
    VCombobox: {
      rounded: 'lg',
    },
  },
  theme: {
    defaultTheme: 'light',
    themes: {
      light: {
        dark: false,
        colors: {
          background: '#FFFFFF',
          surface: '#FFFFFF',
          'surface-variant': '#F8F9FA',
          primary: '#1A73E8',
          secondary: '#5F6368',
          success: '#1E8E3E',
          warning: '#F9AB00',
          error: '#D93025',
          info: '#1A73E8',
        },
      },
      dark: {
        dark: true,
        colors: {
          background: '#111827',
          surface: '#1E293B',
          'surface-variant': '#273549',
          primary: '#60A5FA',
          secondary: '#94A3B8',
          success: '#34D399',
          warning: '#FBBF24',
          error: '#F87171',
          info: '#38BDF8',
        },
      },
    },
  },
})

createApp(App).use(vuetify).use(router).mount('#app')

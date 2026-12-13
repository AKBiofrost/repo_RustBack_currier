// #PASO-16-VUE-ROUTER: Configuracion de rutas publicas y rutas ocultas bajo Administrador.
import { createRouter, createWebHistory } from 'vue-router'
import { verifyAdminSession } from '../stores/auth'
import PublicTrackingView from '../views/PublicTrackingView.vue'
import AdminLoginView from '../views/AdminLoginView.vue'
import AdminShipmentsView from '../views/AdminShipmentsView.vue'
import AdminQuoteView from '../views/AdminQuoteView.vue'
import AdminLockersView from '../views/AdminLockersView.vue'

const routes = [
  // Pagina publica principal
  { path: '/', name: 'public-tracking', component: PublicTrackingView },

  // Acceso de administrador
  { path: '/admin/login', name: 'admin-login', component: AdminLoginView },

  // Paginas ocultas protegidas bajo sesion de administrador
  {
    path: '/admin/envios',
    name: 'admin-shipments',
    component: AdminShipmentsView,
    meta: { requiresAuth: true },
  },
  {
    path: '/admin/cotizador',
    name: 'admin-quote',
    component: AdminQuoteView,
    meta: { requiresAuth: true },
  },
  {
    path: '/admin/casilleros',
    name: 'admin-lockers',
    component: AdminLockersView,
    meta: { requiresAuth: true },
  },

  // Cualquier ruta desconocida vuelve al tracking publico
  { path: '/:pathMatch(.*)*', redirect: '/' },
]

const router = createRouter({
  history: createWebHistory(),
  routes,
})

// Guardia de navegacion: protege todas las rutas con `meta.requiresAuth`
router.beforeEach(async (to) => {
  if (to.meta.requiresAuth) {
    const ok = await verifyAdminSession()
    if (!ok) {
      console.warn('[#PASO-16-VUE-ROUTER] Ruta protegida bloqueada; redirigiendo a /admin/login')
      return { path: '/admin/login', query: { redirect: to.fullPath } }
    }
  }

  if (to.path === '/admin/login') {
    const ok = await verifyAdminSession()
    if (ok) {
      return '/admin/envios'
    }
  }
})

export default router

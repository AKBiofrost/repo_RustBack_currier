// #PASO-15-AUTH-ADMIN: Estado reactivo de sesion de Administrador en Vue.
import { computed, reactive } from 'vue'
import { apiRequest } from '../api'

const STORAGE_TOKEN_KEY = 'amlex_admin_token'
const STORAGE_USER_KEY = 'amlex_admin_user'

export const authState = reactive({
  token: localStorage.getItem(STORAGE_TOKEN_KEY) || '',
  username: localStorage.getItem(STORAGE_USER_KEY) || '',
  verified: false,
})

export const isAdminAuthenticated = computed(() => Boolean(authState.token))

export function setAdminSession(token, username) {
  authState.token = token
  authState.username = username
  authState.verified = true
  localStorage.setItem(STORAGE_TOKEN_KEY, token)
  localStorage.setItem(STORAGE_USER_KEY, username)
  console.log('[#PASO-15-AUTH-ADMIN] Sesion admin guardada para:', username)
}

export function clearAdminSession() {
  authState.token = ''
  authState.username = ''
  authState.verified = false
  localStorage.removeItem(STORAGE_TOKEN_KEY)
  localStorage.removeItem(STORAGE_USER_KEY)
  console.log('[#PASO-15-AUTH-ADMIN] Sesion admin cerrada')
}

export async function loginAdmin(username, password) {
  const res = await apiRequest('/api/admin/login', {
    method: 'POST',
    body: JSON.stringify({ username, password }),
  })
  setAdminSession(res.token, res.username)
  return res
}

export async function verifyAdminSession() {
  if (!authState.token) return false
  if (authState.verified) return true
  try {
    const me = await apiRequest('/api/admin/me')
    authState.username = me.username
    authState.verified = true
    return true
  } catch {
    clearAdminSession()
    return false
  }
}

export async function logoutAdmin() {
  try {
    if (authState.token) {
      await apiRequest('/api/admin/logout', { method: 'POST' })
    }
  } catch {
    // ignoramos error de red al cerrar sesion
  } finally {
    clearAdminSession()
  }
}

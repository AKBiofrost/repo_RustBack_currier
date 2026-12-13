// #PASO-11-VUE-API: Cliente HTTP con soporte de token Bearer para rutas de Administrador.
const STORAGE_TOKEN_KEY = 'amlex_admin_token'

function authHeaders() {
  const token = localStorage.getItem(STORAGE_TOKEN_KEY)
  return token ? { Authorization: `Bearer ${token}` } : {}
}

export async function apiRequest(path, options = {}) {
  const method = options.method || 'GET'
  console.log(`[#PASO-11-VUE-API] -> ${method} ${path}`)

  const res = await fetch(path, {
    headers: {
      'Content-Type': 'application/json',
      ...authHeaders(),
      ...(options.headers || {}),
    },
    ...options,
  })

  const text = await res.text()
  let data = null
  try {
    data = text ? JSON.parse(text) : null
  } catch {
    data = text
  }

  if (!res.ok) {
    if (res.status === 401) {
      localStorage.removeItem(STORAGE_TOKEN_KEY)
      localStorage.removeItem('amlex_admin_user')
    }
    console.warn(`[#PASO-11-VUE-API] <- ERROR ${res.status} en ${method} ${path}:`, data)
    throw new Error(data?.error || `Error HTTP ${res.status}`)
  }

  console.log(`[#PASO-11-VUE-API] <- OK ${res.status} en ${method} ${path}`)
  return data
}

// Descarga el PDF protegido enviando `Authorization: Bearer <token>` vía fetch + Blob.
export async function downloadProtectedPdf(shipmentId, filename = 'factura-amlex.pdf') {
  console.log(`[#PASO-11-VUE-API] -> GET /api/shipments/${shipmentId}/invoice/pdf (Blob)`)
  const res = await fetch(`/api/shipments/${shipmentId}/invoice/pdf`, {
    headers: { ...authHeaders() },
  })
  if (!res.ok) {
    throw new Error(`No se pudo descargar el PDF (HTTP ${res.status})`)
  }
  const blob = await res.blob()
  const url = URL.createObjectURL(blob)
  const link = document.createElement('a')
  link.href = url
  link.download = filename
  document.body.appendChild(link)
  link.click()
  link.remove()
  setTimeout(() => URL.revokeObjectURL(url), 5000)
}

export function formatUsd(cents) {
  const value = (Number(cents || 0) / 100).toFixed(2)
  return `$${value} USD`
}

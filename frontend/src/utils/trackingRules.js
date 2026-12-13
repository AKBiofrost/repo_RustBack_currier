// #PASO-12-VUE-TRACKING: Reglas compartidas de ubicacion y colores por estatus.

export function limpiarTexto(valor) {
  return valor !== undefined && valor !== null ? String(valor).trim() : ''
}

export function esEstatusEnTransito(estatus) {
  const limpio = limpiarTexto(estatus)
    .toLowerCase()
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
  return limpio === 'en transito'
}

export function obtenerUbicacionTransitoPorTipo(tipoEnvio) {
  const tipoLimpio = limpiarTexto(tipoEnvio)
    .toLowerCase()
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
  return tipoLimpio === 'aereo' ? 'EN EL AVION' : 'EN EL BUQUE'
}

export function isAutoUbicacion(estatus) {
  return esEstatusEnTransito(estatus) || limpiarTexto(estatus) === 'Entregado'
}

export function resolverUbicacionPorReglas(
  estatus,
  tipoEnvio,
  ubicacionDestino,
  ubicacionIngresada,
  filaExistente
) {
  const destinoUpper = (limpiarTexto(ubicacionDestino) || 'PAIS DE DESTINO').toUpperCase()
  const ubicacionFinal = limpiarTexto(ubicacionIngresada).toUpperCase()

  if (filaExistente) {
    const estatusAnterior = limpiarTexto(filaExistente[2]).toLowerCase()
    const ubicacionAnterior = limpiarTexto(filaExistente[3])
    if (estatusAnterior === 'entregado') {
      return ubicacionAnterior || `ENTREGADO EN ${destinoUpper}`
    }
  }

  if (esEstatusEnTransito(estatus)) {
    return obtenerUbicacionTransitoPorTipo(tipoEnvio)
  }

  switch (estatus) {
    case 'Entregado':
      return `ENTREGADO EN ${destinoUpper}`
    case 'En almacén':
      return ubicacionFinal || 'ALMACEN EN FLORIDA'
    case 'Proceso de aduana':
      return ubicacionFinal || `ADUANA EN ${destinoUpper}`
    case 'Retenido':
      return ubicacionFinal || 'RETENIDO EN ADUANA FLORIDA'
    case 'Listo para entrega':
      return ubicacionFinal || `CENTRO DE ENTREGA EN ${destinoUpper}`
    default:
      return ubicacionFinal
  }
}

export function obtenerSugerenciasUbicacion(estatus, tipoEnvio, ubicacionDestino, filaExistente) {
  const destinoUpper = (limpiarTexto(ubicacionDestino) || 'PAIS DE DESTINO').toUpperCase()
  if (filaExistente && limpiarTexto(filaExistente[2]).toLowerCase() === 'entregado') {
    return [limpiarTexto(filaExistente[3]) || `ENTREGADO EN ${destinoUpper}`]
  }
  if (esEstatusEnTransito(estatus)) {
    return [obtenerUbicacionTransitoPorTipo(tipoEnvio)]
  }
  switch (estatus) {
    case 'Entregado':
      return [`ENTREGADO EN ${destinoUpper}`]
    case 'En almacén':
      return ['ALMACEN EN FLORIDA', 'BODEGA DORAL, MIAMI FL', 'RECEPCION MIAMI FL']
    case 'Proceso de aduana':
      return [`ADUANA EN ${destinoUpper}`, 'ADUANA PRINCIPAL MIAMI FL', `INSPECCION ADUANAL ${destinoUpper}`]
    case 'Retenido':
      return ['RETENIDO EN ADUANA FLORIDA', `RETENIDO EN ADUANA ${destinoUpper}`, 'REVISION DOCUMENTAL MIAMI']
    case 'Listo para entrega':
      return [`CENTRO DE ENTREGA EN ${destinoUpper}`, `AGENCIA LOCAL ${destinoUpper}`, `LISTO PARA RETIRO EN ${destinoUpper}`]
    default:
      return []
  }
}

export function statusColor(status) {
  switch (status) {
    case 'Entregado':
      return 'success'
    case 'En tránsito':
      return 'info'
    case 'Proceso de aduana':
      return 'warning'
    case 'Listo para entrega':
      return 'primary'
    case 'Retenido':
      return 'error'
    default:
      return 'secondary'
  }
}

<template>
  <!-- Logotipo vectorial gratuito (SVG inline, nítido en pantallas móviles Retina y sin dependencias externas) -->
  <div class="d-inline-flex align-center ga-2 select-none">
    <svg
      :width="size"
      :height="size"
      viewBox="0 0 64 64"
      fill="none"
      xmlns="http://www.w3.org/2000/svg"
      aria-label="AMLEX Courier Logo"
    >
      <defs>
        <linearGradient id="amlexGrad" x1="8" y1="8" x2="56" y2="56" gradientUnits="userSpaceOnUse">
          <stop offset="0%" stop-color="#1A73E8" />
          <stop offset="100%" stop-color="#0D47A1" />
        </linearGradient>
      </defs>
      <rect x="4" y="4" width="56" height="56" rx="16" fill="url(#amlexGrad)" />
      <!-- Caja de paqueteria minimalista -->
      <path
        d="M20 28L32 22L44 28V42L32 48L20 42V28Z"
        fill="#FFFFFF"
        fill-opacity="0.18"
        stroke="#FFFFFF"
        stroke-width="2.2"
        stroke-linejoin="round"
      />
      <path d="M32 22V48M20 28L32 34L44 28" stroke="#FFFFFF" stroke-width="2.2" stroke-linejoin="round" />
      <!-- Avion / ruta rapida USA -> LATAM -->
      <path
        d="M17 20L47 14L35 27L31 23L17 20Z"
        fill="#F9AB00"
        stroke="#FFFFFF"
        stroke-width="1.4"
        stroke-linejoin="round"
      />
    </svg>
    <div v-if="showWordmark" class="d-flex flex-column leading-tight">
      <span class="font-weight-bold text-high-emphasis" style="letter-spacing: -0.3px; line-height: 1.1">
        AMLEX
      </span>
      <span class="text-caption text-medium-emphasis" style="font-size: 0.68rem; line-height: 1.1">
        USA &rarr; LATAM
      </span>
    </div>
  </div>
</template>

<script setup>
defineProps({
  size: {
    type: [Number, String],
    default: 36,
  },
  showWordmark: {
    type: Boolean,
    default: true,
  },
})
</script>

<script setup>
import { computed } from 'vue'
import { MAX_FLUX, fluxLimit, fluxStats } from '../utils/fitting.js'
import { fluxBuildUp } from '../utils/flux.js'
import FluxInput from './FluxInput.vue'

// Sets a fitting's capacitors and vents, and shows what they do.
const props = defineProps({ ship: { type: Object, required: true } })
const fit = defineModel({ type: Object, required: true })

const flux = computed(() => fluxStats(props.ship, fit.value))
const buildUp = computed(() => fluxBuildUp(props.ship, fit.value))
const perSecond = (n) => `${Math.round(n).toLocaleString()} / sec`
const signed = (n) => `${Math.round(n) > 0 ? '+' : ''}${perSecond(n)}`.replace('-', '−')
const timeToFull = computed(() => {
  const seconds = buildUp.value.secondsToFull
  return seconds == null
    ? 'Never'
    : `${seconds < 10 ? seconds.toFixed(1) : Math.round(seconds).toLocaleString()} sec`
})
const maxFlux = computed(() => MAX_FLUX[props.ship.size])
</script>

<template>
  <section aria-label="Flux">
    <h2 class="text-title-medium mb-2">Flux</h2>
    <FluxInput
      v-for="[key, name] in [
        ['capacitors', 'Capacitors'],
        ['vents', 'Vents'],
      ]"
      :key="`${ship.id} ${key}`"
      v-model="fit[key]"
      :label="name"
      :max="maxFlux"
      :limit="fluxLimit(ship, fit, key)"
    />
    <dl>
      <div class="between">
        <dt class="muted">Flux Capacity</dt>
        <dd class="num">{{ flux.capacity.toLocaleString() }}</dd>
      </div>
      <div class="between">
        <dt class="muted">Flux Dissipation</dt>
        <dd class="num">{{ perSecond(flux.dissipation) }}</dd>
      </div>
    </dl>

    <h3 class="text-title-small mt-4">
      {{ buildUp.shields ? 'Shields Up, All Weapons Firing' : 'All Weapons Firing' }}
    </h3>
    <dl class="firing">
      <div
        v-if="buildUp.shields"
        class="between"
      >
        <dt class="muted">Flux from Shields</dt>
        <dd class="num">{{ perSecond(buildUp.shields) }}</dd>
      </div>
      <div class="between">
        <dt class="muted">Flux from Weapons</dt>
        <dd class="num">{{ perSecond(buildUp.weapons) }}</dd>
      </div>
      <div class="between total">
        <dt>Flux Build-Up</dt>
        <dd
          class="num"
          :class="{ rising: buildUp.net > 0 }"
        >
          {{ signed(buildUp.net) }}
        </dd>
      </div>
      <div
        v-if="Math.round(buildUp.net) !== Math.round(buildUp.sustainedNet)"
        class="between"
      >
        <dt class="muted">After Charges Run Out</dt>
        <dd class="num">{{ signed(buildUp.sustainedNet) }}</dd>
      </div>
      <div class="between">
        <dt class="muted">Time to Full Flux</dt>
        <dd class="num">{{ timeToFull }}</dd>
      </div>
    </dl>
    <p class="muted text-body-small mt-1">
      Averages after dissipation, before any effects from hullmods{{
        buildUp.shields ? ' or damage to the shields' : ''
      }}.
    </p>
  </section>
</template>

<style scoped>
.between {
  display: flex;
  justify-content: space-between;
  gap: 12px;
}
dl {
  margin: 10px 0 0;
}
dd {
  margin: 0;
}
.firing {
  margin-top: 4px;
}
.total {
  font-weight: 500;
}
.rising {
  color: rgb(var(--v-theme-secondary));
}
</style>

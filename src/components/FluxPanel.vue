<script setup>
import { computed } from 'vue'
import { MAX_FLUX, fluxLimit } from '../utils/fitting.js'
import FluxInput from './FluxInput.vue'

// Sets a fitting's capacitors and vents. The totals aren't worked out, because many hullmods change
// them in the game's own code.
const props = defineProps({ ship: { type: Object, required: true } })
const fit = defineModel({ type: Object, required: true })

const maxFlux = computed(() => MAX_FLUX[props.ship.size])
const number = (n) => n?.toLocaleString() ?? '–'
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
        <dt class="muted">Base Flux Capacity</dt>
        <dd class="num">{{ number(ship.stats.fluxCapacity) }}</dd>
      </div>
      <div class="between">
        <dt class="muted">Base Flux Dissipation</dt>
        <dd class="num">{{ number(ship.stats.fluxDissipation) }} / sec</dd>
      </div>
    </dl>
    <p class="muted text-body-small mt-1">Before capacitors, vents and hullmods.</p>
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
</style>

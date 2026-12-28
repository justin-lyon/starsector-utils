<script setup>
import { computed, watch } from 'vue'
import { openBays, wingById, wings } from '../utils/fitting.js'
import FittingSlot from './FittingSlot.vue'

const props = defineProps({
  ship: { type: Object, required: true },
  showHidden: Boolean,
})
const fit = defineModel({ type: Object, required: true })

const wingInfo = (id) => ({ kind: 'wing', id, ship: props.ship, fit: fit.value })

const bays = computed(() => openBays(props.ship, fit.value))
// Losing a bay, such as by removing Converted Hangar, takes its fighters with it.
watch(bays, (count) => {
  if (fit.value.wings.length > count) fit.value.wings.length = count
})
const wingChoices = computed(() =>
  wings
    .filter(
      (w) => !w.builtInOnly && (props.showHidden || !w.hidden || fit.value.wings.includes(w.id)),
    )
    .map((w) => ({
      value: w.id,
      title: w.name,
      subtitle: [w.role, w.craft && `${w.craft} craft`].filter(Boolean).join(' · '),
      cost: w.stats.ordnancePoints ?? 0,
      layers: [w.sprite],
    })),
)
const setWing = (i, id) => {
  const next = Array.from({ length: bays.value }, (_, n) => fit.value.wings[n] ?? null)
  next[i] = id
  fit.value.wings = next
}
</script>

<template>
  <section
    v-if="bays || ship.wings.length"
    aria-label="Fighters"
  >
    <h2 class="text-title-large mb-3">Fighters</h2>
    <FittingSlot
      v-for="i in bays"
      :key="i"
      :model-value="fit.wings[i - 1] ?? null"
      :number="i"
      :label="`Bay ${i}`"
      :items="wingChoices"
      :info="wingInfo"
      :layers="[wingById.get(fit.wings[i - 1])?.sprite]"
      :cost="wingById.get(fit.wings[i - 1])?.stats.ordnancePoints"
      @update:model-value="(id) => setWing(i - 1, id)"
    >
      Fighter Bay
    </FittingSlot>
    <p
      v-if="ship.wings.length"
      class="muted text-body-medium mt-3"
    >
      Built into the ship: {{ ship.wings.map((w) => w.name).join(', ') }}.
    </p>
  </section>
</template>

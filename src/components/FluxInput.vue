<script setup>
import { nextTick, ref, watch } from 'vue'

// Sets capacitors or vents, with a slider and a box to type in.
const props = defineProps({
  label: { type: String, required: true },
  // The most this size of ship can hold.
  max: { type: Number, required: true },
  // The most it can have right now, with the ordnance points left.
  limit: { type: Number, required: true },
})
const value = defineModel({ type: Number, required: true })

// What's in the box, which can be empty while a new number is typed.
const typed = ref(value.value)
watch(value, (n) => Number(typed.value) !== n && (typed.value = n))

async function set(n) {
  const wanted = Math.max(0, Math.round(Number(n)) || 0)
  value.value = Math.min(props.limit, wanted)
  if (wanted === value.value && Number(n) === wanted) return
  // Let the box take what was typed first, so that it notices being changed back.
  await nextTick()
  typed.value = value.value
}
function type(text) {
  typed.value = text
  if (text === '' || text == null) value.value = 0
  else set(text)
}
</script>

<template>
  <div class="flux">
    <v-slider
      :model-value="value"
      :label="label"
      :max="max"
      step="1"
      color="primary"
      density="compact"
      hide-details
      @update:model-value="set"
    />
    <v-text-field
      :model-value="typed"
      type="number"
      min="0"
      :max="limit"
      density="compact"
      :aria-label="`${label}, 0 to ${limit}`"
      @update:model-value="type"
      @blur="typed = value"
    />
  </div>
</template>

<style scoped>
.flux {
  display: grid;
  grid-template-columns: 1fr 84px;
  gap: 14px;
  align-items: center;
  margin-bottom: 8px;
}
.flux :deep(.v-label) {
  min-width: 84px;
}
</style>

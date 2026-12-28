<script setup>
import { ref, watch } from 'vue'
import { MAX_COUNT } from '../composables/useFleets.js'

// How many ships in a fleet use a fitting.
const props = defineProps({
  name: { type: String, required: true },
  count: { type: Number, required: true },
})
const emit = defineEmits(['change'])

// What's in the box, which can be empty while a new number is typed. Left empty, it goes back to the count.
const typed = ref(props.count)
const reset = () => (typed.value = props.count)
watch(() => props.count, reset)
watch(typed, (n) => n && n !== props.count && emit('change', n))
</script>

<template>
  <v-number-input
    v-model="typed"
    :min="1"
    :max="MAX_COUNT"
    control-variant="split"
    variant="outlined"
    density="compact"
    color="primary"
    hide-details
    :aria-label="`Number of ${name}`"
    class="count num"
    @blur="typed || reset()"
  />
</template>

<style scoped>
.count {
  flex: none;
  width: 132px;
}
.count :deep(input) {
  text-align: center;
  padding-inline: 4px;
}
</style>

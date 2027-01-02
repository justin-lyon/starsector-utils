<script setup>
import { nextTick } from 'vue'
import { mdiDrag } from '@mdi/js'

// The handle on a card that useSortable can move. Emits `move` with -1 or 1 when an arrow key is pressed.
defineProps({ name: { type: String, required: true } })
const emit = defineEmits(['move'])

const STEPS = { ArrowLeft: -1, ArrowUp: -1, ArrowRight: 1, ArrowDown: 1 }
async function onKey(event) {
  const step = STEPS[event.key]
  if (!step) return
  event.preventDefault()
  const handle = event.currentTarget
  emit('move', step)
  // Moving the card takes the focus off its handle.
  await nextTick()
  handle.focus()
}
</script>

<template>
  <v-btn
    class="drag-handle"
    :icon="mdiDrag"
    variant="text"
    size="small"
    title="Drag to reorder, or use the arrow keys"
    :aria-label="`Move ${name}. Use the arrow keys.`"
    @keydown="onKey"
  />
</template>

<script setup>
import { computed } from 'vue'

// A short message at the bottom of the window: { text, action, run }. `action` is an optional button, such as Undo.
const notice = defineModel({ type: Object })
const open = computed({
  get: () => Boolean(notice.value),
  set: (now) => now || (notice.value = null),
})
function act() {
  const { run } = notice.value
  notice.value = null
  run()
}
</script>

<template>
  <v-snackbar
    v-model="open"
    :timeout="notice?.action ? 10000 : 6000"
    color="surface-variant"
    rounded="lg"
  >
    {{ notice?.text }}
    <template
      v-if="notice?.action"
      #actions
    >
      <v-btn
        variant="text"
        color="primary"
        @click="act"
        >{{ notice.action }}</v-btn
      >
    </template>
  </v-snackbar>
</template>

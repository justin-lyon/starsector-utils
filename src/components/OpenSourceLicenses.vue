<script setup>
import { ref } from 'vue'

// The licenses of the libraries the app is built with, from scripts/licenses.js.
const open = ref(false)
const text = ref('')

async function show() {
  open.value = true
  if (text.value) return
  const reply = await fetch('/licenses.txt').catch(() => null)
  // Without the file, the app's own page comes back instead.
  const found = reply?.ok && !reply.headers.get('content-type')?.includes('html')
  text.value = found ? await reply.text() : 'These are only added when the app is built.'
}
</script>

<template>
  <div>
    <v-btn
      variant="tonal"
      color="primary"
      @click="show"
      >View Licenses</v-btn
    >
    <v-dialog
      v-model="open"
      max-width="860"
      scrollable
    >
      <v-card
        rounded="xl"
        class="pa-2"
      >
        <v-card-title>Open-Source Licenses</v-card-title>
        <v-card-text tabindex="0">
          <pre class="text-body-small">{{ text }}</pre>
        </v-card-text>
        <v-card-actions>
          <v-spacer />
          <v-btn
            variant="tonal"
            color="primary"
            @click="open = false"
            >Close</v-btn
          >
        </v-card-actions>
      </v-card>
    </v-dialog>
  </div>
</template>

<style scoped>
pre {
  white-space: pre-wrap;
  overflow-wrap: anywhere;
  user-select: text;
}
</style>

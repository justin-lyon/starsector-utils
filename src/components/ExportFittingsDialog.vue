<script setup>
import { computed, ref, watch } from 'vue'
import { mdiCheck, mdiContentCopy } from '@mdi/js'
import { encodeFittings } from '../utils/fittingCode.js'

// `fittings` is a list of { name, shipId, fit }.
const props = defineProps({ fittings: { type: Array, default: () => [] } })
const open = defineModel({ type: Boolean })

const code = computed(() => (open.value ? encodeFittings(props.fittings) : ''))
const copied = ref(false)
const failed = ref(false)
const area = ref(null)
watch(open, () => (copied.value = failed.value = false))

async function copy() {
  try {
    await navigator.clipboard.writeText(code.value)
    copied.value = true
  } catch {
    failed.value = true
    area.value?.$el.querySelector('textarea').select()
  }
}
</script>

<template>
  <v-dialog
    v-model="open"
    max-width="560"
  >
    <v-card
      rounded="xl"
      class="pa-2"
    >
      <v-card-title
        >Export
        {{
          fittings.length === 1 ? fittings[0].name || 'Fitting' : `${fittings.length} Fittings`
        }}</v-card-title
      >
      <v-card-text>
        <p class="muted mb-4">
          Anyone can paste this string into Import Fittings to get
          {{ fittings.length === 1 ? 'this fitting' : 'these fittings' }}.
        </p>
        <v-textarea
          ref="area"
          :model-value="code"
          label="Fitting String"
          variant="outlined"
          color="primary"
          readonly
          rows="5"
          no-resize
          hide-details
          class="code"
          @focus="$event.target.select()"
        />
        <p
          v-if="failed"
          class="mt-3"
          role="status"
        >
          That didn’t copy. The string is selected, so you can copy it from here.
        </p>
      </v-card-text>
      <v-card-actions>
        <v-spacer />
        <v-btn
          variant="text"
          @click="open = false"
          >Close</v-btn
        >
        <v-btn
          variant="tonal"
          color="primary"
          :prepend-icon="copied ? mdiCheck : mdiContentCopy"
          @click="copy"
          >{{ copied ? 'Copied' : 'Copy' }}</v-btn
        >
      </v-card-actions>
    </v-card>
  </v-dialog>
</template>

<style scoped>
.code :deep(textarea) {
  font-family: ui-monospace, Consolas, monospace;
  font-size: 0.8125rem;
  word-break: break-all;
}
</style>

<script setup>
import { computed, ref, watch } from 'vue'
import { mdiCheck, mdiContentCopy } from '@mdi/js'
import { encodeFittings, encodeFleet } from '../utils/fittingCode.js'

// `fittings` is a list of { name, shipId, fit }. To export a fleet, `fleet` is its { name, description }
// and each fitting has a `count` too.
const props = defineProps({
  fittings: { type: Array, default: () => [] },
  fleet: { type: Object, default: null },
})
const open = defineModel({ type: Boolean })

const code = computed(() => {
  if (!open.value) return ''
  const { fleet, fittings } = props
  return fleet ? encodeFleet({ ...fleet, fittings }) : encodeFittings(fittings)
})
const title = computed(() => {
  if (props.fleet) return props.fleet.name
  const [first, ...more] = props.fittings
  return more.length ? `${more.length + 1} Fittings` : first?.name || 'Fitting'
})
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
      <v-card-title>Export {{ title }}</v-card-title>
      <v-card-text>
        <p class="muted mb-4">
          Anyone can paste this string into Import to get
          {{
            fleet
              ? 'this fleet and its fittings'
              : fittings.length === 1
                ? 'this fitting'
                : 'these fittings'
          }}.
        </p>
        <v-textarea
          ref="area"
          :model-value="code"
          :label="fleet ? 'Fleet String' : 'Fitting String'"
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

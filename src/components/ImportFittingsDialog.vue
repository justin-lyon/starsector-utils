<script setup>
import { ref, watch } from 'vue'
import { useSavedFittingsStore } from '../stores/savedFittings.js'
import { decodeFittings } from '../utils/fittingCode.js'

// Emits `imported` with { added, existing, message }.
const emit = defineEmits(['imported'])
const open = defineModel({ type: Boolean })

const savedFittings = useSavedFittingsStore()
const code = ref('')
const error = ref('')
watch(open, (now) => now && (code.value = error.value = ''))

const count = (n, one) => `${n} ${one}${n === 1 ? '' : 's'}`

async function submit() {
  try {
    const { fittings, unknownShips, overBudget, leftOut } = decodeFittings(code.value ?? '')
    if (!fittings.length)
      throw new Error(
        overBudget
          ? 'There’s nothing to import, because it’s over budget on ordnance points.'
          : unknownShips
            ? 'These fittings are for ships that aren’t in your game data.'
            : 'There are no fittings in this string.',
      )
    const { added, existing } = await savedFittings.addAll(fittings)
    const message = [
      added.length === 1
        ? `Imported “${added[0].name}”.`
        : added.length
          ? `Imported ${added.length} fittings.`
          : '',
      existing.length === 1
        ? `You already have “${existing[0].name}”.`
        : existing.length
          ? `You already have ${existing.length} of them.`
          : '',
      leftOut
        ? `Left out ${count(leftOut, 'item')} that your game data doesn’t have or that don’t fit.`
        : '',
      overBudget ? `Skipped ${count(overBudget, 'fitting')} over budget.` : '',
      unknownShips ? `Skipped ${count(unknownShips, 'fitting')} for unknown ships.` : '',
    ]
    emit('imported', { added, existing, message: message.filter(Boolean).join(' ') })
    open.value = false
  } catch (err) {
    error.value = err.message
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
      <form @submit.prevent="submit">
        <v-card-title>Import Fittings</v-card-title>
        <v-card-text>
          <p class="muted mb-4">
            Paste an exported string. It can hold one fitting or many, and they’re added to your
            saved fittings.
          </p>
          <v-textarea
            v-model="code"
            label="Fitting String"
            placeholder="SSU1."
            variant="outlined"
            color="primary"
            rows="5"
            no-resize
            autofocus
            spellcheck="false"
            :error-messages="error"
            class="code"
            @update:model-value="error = ''"
          />
        </v-card-text>
        <v-card-actions>
          <v-spacer />
          <v-btn
            variant="text"
            @click="open = false"
            >Cancel</v-btn
          >
          <v-btn
            type="submit"
            variant="tonal"
            color="primary"
            >Import</v-btn
          >
        </v-card-actions>
      </form>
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

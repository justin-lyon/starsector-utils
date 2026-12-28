<script setup>
import { ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { useFleetsStore } from '../stores/fleets.js'
import { useSavedFittingsStore } from '../stores/savedFittings.js'
import { decodeString } from '../utils/fittingCode.js'
import { savedPath, ships } from '../utils/ships.js'

// Takes a string with fittings or a whole fleet. Emits `imported` with { fleet, notice }, where
// `fleet` is null for fittings, and `notice` is for NoticeBar.
const emit = defineEmits(['imported'])
const open = defineModel({ type: Boolean })

const router = useRouter()
const fleets = useFleetsStore()
const savedFittings = useSavedFittingsStore()
const code = ref('')
const error = ref('')
watch(open, (now) => now && (code.value = error.value = ''))

const count = (n, one) => `${n} ${one}${n === 1 ? '' : 's'}`

function fittingsText(added, existing) {
  const [first] = added
  const [known] = existing
  return [
    added.length === 1 ? `Imported “${first.name}”.` : '',
    added.length > 1 ? `Imported ${added.length} fittings.` : '',
    existing.length === 1 ? `You already have “${known.name}”.` : '',
    existing.length > 1 ? `You already have ${existing.length} of them.` : '',
  ]
}

async function submit() {
  try {
    const string = decodeString(code.value ?? '')
    const { fittings, unknownShips, overBudget, leftOut } = string
    if (!fittings.length)
      throw new Error(
        overBudget
          ? 'There’s nothing to import, because it’s over budget on ordnance points.'
          : unknownShips
            ? 'These fittings are for ships that aren’t in your game data.'
            : 'There are no fittings in this string.',
      )
    const { added, existing, entries } = await savedFittings.addAll(fittings)
    const skipped = [
      leftOut
        ? `Left out ${count(leftOut, 'item')} that your game data doesn’t have or that don’t fit.`
        : '',
      overBudget ? `Skipped ${count(overBudget, 'fitting')} over budget.` : '',
      unknownShips ? `Skipped ${count(unknownShips, 'fitting')} for unknown ships.` : '',
    ]
    const say = (parts) => [...parts, ...skipped].filter(Boolean).join(' ')

    if (string.fleet) {
      const { fleet, added: isNew } = await fleets.addImported({
        ...string.fleet,
        fittings: entries.map(({ id }, i) => ({ id, count: fittings[i].count })),
      })
      const text = say([
        isNew
          ? `Imported the fleet “${fleet.name}”.`
          : `You already have the fleet “${fleet.name}”.`,
        added.length ? `Saved ${count(added.length, 'new fitting')}.` : '',
      ])
      const run = () => router.push(`/fleets/${fleet.id}`)
      emit('imported', { fleet, notice: { text, action: 'View Fleet', run } })
    } else {
      const [one, ...more] = [...added, ...existing]
      const path = more.length
        ? '/fittings'
        : savedPath(
            ships.find((s) => s.id === one.shipId),
            one.id,
          )
      const text = say(fittingsText(added, existing))
      const action = more.length ? 'View Fittings' : 'Open'
      emit('imported', { fleet: null, notice: { text, action, run: () => router.push(path) } })
    }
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
        <v-card-title>Import</v-card-title>
        <v-card-text>
          <p class="muted mb-4">
            Paste an exported string. It can hold a fitting, several of them, or a whole fleet. Any
            fittings are added to your saved ones.
          </p>
          <v-textarea
            v-model="code"
            label="Exported String"
            placeholder="SSU1. or SSF1."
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

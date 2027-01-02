<script setup>
import { computed, ref, watch } from 'vue'
import { MAX_COUNT, useFleetsStore } from '../stores/fleets.js'
import FleetFields from './FleetFields.vue'

// Adds a saved fitting to a fleet, which can be a new one. Emits `added` with { fleet, message }.
const props = defineProps({ fitting: { type: Object, default: undefined } })
const emit = defineEmits(['added'])
const open = defineModel({ type: Boolean })

const NEW = 'new'
const fleets = useFleetsStore()
const choice = ref(null)
const fields = ref({ name: '', description: '' })
const error = ref('')

const choices = computed(() => [
  { title: 'New Fleet', value: NEW },
  ...fleets.list
    .toSorted((a, b) => a.name.localeCompare(b.name))
    .map((f) => {
      const count = f.fittings.find((x) => x.id === props.fitting?.id)?.count
      return {
        title: f.name,
        value: f.id,
        props: {
          disabled: count >= MAX_COUNT,
          subtitle: count ? `Already has ${count}` : undefined,
        },
      }
    }),
])
watch(open, (now) => {
  if (!now) return
  choice.value = fleets.list.length ? null : NEW
  fields.value = { name: '', description: '' }
  error.value = ''
})
watch([choice, () => fields.value.name], () => (error.value = ''))

async function submit() {
  if (!choice.value) return (error.value = 'Choose a fleet.')
  try {
    const { id } = props.fitting
    const fleet =
      choice.value === NEW
        ? await fleets.save(fields.value, [{ id, count: 1 }])
        : await fleets.addFitting(choice.value, id)
    const { count } = fleet.fittings.find((f) => f.id === id)
    open.value = false
    emit('added', {
      fleet,
      message:
        count > 1
          ? `${fleet.name} now has ${count} of “${props.fitting.name}”.`
          : `Added “${props.fitting.name}” to ${fleet.name}.`,
    })
  } catch (err) {
    error.value = err.message
  }
}
</script>

<template>
  <v-dialog
    v-model="open"
    max-width="520"
  >
    <v-card
      rounded="xl"
      class="pa-2"
    >
      <form @submit.prevent="submit">
        <v-card-title>Add to Fleet</v-card-title>
        <v-card-text>
          <p class="muted mb-4">Choose a fleet for “{{ fitting?.name }}”.</p>
          <v-select
            v-model="choice"
            label="Fleet"
            :items="choices"
            :error-messages="choice === NEW ? '' : error"
          />
          <FleetFields
            v-if="choice === NEW"
            v-model="fields"
            class="mt-4"
            :error="error"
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
            >{{ choice === NEW ? 'Create and Add' : 'Add' }}</v-btn
          >
        </v-card-actions>
      </form>
    </v-card>
  </v-dialog>
</template>

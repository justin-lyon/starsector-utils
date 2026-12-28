<script setup>
import { computed, ref, watch } from 'vue'
import { useSavedFittingsStore } from '../stores/savedFittings.js'
import { MAX_NAME } from '../utils/fitting.js'

const props = defineProps({
  ship: { type: Object, required: true },
  fit: { type: Object, required: true },
  // Why it has to be saved, if the player didn't ask to.
  reason: { type: String, default: undefined },
})
const emit = defineEmits(['saved'])
const open = defineModel({ type: Boolean })

const savedFittings = useSavedFittingsStore()
const name = ref('')
const error = ref('')
watch(open, (now) => {
  if (!now) return
  name.value = props.fit.name
  error.value = ''
})
const existing = computed(() =>
  props.ship && name.value?.trim() ? savedFittings.findNamed(props.ship.id, name.value) : null,
)

async function submit() {
  if (!name.value?.trim()) return (error.value = 'Give the fitting a name.')
  try {
    emit(
      'saved',
      await savedFittings.save({ name: name.value, shipId: props.ship.id, fit: props.fit }),
    )
    open.value = false
  } catch (err) {
    error.value = err.message
  }
}
</script>

<template>
  <v-dialog
    v-model="open"
    max-width="460"
  >
    <v-card
      rounded="xl"
      class="pa-2"
    >
      <form @submit.prevent="submit">
        <v-card-title>Save {{ ship.name }} Fitting</v-card-title>
        <v-card-text>
          <p
            v-if="reason"
            class="muted mb-4"
          >
            {{ reason }}
          </p>
          <v-text-field
            v-model="name"
            label="Name"
            autofocus
            autocomplete="off"
            :maxlength="MAX_NAME"
            :error-messages="error"
            @update:model-value="error = ''"
          />
          <p
            v-if="existing"
            class="muted text-body-medium mt-3"
          >
            You already have a {{ ship.name }} fitting called “{{ existing.name }}”. This will
            replace it.
          </p>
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
            >{{ existing ? 'Replace' : 'Save' }}</v-btn
          >
        </v-card-actions>
      </form>
    </v-card>
  </v-dialog>
</template>

<script setup>
import { ref, watch } from 'vue'
import { useFleetsStore } from '../stores/fleets.js'
import FleetFields from './FleetFields.vue'

// Leave out `fleet` to create one. Emits `saved` with the fleet.
const props = defineProps({ fleet: { type: Object, default: undefined } })
const emit = defineEmits(['saved'])
const open = defineModel({ type: Boolean })

const fleets = useFleetsStore()
const fields = ref({ name: '', description: '' })
const error = ref('')
watch(open, (now) => {
  if (!now) return
  fields.value = { name: props.fleet?.name ?? '', description: props.fleet?.description ?? '' }
  error.value = ''
})
watch(
  () => fields.value.name,
  () => (error.value = ''),
)

async function submit() {
  try {
    const fleet = await fleets.save({ id: props.fleet?.id, ...fields.value })
    open.value = false
    emit('saved', fleet)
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
        <v-card-title>{{ fleet ? 'Edit Fleet' : 'New Fleet' }}</v-card-title>
        <v-card-text>
          <FleetFields
            v-model="fields"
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
            >{{ fleet ? 'Save' : 'Create' }}</v-btn
          >
        </v-card-actions>
      </form>
    </v-card>
  </v-dialog>
</template>

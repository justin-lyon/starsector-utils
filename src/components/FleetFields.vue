<script setup>
import { MAX_FLEET_DESCRIPTION, MAX_FLEET_NAME } from '../composables/useFleets.js'

defineProps({ error: { type: String, default: '' } })
// { name, description }
const fleet = defineModel({ type: Object, required: true })
</script>

<template>
  <div class="fields">
    <v-text-field
      v-model="fleet.name"
      label="Name"
      autofocus
      autocomplete="off"
      :maxlength="MAX_FLEET_NAME"
      :error-messages="error"
    />
    <v-textarea
      v-model="fleet.description"
      label="Description"
      variant="outlined"
      color="primary"
      rows="3"
      auto-grow
      max-rows="8"
      hide-details
      :maxlength="MAX_FLEET_DESCRIPTION"
    />
  </div>
</template>

<style scoped>
.fields {
  display: grid;
  gap: 16px;
}
</style>

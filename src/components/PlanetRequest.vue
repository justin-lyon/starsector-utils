<script setup>
import { mdiClose } from '@mdi/js'

defineProps({
  number: { type: Number, required: true },
  options: { type: Object, required: true },
  removable: Boolean,
})
defineEmits(['remove'])
const request = defineModel({ type: Object, required: true })

const hazards = [100, 125, 150, 175, 200, 225, 250].map((value) => ({
  title: `${value}% or less`,
  value,
}))
const counts = [1, 2, 3, 4, 5].map((value) => ({
  title: value === 1 ? '1' : `${value} or more`,
  value,
}))
</script>

<template>
  <v-card
    class="mb-4 pa-4"
    rounded="xl"
    flat
    border
    role="group"
    :aria-label="`Planet ${number}`"
  >
    <div class="head">
      <h3 class="text-title-medium">Planet {{ number }}</h3>
      <v-btn
        v-if="removable"
        :icon="mdiClose"
        variant="text"
        size="small"
        :aria-label="`Remove planet ${number}`"
        @click="$emit('remove')"
      />
    </div>

    <div class="fields">
      <v-autocomplete
        v-model="request.type"
        class="wide"
        label="Type"
        placeholder="Any type"
        persistent-placeholder
        clearable
        :items="options.types"
      >
        <template #item="{ props: itemProps, item }">
          <v-list-item v-bind="itemProps">
            <template #prepend>
              <span
                class="dot mr-4"
                :style="{ width: '16px', height: '16px', background: (item.raw ?? item).color }"
              />
            </template>
            <template #append>
              <span class="muted num text-body-small">{{ (item.raw ?? item).count }}</span>
            </template>
          </v-list-item>
        </template>
      </v-autocomplete>

      <v-autocomplete
        v-model="request.conditions"
        class="wide"
        label="Conditions"
        placeholder="Any conditions"
        persistent-placeholder
        :items="options.conditions"
        multiple
        chips
        closable-chips
        clear-on-select
      />
      <v-text-field
        v-model="request.name"
        class="wide"
        label="Name contains"
        clearable
        autocomplete="off"
      />
      <v-select
        v-model="request.maxHazard"
        label="Hazard"
        placeholder="Any"
        persistent-placeholder
        clearable
        :items="hazards"
      />
      <v-select
        v-model="request.count"
        label="How many"
        :items="counts"
      />
    </div>
  </v-card>
</template>

<style scoped>
.head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  min-height: 40px;
  margin-bottom: 8px;
}
.fields {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 16px 12px;
}
.wide {
  grid-column: 1 / -1;
}
</style>

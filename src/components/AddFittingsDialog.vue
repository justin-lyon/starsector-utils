<script setup>
import { computed, ref, watch } from 'vue'
import { mdiPlus } from '@mdi/js'
import { useFleetsStore } from '../stores/fleets.js'
import { useSavedFittingsStore } from '../stores/savedFittings.js'
import { blankSavedFilters, describeSaved, searchSaved, sortSaved } from '../utils/savedSearch.js'
import ShipCount from './ShipCount.vue'
import ShipImage from './ShipImage.vue'

// Search the saved fittings and add them to a fleet. It stays open, so several can be added.
const props = defineProps({ fleet: { type: Object, required: true } })
const open = defineModel({ type: Boolean })

const fleets = useFleetsStore()
const savedFittings = useSavedFittingsStore()
const text = ref('')
const error = ref('')
watch(open, (now) => now && (text.value = error.value = ''))

const all = computed(() => sortSaved(savedFittings.list.map(describeSaved).filter(Boolean), 'name'))
const results = computed(() => searchSaved(all.value, { ...blankSavedFilters(), text: text.value }))
const countOf = (item) => props.fleet.fittings.find((f) => f.id === item.id)?.count ?? 0

async function change(action) {
  error.value = ''
  try {
    await action()
  } catch (err) {
    error.value = err.message
  }
}
</script>

<template>
  <v-dialog
    v-model="open"
    max-width="640"
    scrollable
  >
    <v-card
      rounded="xl"
      class="pa-2"
    >
      <v-card-title>Add Fittings to {{ fleet.name }}</v-card-title>
      <div
        v-if="all.length"
        class="px-6 pt-2 pb-3"
      >
        <v-text-field
          v-model="text"
          label="Search"
          placeholder="Name, hull, weapon or hullmod"
          persistent-placeholder
          clearable
          autofocus
          autocomplete="off"
          :error-messages="error"
        />
      </div>
      <v-card-text class="results">
        <template v-if="!all.length">
          <p class="muted mb-4">
            You haven’t saved any fittings yet. Fit a ship and save it, then add it here.
          </p>
          <v-btn
            to="/fitting-planner"
            variant="tonal"
            color="primary"
            >Open Fitting Planner</v-btn
          >
        </template>
        <p
          v-else-if="!results.length"
          class="muted"
          role="status"
        >
          No fittings match.
        </p>
        <ul class="list">
          <li
            v-for="item in results"
            :key="item.id"
          >
            <ShipImage
              :ship="item.ship"
              :size="52"
            />
            <div class="text">
              <h3 class="text-title-medium">{{ item.name }}</h3>
              <p class="muted text-body-small">
                {{ item.ship.name }} · {{ item.points }} / {{ item.ship.stats.ordnancePoints }} OP{{
                  item.over ? ' · Over budget' : ''
                }}
              </p>
            </div>
            <ShipCount
              v-if="countOf(item)"
              :name="item.name"
              :count="countOf(item)"
              @change="(n) => change(() => fleets.setCount(fleet.id, item.id, n))"
            />
            <v-btn
              v-else
              variant="tonal"
              color="primary"
              size="small"
              :prepend-icon="mdiPlus"
              :aria-label="`Add ${item.name}`"
              :disabled="item.over > 0"
              @click="change(() => fleets.addFitting(fleet.id, item.id))"
              >Add</v-btn
            >
          </li>
        </ul>
      </v-card-text>
      <v-card-actions>
        <v-spacer />
        <v-btn
          variant="tonal"
          color="primary"
          @click="open = false"
          >Done</v-btn
        >
      </v-card-actions>
    </v-card>
  </v-dialog>
</template>

<style scoped>
.results {
  min-height: 160px;
}
.list {
  list-style: none;
  margin: 0;
  padding: 0;
}
.list li {
  display: flex;
  align-items: center;
  gap: 14px;
  min-height: 69px;
  padding: 8px 0;
  border-bottom: 1px solid rgba(var(--v-theme-surface-variant), 0.5);
}
.text {
  flex: 1;
  min-width: 0;
  overflow-wrap: anywhere;
}
</style>

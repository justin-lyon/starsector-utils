<script setup>
import { mdiClose, mdiPlus } from '@mdi/js'
import { HULL_SIZES, MOUNT_SIZES, MOUNT_TYPES, ROLES, SHIELDS, STATS } from '../utils/shipSearch.js'

defineProps({
  options: { type: Object, required: true },
  // Offer to include ships the game keeps out of its codex.
  spoilers: Boolean,
})
defineEmits(['reset'])
const filters = defineModel({ type: Object, required: true })

const items = (names) =>
  Object.entries(names).map(([value, title]) => ({ value, title: title.title ?? title }))
const sizes = items(HULL_SIZES)
const roles = items(ROLES)
const shields = items(SHIELDS)
const stats = items(STATS)
const mountSizes = items(MOUNT_SIZES)
const weaponTypes = items(MOUNT_TYPES).slice(0, 3)
const compares = [
  { title: 'At least', value: 'min' },
  { title: 'At most', value: 'max' },
]

let key = 1
const addMount = () =>
  filters.value.mounts.push({ key: key++, size: 'LARGE', type: 'BALLISTIC', count: 1 })
const addStat = () =>
  filters.value.stats.push({ key: key++, stat: 'speed', compare: 'min', value: null })
</script>

<template>
  <div>
    <div class="mb-6">
      <v-switch
        v-model="filters.excludeDamaged"
        label="Exclude Damaged (D) Ships"
      />
      <v-switch
        v-model="filters.excludeVariants"
        label="Exclude Variants"
      />
      <v-switch
        v-if="spoilers"
        v-model="filters.showHidden"
        label="Include Hidden Codex Ships (Spoilers)"
      />
    </div>

    <div class="head">
      <h2 class="text-title-large">Filters</h2>
      <v-btn
        variant="text"
        color="primary"
        size="small"
        @click="$emit('reset')"
        >Reset</v-btn
      >
    </div>

    <div class="fields">
      <v-text-field
        v-model="filters.name"
        label="Name contains"
        clearable
        autocomplete="off"
      />
      <v-select
        v-model="filters.sizes"
        label="Hull Size"
        :items="sizes"
        multiple
        chips
        closable-chips
      />
      <v-autocomplete
        v-model="filters.techs"
        label="Design Type"
        :items="options.techs"
        multiple
        chips
        closable-chips
        clear-on-select
      />
      <v-select
        v-model="filters.roles"
        label="Role"
        :items="roles"
        multiple
        chips
        closable-chips
      />
      <v-select
        v-model="filters.shields"
        label="Defense"
        :items="shields"
        multiple
        chips
        closable-chips
      />
      <v-autocomplete
        v-model="filters.systems"
        label="Ship System"
        :items="options.systems"
        multiple
        chips
        closable-chips
        clear-on-select
      />
      <v-autocomplete
        v-model="filters.hullmods"
        label="Built-in Hullmods"
        :items="options.hullmods"
        multiple
        chips
        closable-chips
        clear-on-select
      />
    </div>

    <section
      class="mt-6"
      aria-label="Weapon mounts"
    >
      <h3 class="text-title-medium">Weapon Mounts</h3>
      <p class="muted text-body-small mb-3">
        Hybrid, Synergy, Composite and Universal mounts count for each weapon type they accept.
      </p>
      <div
        v-for="(row, i) in filters.mounts"
        :key="row.key"
        class="row"
        role="group"
        :aria-label="`Weapon mount ${i + 1}`"
      >
        <v-text-field
          v-model.number="row.count"
          type="number"
          min="1"
          max="20"
          label="Count"
          density="compact"
        />
        <v-select
          v-model="row.size"
          :items="mountSizes"
          label="Size"
          density="compact"
        />
        <v-btn
          :icon="mdiClose"
          variant="text"
          size="small"
          :aria-label="`Remove weapon mount ${i + 1}`"
          @click="filters.mounts.splice(i, 1)"
        />
        <v-select
          v-model="row.type"
          :items="weaponTypes"
          label="Weapon"
          density="compact"
          class="wide"
        />
      </div>
      <v-btn
        variant="tonal"
        color="primary"
        size="small"
        :prepend-icon="mdiPlus"
        @click="addMount"
        >Add Weapon Mount</v-btn
      >
    </section>

    <section
      class="mt-6"
      aria-label="Stats"
    >
      <h3 class="text-title-medium mb-3">Stats</h3>
      <div
        v-for="(row, i) in filters.stats"
        :key="row.key"
        class="stat"
        role="group"
        :aria-label="`Stat ${i + 1}`"
      >
        <v-select
          v-model="row.stat"
          :items="stats"
          label="Stat"
          density="compact"
          class="wide"
        />
        <v-btn
          :icon="mdiClose"
          variant="text"
          size="small"
          :aria-label="`Remove stat ${i + 1}`"
          @click="filters.stats.splice(i, 1)"
        />
        <v-select
          v-model="row.compare"
          :items="compares"
          label="Compare"
          density="compact"
        />
        <v-text-field
          v-model="row.value"
          type="number"
          label="Value"
          density="compact"
        />
      </div>
      <v-btn
        variant="tonal"
        color="primary"
        size="small"
        :prepend-icon="mdiPlus"
        @click="addStat"
        >Add Stat</v-btn
      >
    </section>
  </div>
</template>

<style scoped>
.head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 12px;
}
.fields {
  display: grid;
  gap: 14px;
}
.row,
.stat {
  display: grid;
  gap: 10px 6px;
  align-items: center;
  margin-bottom: 18px;
}
.row {
  grid-template-columns: 84px 1fr 40px;
}
.stat {
  grid-template-columns: 1.4fr 1fr 40px;
}
.wide {
  grid-column: span 2;
}
</style>

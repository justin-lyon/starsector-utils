<script setup>
import { computed } from 'vue'
import { CONDITIONS, conditionName, factionName, typeInfo } from '../utils/gameData.js'
import { acceptedFor } from '../utils/search.js'

const props = defineProps({
  planet: { type: Object, required: true },
  asked: { type: Array, required: true },
  dim: Boolean,
})

const HIGH_HAZARD = 175
const hazard = computed(() => Math.round(props.planet.hazard * 100))

const order = Object.keys(CONDITIONS)
const rank = (id) => (order.includes(id) ? order.indexOf(id) : order.length)
const conditions = computed(() => {
  const wanted = new Set(props.asked.flatMap(acceptedFor))
  return props.planet.conditions
    .map((id) => ({ id, name: conditionName(id), wanted: wanted.has(id) }))
    .sort((a, b) => b.wanted - a.wanted || rank(a.id) - rank(b.id))
})
const status = computed(() => {
  const { colony, survey } = props.planet
  if (colony) {
    const size = colony.size ? `, size ${colony.size}` : ''
    return colony.faction === 'player'
      ? `Your colony${size}`
      : `${factionName(colony.faction)} colony${size}`
  }
  if (survey === 'FULL') return 'Surveyed'
  return survey === 'PRELIMINARY' ? 'Partly surveyed' : 'Not surveyed'
})
</script>

<template>
  <div
    class="row"
    :class="{ dim }"
  >
    <span
      class="dot"
      :style="{ background: typeInfo(planet.type).color }"
    />
    <div class="body">
      <div class="line">
        <span class="text-title-medium">{{ planet.name }}</span>
        <span class="muted text-body-medium">{{ typeInfo(planet.type).name }}</span>
        <span
          class="text-body-medium num"
          :class="hazard >= HIGH_HAZARD ? 'high-hazard' : 'muted'"
          >{{ hazard }}% hazard</span
        >
        <span class="muted text-body-medium">{{ status }}</span>
      </div>
      <div class="chips">
        <v-chip
          v-for="c in conditions"
          :key="c.id"
          size="small"
          label
          :color="c.wanted ? 'secondary' : undefined"
          :variant="c.wanted ? 'tonal' : 'outlined'"
          :class="{ plain: !c.wanted }"
        >
          {{ c.name }}
        </v-chip>
      </div>
    </div>
  </div>
</template>

<style scoped>
.row {
  display: flex;
  gap: 14px;
  padding: 14px 0;
  border-top: 1px solid rgba(var(--v-theme-surface-variant), 0.6);
}
.dot {
  width: 16px;
  height: 16px;
  margin-top: 5px;
}
.dim > .dot {
  opacity: 0.55;
}
.body {
  min-width: 0;
  flex: 1;
}
.line {
  display: flex;
  flex-wrap: wrap;
  align-items: baseline;
  gap: 2px 14px;
}
.chips {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-top: 8px;
}
.plain {
  color: rgb(var(--v-theme-on-surface-variant));
  border-color: rgb(var(--v-theme-surface-variant));
}
.high-hazard {
  color: rgb(var(--v-theme-error));
  font-weight: 500;
}
</style>

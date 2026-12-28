<script setup>
import { computed, ref } from 'vue'
import { mdiChevronDown, mdiChevronUp } from '@mdi/js'
import { typeInfo } from '../utils/gameData.js'
import PlanetRow from './PlanetRow.vue'

const props = defineProps({
  system: { type: Object, required: true },
  matches: { type: Array, required: true },
  distance: { type: Number, default: undefined },
  asked: { type: Array, required: true },
})
const open = ref(false)

const matched = computed(() => props.system.planets.filter((p) => props.matches.includes(p.id)))
const others = computed(() => props.system.planets.filter((p) => !props.matches.includes(p.id)))
const subtitle = computed(() =>
  [
    props.system.stars.map((s) => typeInfo(s.type).name).join(' + ') || 'No star',
    props.system.constellation && `${props.system.constellation} constellation`,
    props.system.core && 'Core Worlds',
    props.system.visited ? 'Visited' : 'Not visited',
  ]
    .filter(Boolean)
    .join(' · '),
)
</script>

<template>
  <v-card
    class="mb-4"
    rounded="xl"
    flat
    border
  >
    <div class="pa-5">
      <div class="head">
        <div>
          <h3 class="text-title-large">{{ system.name }}</h3>
          <p class="muted text-body-medium mt-1">{{ subtitle }}</p>
        </div>
        <div
          v-if="distance != null"
          class="num text-title-medium distance"
        >
          {{ distance.toFixed(1) }} ly
        </div>
      </div>

      <!-- The system at a glance: stars, then planets in the save's order. The list below says the same in words. -->
      <div
        class="orbit"
        aria-hidden="true"
      >
        <span
          v-for="(s, i) in system.stars"
          :key="`s${i}`"
          class="dot star"
          :style="{ background: typeInfo(s.type).color }"
        />
        <span
          v-for="p in system.planets"
          :key="p.id"
          class="dot planet"
          :class="{ match: matches.includes(p.id) }"
          :style="{ background: typeInfo(p.type).color }"
          :title="`${p.name} (${typeInfo(p.type).name})`"
        />
      </div>

      <PlanetRow
        v-for="p in matched"
        :key="p.id"
        :planet="p"
        :asked="asked"
      />
      <template v-if="open">
        <PlanetRow
          v-for="p in others"
          :key="p.id"
          :planet="p"
          :asked="[]"
          dim
        />
      </template>
      <v-btn
        v-if="others.length"
        class="mt-2 ml-n3"
        variant="text"
        size="small"
        :append-icon="open ? mdiChevronUp : mdiChevronDown"
        :aria-expanded="open"
        @click="open = !open"
      >
        {{ open ? 'Hide' : 'Show' }} {{ others.length }} other
        {{ others.length === 1 ? 'planet' : 'planets' }}
      </v-btn>
    </div>
  </v-card>
</template>

<style scoped>
.head {
  display: flex;
  justify-content: space-between;
  gap: 16px;
}
.distance {
  white-space: nowrap;
}
.orbit {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px 14px;
  margin: 16px 0;
}
.star {
  width: 26px;
  height: 26px;
  border: 1px solid rgb(255 255 255 / 0.25);
}
.planet {
  width: 12px;
  height: 12px;
  opacity: 0.55;
}
.planet.match {
  width: 16px;
  height: 16px;
  opacity: 1;
  outline: 2px solid rgb(var(--v-theme-secondary));
  outline-offset: 3px;
}
</style>

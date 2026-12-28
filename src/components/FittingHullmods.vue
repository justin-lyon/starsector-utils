<script setup>
import { computed } from 'vue'
import { mdiClose, mdiHammerWrench } from '@mdi/js'
import {
  addHullmodProblem,
  hullmodById,
  hullmodCost,
  hullmodProblem,
  hullmods,
  limits,
} from '../utils/fitting.js'
import { vItemInfo } from '../directives/itemInfo.js'
import ItemImage from './ItemImage.vue'
import ItemSelect from './ItemSelect.vue'

const props = defineProps({
  ship: { type: Object, required: true },
  showHidden: Boolean,
})
const fit = defineModel({ type: Object, required: true })

const info = (id, more) => ({ kind: 'hullmod', id, ship: props.ship, fit: fit.value, ...more })

const choices = (builtIn) =>
  hullmods
    .filter((m) => !m.builtInOnly && (props.showHidden || !m.hidden))
    .map((m) => ({
      value: m.id,
      title: m.name,
      subtitle: m.summary ?? m.categories.join(', '),
      cost: builtIn ? 0 : hullmodCost(props.ship, m),
      layers: [m.sprite],
      problem: addHullmodProblem(props.ship, fit.value, m, builtIn),
      never: Boolean(hullmodProblem(props.ship, m)),
    }))
    // Ones this ship can never have go last. The rest keep their places while the list is open.
    .sort((a, b) => a.never - b.never || a.title.localeCompare(b.title))
const normal = computed(() => choices(false))
const builtIn = computed(() => choices(true))

const add = (id) => fit.value.hullmods.push(id)
function buildIn(id) {
  fit.value.hullmods = fit.value.hullmods.filter((m) => m !== id)
  fit.value.sMods.push(id)
}
const remove = (list, id) => (fit.value[list] = fit.value[list].filter((m) => m !== id))
const canBuildIn = (id) => !addHullmodProblem(props.ship, fit.value, hullmodById.get(id), true)
</script>

<template>
  <div>
    <section aria-label="Hullmods">
      <h2 class="text-title-large mb-3">Hullmods</h2>
      <!-- Above the ones chosen, so that it doesn't move while adding several. -->
      <ItemSelect
        label="Add Hullmods"
        placeholder="Search hullmods"
        :items="normal"
        :info="info"
        :clearable="false"
        adding
        @add="add"
      />
      <ul class="list">
        <li
          v-for="id in fit.hullmods"
          :key="id"
          v-item-info="info(id)"
        >
          <ItemImage :layers="[hullmodById.get(id).sprite]" />
          <div class="text">
            <div>{{ hullmodById.get(id).name }}</div>
            <div class="muted text-body-small">{{ hullmodById.get(id).summary }}</div>
          </div>
          <span class="num text-body-medium">{{ hullmodCost(ship, hullmodById.get(id)) }} OP</span>
          <v-btn
            v-if="canBuildIn(id)"
            variant="tonal"
            color="primary"
            size="small"
            :prepend-icon="mdiHammerWrench"
            :aria-label="`Build in ${hullmodById.get(id).name}`"
            @click="buildIn(id)"
            >Build In</v-btn
          >
          <v-btn
            :icon="mdiClose"
            variant="text"
            size="small"
            :aria-label="`Remove ${hullmodById.get(id).name}`"
            @click="remove('hullmods', id)"
          />
        </li>
      </ul>
    </section>

    <section
      class="mt-8"
      aria-label="Built-in hullmods"
    >
      <h2 class="text-title-large">
        Built-in Hullmods
        <span class="muted num">{{ fit.sMods.length }} of {{ limits.builtIn }}</span>
      </h2>
      <p class="muted text-body-medium mb-3">
        Built in with a story point, these cost no ordnance points.
      </p>
      <ItemSelect
        v-if="fit.sMods.length < limits.builtIn"
        label="Add Built-in Hullmods"
        placeholder="Search hullmods"
        :items="builtIn"
        :info="(id) => info(id, { builtIn: true })"
        :clearable="false"
        adding
        @add="buildIn"
      />
      <ul class="list">
        <li
          v-for="id in fit.sMods"
          :key="id"
          v-item-info="info(id, { builtIn: true })"
        >
          <ItemImage :layers="[hullmodById.get(id).sprite]" />
          <div class="text">
            <div>{{ hullmodById.get(id).name }}</div>
            <div class="muted text-body-small">{{ hullmodById.get(id).summary }}</div>
          </div>
          <span class="num text-body-medium">0 OP</span>
          <v-btn
            :icon="mdiClose"
            variant="text"
            size="small"
            :aria-label="`Remove built-in ${hullmodById.get(id).name}`"
            @click="remove('sMods', id)"
          />
        </li>
        <li
          v-for="m in ship.hullmods"
          :key="m.id"
          v-item-info="info(m.id, { comesWithShip: true })"
        >
          <ItemImage :layers="[hullmodById.get(m.id)?.sprite]" />
          <div class="text">
            <div>{{ m.name }}</div>
            <div class="muted text-body-small">{{ m.short }}</div>
          </div>
          <span class="muted text-body-small">Comes with the ship</span>
        </li>
      </ul>
    </section>
  </div>
</template>

<style scoped>
.list {
  list-style: none;
  margin: 0 0 14px;
  padding: 0;
}
.list li {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px 12px;
  padding: 8px 0;
  border-bottom: 1px solid rgba(var(--v-theme-surface-variant), 0.5);
}
.list:empty {
  margin: 0;
}
.text {
  flex: 1 1 200px;
  min-width: 0;
}
</style>

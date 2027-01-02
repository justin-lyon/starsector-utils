<script setup>
import { mdiAlertOutline } from '@mdi/js'
import { vItemInfo } from '../directives/itemInfo.js'
import { hullmodById } from '../utils/fitting.js'
import { tally } from '../utils/savedSearch.js'
import { savedPath } from '../utils/ships.js'
import { HULL_SIZES } from '../utils/shipSearch.js'
import { startup } from '../utils/startup.js'
import ShipImage from './ShipImage.vue'

// A saved fitting, as a list item. `item` comes from describeSaved. Buttons for the bottom corner go
// in the default slot, and one for the top corner in `corner`.
defineProps({ item: { type: Object, required: true } })

const plural = (n, word) => `${n} ${word}${n === 1 ? '' : 's'}`
const weaponText = (item) =>
  tally([...item.weapons, ...item.wings].map((w) => w.name))
    .map(([name, n]) => (n > 1 ? `${n} × ${name}` : name))
    .join(', ')
const addedMods = (item) => [
  ...item.fit.sMods.map((id) => ({ id, builtIn: true })),
  ...item.fit.hullmods.map((id) => ({ id, builtIn: false })),
]
</script>

<template>
  <li
    class="card"
    :class="{ cornered: $slots.corner }"
  >
    <router-link
      :to="savedPath(item.ship, item.id)"
      class="main"
    >
      <ShipImage
        :ship="item.ship"
        :size="84"
      />
      <div class="text">
        <h3 class="text-title-medium">{{ item.name }}</h3>
        <p class="muted text-body-medium">
          {{ item.ship.name }} · {{ HULL_SIZES[item.ship.size] }}
        </p>
        <p class="text-body-medium num">
          <span :class="{ over: item.over }"
            >{{ item.points }} / {{ item.ship.stats.ordnancePoints }} OP</span
          >
          <span class="muted">
            · {{ plural(item.fit.capacitors, 'capacitor') }} ·
            {{ plural(item.fit.vents, 'vent') }}</span
          >
        </p>
      </div>
    </router-link>
    <div
      v-if="$slots.corner"
      class="corner"
    >
      <slot name="corner" />
    </div>
    <div class="body">
      <p
        v-if="weaponText(item)"
        class="muted text-body-small"
      >
        {{ weaponText(item) }}
      </p>
      <div
        v-if="addedMods(item).length"
        class="chips"
      >
        <v-chip
          v-for="m in addedMods(item)"
          :key="m.id"
          v-item-info="{ kind: 'hullmod', ship: item.ship, fit: item.fit, ...m }"
          size="small"
          label
          :variant="m.builtIn ? 'tonal' : 'outlined'"
          :color="m.builtIn ? 'secondary' : undefined"
        >
          {{ hullmodById.get(m.id).name }}<template v-if="m.builtIn"> (built in)</template>
        </v-chip>
      </div>
      <p
        v-if="item.over"
        class="over text-body-small"
      >
        Over budget by {{ plural(item.over, 'ordnance point') }}. Open it to fix that before you
        export it or add it to a fleet.
      </p>
      <p
        v-if="item.problems.length"
        class="over text-body-small"
      >
        {{ item.problems.join(' ') }}
      </p>
      <p
        v-if="item.otherVersion"
        class="version text-body-small"
      >
        <v-icon
          :icon="mdiAlertOutline"
          size="18"
        />
        <span
          >Made for Starsector {{ item.fit.gameVersion }}. You have {{ startup.gameVersion }}.</span
        >
      </p>
      <p
        v-else
        class="muted text-body-small"
      >
        {{
          item.fit.gameVersion ? `Starsector ${item.fit.gameVersion}` : 'Game version not recorded'
        }}
      </p>
    </div>
    <div class="tools">
      <v-btn
        :to="savedPath(item.ship, item.id)"
        variant="text"
        color="primary"
        size="small"
        >Open</v-btn
      >
      <v-spacer />
      <slot />
    </div>
  </li>
</template>

<style scoped>
.card {
  position: relative;
  display: flex;
  flex-direction: column;
  border: 1px solid rgba(var(--v-theme-surface-variant), 0.6);
  border-radius: 20px;
  background: rgb(var(--v-theme-surface));
}
.main {
  display: flex;
  align-items: center;
  gap: 16px;
  padding: 16px 16px 8px;
  border-radius: 20px;
  color: inherit;
  text-decoration: none;
}
.cornered .main {
  padding-right: 52px;
}
.corner {
  position: absolute;
  top: 10px;
  right: 8px;
}
.main:hover h3 {
  text-decoration: underline;
}
.main:focus-visible {
  outline: 2px solid rgb(var(--v-theme-primary));
  outline-offset: -2px;
}
.text {
  min-width: 0;
  overflow-wrap: anywhere;
}
.body {
  flex: 1;
  display: grid;
  align-content: start;
  gap: 10px;
  padding: 4px 16px 8px;
}
.chips {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}
.tools {
  display: flex;
  align-items: center;
  padding: 4px 8px 8px;
}
.version {
  display: flex;
  gap: 6px;
  align-items: center;
  color: rgb(var(--v-theme-secondary));
}
.over {
  color: rgb(var(--v-theme-error));
}
</style>

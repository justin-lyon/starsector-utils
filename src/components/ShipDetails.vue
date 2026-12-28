<script setup>
import { computed } from 'vue'
import { mdiArrowRight, mdiWrenchOutline } from '@mdi/js'
import { HULL_SIZES, MOUNT_SIZES, MOUNT_TYPES, SHIELDS, formatStat } from '../utils/shipSearch.js'
import { fittingPath, shipPath } from '../utils/ships.js'
import FavoriteButton from './FavoriteButton.vue'
import ShipImage from './ShipImage.vue'

const props = defineProps({
  ship: { type: Object, required: true },
  related: { type: Array, required: true },
  // True on the ship's own page; false for the card in Ship Search, which links there.
  page: Boolean,
})
defineEmits(['select'])

const list = (rows) => rows.filter(([, value]) => value != null && value !== '–')

const groups = computed(() => {
  const { ship } = props
  const s = ship.stats
  const n = (value, unit = '') => (value == null ? null : `${value.toLocaleString()}${unit}`)
  return [
    {
      title: 'Combat',
      rows: list([
        ['Deployment Points', n(s.deploymentPoints)],
        ['Ordnance Points', n(s.ordnancePoints)],
        ['Hull', n(s.hull)],
        ['Armor', n(s.armor)],
        ['Flux Capacity', n(s.fluxCapacity)],
        ['Flux Dissipation', n(s.fluxDissipation, ' / sec')],
        ['Top Speed', n(s.speed)],
        ['Fighter Bays', n(s.fighterBays)],
      ]),
    },
    {
      title: 'Defense',
      rows: list([
        ['Type', SHIELDS[ship.shield]],
        ['Shield Arc', n(s.shieldArc, '°')],
        [
          'Shield Efficiency',
          s.shieldEfficiency == null ? null : `${s.shieldEfficiency} flux / damage`,
        ],
        ['Shield Upkeep', n(s.shieldUpkeep, ' flux / sec')],
        ['Cloak Activation', n(s.phaseCost, ' flux')],
        ['Cloak Upkeep', n(s.phaseUpkeep, ' flux / sec')],
      ]),
    },
    {
      title: 'Logistics',
      rows: list([
        ['Max Burn', n(s.burn)],
        ['Cargo', n(s.cargo)],
        [
          'Crew',
          s.minCrew == null
            ? null
            : `${s.minCrew.toLocaleString()} minimum, ${(s.maxCrew ?? 0).toLocaleString()} maximum`,
        ],
        ['Fuel', n(s.fuel)],
        ['Fuel Use', n(s.fuelPerLightYear, ' / light-year')],
        ['Maintenance', n(s.maintenance, ' supplies / month')],
        ['CR per Deployment', n(s.crDeploy, '%')],
        ['CR Recovery', n(s.crRecovery, '% / day')],
        ['Peak Performance', n(s.peakTime, ' sec')],
        ['Base Value', formatStat('value', s.value)],
      ]),
    },
  ]
})

const sizeOrder = Object.keys(MOUNT_SIZES).reverse()
const mounts = computed(() =>
  [...props.ship.mounts]
    .sort(
      (a, b) =>
        sizeOrder.indexOf(a.size) - sizeOrder.indexOf(b.size) || a.type.localeCompare(b.type),
    )
    .map(
      (m) =>
        `${m.count} × ${MOUNT_SIZES[m.size]} ${MOUNT_TYPES[m.type]} ${m.mount === 'HIDDEN' ? 'mount' : m.mount.toLowerCase()}`,
    ),
)
const builtIn = computed(() => {
  const counts = new Map()
  props.ship.weapons.forEach((w) => counts.set(w, (counts.get(w) ?? 0) + 1))
  return [
    ...[...counts].map(([name, count]) => `${count} × ${name}`),
    ...props.ship.wings.map((w) => `${w.name} wing${w.count ? ` (${w.count} craft)` : ''}`),
  ]
})
</script>

<template>
  <v-card
    class="pa-5"
    rounded="xl"
    flat
    border
  >
    <div class="top">
      <ShipImage
        :ship="ship"
        :size="page ? 300 : 180"
      />
      <div>
        <div class="heading">
          <h1
            v-if="page"
            class="text-headline-large"
          >
            {{ ship.name }}
          </h1>
          <h2
            v-else
            class="text-headline-small"
          >
            <router-link
              :to="shipPath(ship)"
              class="name"
              >{{ ship.name }}</router-link
            >
          </h2>
          <FavoriteButton
            :key="ship.id"
            :ship="ship"
          />
        </div>
        <p class="muted mb-3">{{ ship.designation }}</p>
        <div class="chips">
          <v-chip
            size="small"
            label
            variant="tonal"
            color="primary"
            >{{ HULL_SIZES[ship.size] }}</v-chip
          >
          <v-chip
            size="small"
            label
            variant="outlined"
            >{{ ship.tech }}</v-chip
          >
          <v-chip
            v-if="ship.hints.includes('CIVILIAN')"
            size="small"
            label
            variant="outlined"
            >Civilian</v-chip
          >
        </div>
        <div class="chips mt-4">
          <v-btn
            v-if="!page"
            :to="shipPath(ship)"
            variant="tonal"
            color="primary"
            size="small"
            :append-icon="mdiArrowRight"
            >Open Ship Page</v-btn
          >
          <v-btn
            :to="fittingPath(ship)"
            variant="tonal"
            color="primary"
            :size="page ? 'default' : 'small'"
            :prepend-icon="mdiWrenchOutline"
            >Open Fitting Planner</v-btn
          >
        </div>
      </div>
    </div>

    <div class="groups">
      <section
        v-for="group in groups"
        :key="group.title"
      >
        <h3 class="text-title-medium">{{ group.title }}</h3>
        <dl>
          <div
            v-for="[label, value] in group.rows"
            :key="label"
            class="fact"
          >
            <dt class="muted">{{ label }}</dt>
            <dd class="num">{{ value }}</dd>
          </div>
        </dl>
      </section>
    </div>
    <p class="muted text-body-small mt-2">
      These are base values, before any effects from hullmods.
    </p>

    <section
      v-for="s in [
        ship.system && ['Ship System', ship.system],
        ship.defense && ['Special Defense', ship.defense],
      ].filter(Boolean)"
      :key="s[0]"
    >
      <h3 class="text-title-medium">{{ s[0] }}: {{ s[1].name }}</h3>
      <p class="muted text-body-medium prose">{{ s[1].description }}</p>
    </section>

    <section>
      <h3 class="text-title-medium">Weapon Mounts</h3>
      <ul
        v-if="mounts.length"
        class="plain"
      >
        <li
          v-for="m in mounts"
          :key="m"
        >
          {{ m }}
        </li>
      </ul>
      <p
        v-else
        class="muted text-body-medium"
      >
        This ship has no weapon mounts to fill.
      </p>
    </section>

    <section v-if="builtIn.length">
      <h3 class="text-title-medium">Built-in Weapons and Wings</h3>
      <ul class="plain">
        <li
          v-for="w in builtIn"
          :key="w"
        >
          {{ w }}
        </li>
      </ul>
    </section>

    <section v-if="ship.hullmods.length">
      <h3 class="text-title-medium">Built-in Hullmods</h3>
      <ul class="plain">
        <li
          v-for="m in ship.hullmods"
          :key="m.id"
        >
          {{ m.name
          }}<span
            v-if="m.short"
            class="muted"
            >: {{ m.short }}</span
          >
        </li>
      </ul>
    </section>

    <section v-if="ship.description">
      <h3 class="text-title-medium">Description</h3>
      <p class="muted text-body-medium prose">{{ ship.description }}</p>
    </section>

    <section v-if="related.length">
      <h3 class="text-title-medium mb-2">Other Versions</h3>
      <div class="chips">
        <template
          v-for="r in related"
          :key="r.id"
        >
          <v-chip
            v-if="page"
            :to="shipPath(r)"
            >{{ r.name }}</v-chip
          >
          <v-chip
            v-else
            link
            @click="$emit('select', r.id)"
            >{{ r.name }}</v-chip
          >
        </template>
      </div>
    </section>
  </v-card>
</template>

<style scoped>
.top {
  display: flex;
  flex-wrap: wrap;
  gap: 20px;
  align-items: center;
}
.heading {
  display: flex;
  align-items: center;
  gap: 6px;
}
.name {
  color: inherit;
  text-decoration: none;
}
.name:hover {
  text-decoration: underline;
}
.chips {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}
.prose {
  white-space: pre-line;
  max-width: 75ch;
}
section {
  margin-top: 24px;
}
.groups {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(230px, 1fr));
  gap: 0 28px;
}
dl {
  margin: 6px 0 0;
}
.fact {
  display: flex;
  justify-content: space-between;
  gap: 16px;
  padding: 5px 0;
  border-bottom: 1px solid rgba(var(--v-theme-surface-variant), 0.5);
  font-size: 0.875rem;
}
dd {
  margin: 0;
  text-align: right;
}
.plain {
  list-style: none;
  margin: 6px 0 0;
  padding: 0;
  font-size: 0.875rem;
}
.plain li {
  padding: 3px 0;
}
</style>

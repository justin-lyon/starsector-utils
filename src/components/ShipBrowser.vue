<script setup>
import { computed, nextTick, ref } from 'vue'
import { mdiSortAscending, mdiSortDescending } from '@mdi/js'
import { useFavoriteShips } from '../composables/useFavoriteShips.js'
import { ships } from '../utils/ships.js'
import {
  HULL_SIZES,
  STATS,
  blankFilters,
  favoriteFilters,
  formatStat,
  searchShips,
  shipOptions,
  sortShips,
} from '../utils/shipSearch.js'
import FavoriteButton from './FavoriteButton.vue'
import ShipDetails from './ShipDetails.vue'
import ShipFilters from './ShipFilters.vue'
import ShipImage from './ShipImage.vue'

const props = defineProps({
  title: { type: String, required: true },
  // Only list the player's favorites.
  favorites: Boolean,
})

const { isFavorite } = useFavoriteShips()
const newFilters = props.favorites ? favoriteFilters : blankFilters
const filters = ref(newFilters())
const sortBy = ref('name')
const descending = ref(false)
const selectedId = ref(null)
const detailsPane = ref(null)

const sorts = [
  { title: 'Name', value: 'name' },
  { title: 'Hull Size', value: 'size' },
  ...Object.entries(STATS).map(([value, title]) => ({ value, title })),
]

const listed = computed(() => (props.favorites ? ships.filter(isFavorite) : ships))
const visibleShips = computed(() =>
  listed.value.filter((s) => filters.value.showHidden || !s.hidden),
)
const options = computed(() => shipOptions(visibleShips.value))
const found = computed(() => searchShips(listed.value, filters.value))
const results = computed(() => sortShips(found.value.results, sortBy.value, descending.value))

const selected = computed(() => ships.find((s) => s.id === selectedId.value) ?? null)
// Don't give away a hidden version of an ordinary ship, unless hidden ships were asked for.
const spoil = computed(
  () => selected.value?.hidden || (!props.favorites && filters.value.showHidden),
)
const related = computed(() =>
  ships.filter(
    (s) =>
      s.baseId === selected.value?.baseId &&
      s.id !== selectedId.value &&
      (spoil.value || !s.hidden),
  ),
)

async function select(id) {
  selectedId.value = id
  await nextTick()
  detailsPane.value.scrollTop = 0
  // On narrow windows the details sit below the list, so bring them into view.
  if (window.matchMedia('(max-width: 1099px)').matches)
    detailsPane.value.scrollIntoView({ behavior: 'smooth' })
}

const summary = (ship) =>
  sortBy.value in STATS
    ? `${STATS[sortBy.value]}: ${formatStat(sortBy.value, ship.stats[sortBy.value])}`
    : `${ship.stats.deploymentPoints ?? '–'} DP · ${ship.stats.ordnancePoints ?? '–'} OP`
const plural = (n, word) => `${n} ${word}${n === 1 ? '' : 's'}`
</script>

<template>
  <div>
    <h1 class="text-headline-small title">{{ title }}</h1>
    <!-- Removing the last favorite leaves its details open, so it can be put back. -->
    <div
      v-if="favorites && !listed.length && !selected"
      class="empty"
    >
      <h2 class="text-title-large mb-1">No favorite ships yet</h2>
      <p class="muted mb-4">Select the star on any ship in Ship Search to add it here.</p>
      <v-btn
        to="/ship-search"
        variant="tonal"
        color="primary"
        >Open Ship Search</v-btn
      >
    </div>
    <div
      v-else
      class="layout"
    >
      <section
        class="pane filters"
        aria-label="Filters"
      >
        <ShipFilters
          v-model="filters"
          :options="options"
          :spoilers="!favorites"
          @reset="filters = newFilters()"
        />
      </section>

      <section
        class="results"
        aria-label="Matching ships"
      >
        <h2
          class="text-title-large num mb-3"
          aria-live="polite"
        >
          {{
            results.length
              ? plural(results.length, 'ship')
              : listed.length
                ? 'No ships match'
                : 'No favorite ships'
          }}
        </h2>
        <div class="sorting">
          <v-select
            v-model="sortBy"
            :items="sorts"
            label="Sort by"
            density="compact"
          />
          <v-btn
            :icon="descending ? mdiSortDescending : mdiSortAscending"
            variant="text"
            :aria-label="
              descending
                ? 'Highest first. Switch to lowest first'
                : 'Lowest first. Switch to highest first'
            "
            @click="descending = !descending"
          />
        </div>
        <p
          v-if="!results.length && listed.length"
          class="muted"
        >
          Try removing a filter or lowering a stat.
        </p>
        <p
          v-if="found.hiddenCount"
          class="muted text-body-medium mb-3"
        >
          {{ plural(found.hiddenCount, 'hidden codex ship') }} also
          {{ found.hiddenCount === 1 ? 'matches' : 'match' }}.
        </p>

        <ul class="list">
          <li
            v-for="ship in results"
            :key="ship.id"
          >
            <button
              type="button"
              class="ship"
              :class="{ active: ship.id === selectedId }"
              :aria-pressed="ship.id === selectedId"
              @click="select(ship.id)"
            >
              <ShipImage
                :ship="ship"
                :size="56"
              />
              <span class="text">
                <span class="text-title-medium">{{ ship.name }}</span>
                <span class="muted text-body-small"
                  >{{ HULL_SIZES[ship.size] }} · {{ ship.tech }}</span
                >
                <span class="muted text-body-small num">{{ summary(ship) }}</span>
              </span>
            </button>
            <FavoriteButton
              :ship="ship"
              class="star"
            />
          </li>
        </ul>
      </section>

      <section
        ref="detailsPane"
        class="pane details"
        aria-label="Ship details"
      >
        <ShipDetails
          v-if="selected"
          :ship="selected"
          :related="related"
          @select="select"
        />
        <div
          v-else
          class="empty"
        >
          <h2 class="text-title-large">No ship selected</h2>
          <p class="muted">Choose a ship from the list to see its details here.</p>
        </div>
      </section>
    </div>
  </div>
</template>

<style scoped>
.title,
.layout {
  max-width: 1800px;
  margin: 0 auto;
}
.title {
  padding: 24px 24px 0;
}
.layout {
  display: grid;
  grid-template-columns: 320px minmax(250px, 1fr) minmax(440px, 2fr);
}
.pane {
  position: sticky;
  top: var(--v-layout-top);
  align-self: start;
  max-height: calc(100vh - var(--v-layout-top));
  overflow-y: auto;
}
.pane,
.results {
  padding: 20px 24px 40px;
  min-width: 0;
}
.results {
  padding-inline: 0;
}
.sorting {
  display: flex;
  gap: 4px;
  align-items: center;
  margin-bottom: 12px;
}
.list {
  list-style: none;
  margin: 0;
  padding: 0;
  display: grid;
  gap: 6px;
}
.list li {
  position: relative;
}
.star {
  position: absolute;
  top: 50%;
  right: 8px;
  transform: translateY(-50%);
}
.ship {
  display: flex;
  align-items: center;
  gap: 14px;
  width: 100%;
  padding: 8px 56px 8px 8px;
  border: 1px solid transparent;
  border-radius: 16px;
  background: rgb(var(--v-theme-surface));
  color: inherit;
  font: inherit;
  text-align: left;
  cursor: pointer;
}
.ship:hover {
  border-color: rgb(var(--v-theme-surface-variant));
}
.ship.active {
  border-color: rgb(var(--v-theme-primary));
  background: rgba(var(--v-theme-primary), 0.12);
}
.ship:focus-visible {
  outline: 2px solid rgb(var(--v-theme-primary));
  outline-offset: 2px;
}
.text {
  display: grid;
  min-width: 0;
}
.empty {
  padding: 18vh 16px;
  text-align: center;
}
@media (max-width: 1099px) {
  .layout {
    grid-template-columns: minmax(0, 1fr);
  }
  .title {
    padding: 16px 16px 0;
  }
  .pane {
    position: static;
    max-height: none;
  }
  .pane,
  .results {
    padding: 16px;
  }
  .list {
    max-height: 60vh;
    overflow-y: auto;
  }
  .details {
    scroll-margin-top: var(--v-layout-top);
  }
  .empty {
    padding: 32px 16px;
  }
}
</style>

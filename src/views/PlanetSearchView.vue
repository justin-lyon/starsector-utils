<script setup>
import { computed, ref, shallowRef, watch } from 'vue'
import { mdiFileSwapOutline, mdiPlus } from '@mdi/js'
import { isBlank, lightYears, searchSystems } from '../utils/search.js'
import { searchOptions } from '../utils/options.js'
import CampaignList from '../components/CampaignList.vue'
import PlanetRequest from '../components/PlanetRequest.vue'
import SystemCard from '../components/SystemCard.vue'

const PAGE = 30
const FLEET = 'fleet'

const save = shallowRef(null)
let nextKey = 1
const blankRequest = () => ({
  key: nextKey++,
  type: null,
  conditions: [],
  name: '',
  maxHazard: null,
  count: 1,
})
const requests = ref([blankRequest()])
const filters = ref({
  surveyedOnly: true,
  excludeColonizedPlanets: true,
  excludeColonizedSystems: true,
  showHidden: false,
})
const sortBy = ref('distance')
const origin = ref(FLEET)
const shown = ref(PAGE)

function load(data) {
  save.value = data
  origin.value = data.player?.position ? FLEET : null
}

const options = computed(() => searchOptions(save.value?.systems ?? []))
const planetCount = computed(
  () => save.value?.systems.reduce((n, s) => n + s.planets.length, 0) ?? 0,
)
const searching = computed(() => requests.value.some((r) => !isBlank(r)))

const origins = computed(() => {
  const systems = save.value.systems
    .filter((s) => s.position && !s.hidden)
    .map((s) => ({ title: s.name, value: s.id }))
    .sort((a, b) => a.title.localeCompare(b.title))
  const player = save.value.player
  if (!player?.position) return systems
  return [{ title: `Your fleet (${player.system ?? 'in hyperspace'})`, value: FLEET }, ...systems]
})
const originPoint = computed(() =>
  origin.value === FLEET
    ? save.value.player?.position
    : save.value.systems.find((s) => s.id === origin.value)?.position,
)

const found = computed(() =>
  searchSystems(save.value?.systems ?? [], requests.value, filters.value),
)
// When nothing is left, say how much the survey and colony switches are hiding.
const unfilteredCount = computed(() =>
  found.value.results.length
    ? 0
    : searchSystems(save.value?.systems ?? [], requests.value, {
        showHidden: filters.value.showHidden,
      }).results.length,
)
const results = computed(() => {
  const rows = found.value.results.map((r) => ({
    ...r,
    distance: lightYears(originPoint.value, r.system.position),
    hazard: Math.min(
      ...r.system.planets.filter((p) => r.matches.includes(p.id)).map((p) => p.hazard),
    ),
  }))
  const byName = (a, b) => a.system.name.localeCompare(b.system.name)
  const order = {
    distance: (a, b) => (a.distance ?? Infinity) - (b.distance ?? Infinity) || byName(a, b),
    hazard: (a, b) => a.hazard - b.hazard || (a.distance ?? 0) - (b.distance ?? 0) || byName(a, b),
    name: byName,
  }
  return rows.sort(order[sortBy.value])
})
watch(results, () => (shown.value = PAGE))

const askedConditions = computed(() => requests.value.flatMap((r) => r.conditions))
const plural = (n, word) => `${n.toLocaleString()} ${word}${n === 1 ? '' : 's'}`

function removeRequest(i) {
  requests.value.splice(i, 1)
  if (!requests.value.length) requests.value.push(blankRequest())
}
</script>

<template>
  <CampaignList
    v-if="!save"
    @opened="load"
  />

  <div v-else>
    <header class="page-header">
      <h1 class="text-headline-small">Planet Search</h1>
      <span class="muted text-body-medium">
        {{ save.character ? `${save.character}’s campaign · ` : ''
        }}{{ plural(save.systems.length, 'system') }}, {{ plural(planetCount, 'planet') }}
      </span>
      <v-spacer />
      <v-btn
        variant="tonal"
        color="primary"
        :prepend-icon="mdiFileSwapOutline"
        @click="save = null"
        >Change Campaign</v-btn
      >
    </header>

    <div class="layout">
      <section
        class="search"
        aria-label="Search"
      >
        <div class="mb-6">
          <v-switch
            v-model="filters.surveyedOnly"
            label="Limit to Surveyed Planets"
          />
          <v-switch
            v-model="filters.excludeColonizedPlanets"
            label="Exclude Colonized Planets"
          />
          <v-switch
            v-model="filters.excludeColonizedSystems"
            label="Exclude Colonized Systems"
          />
          <v-switch
            v-model="filters.showHidden"
            label="Include Hidden Story Systems (Spoilers)"
          />
        </div>

        <h2 class="text-title-large mb-1">Planets to find</h2>
        <p class="muted text-body-medium mb-4">Systems must contain all of these planets.</p>

        <PlanetRequest
          v-for="(request, i) in requests"
          :key="request.key"
          v-model="requests[i]"
          :number="i + 1"
          :options="options"
          :removable="requests.length > 1 || !isBlank(request)"
          @remove="removeRequest(i)"
        />
        <v-btn
          variant="tonal"
          color="primary"
          block
          :prepend-icon="mdiPlus"
          @click="requests.push(blankRequest())"
          >Add another planet</v-btn
        >
      </section>

      <section
        class="results"
        aria-label="Results"
      >
        <div
          v-if="!searching"
          class="empty"
        >
          <h2 class="text-title-large">Which planets are you looking for?</h2>
          <p class="muted">
            Pick a type, a condition or a name. Matching systems appear here as you go.
          </p>
        </div>

        <template v-else>
          <div class="toolbar">
            <h2
              class="text-title-large num"
              aria-live="polite"
            >
              {{ results.length ? plural(results.length, 'system') : 'No systems match' }}
            </h2>
            <v-spacer />
            <template v-if="results.length">
              <v-autocomplete
                v-model="origin"
                :items="origins"
                label="Distance from"
                density="compact"
                class="from"
              />
              <v-select
                v-model="sortBy"
                label="Sort by"
                density="compact"
                class="sort"
                :items="[
                  { title: 'Nearest', value: 'distance' },
                  { title: 'Lowest hazard', value: 'hazard' },
                  { title: 'Name', value: 'name' },
                ]"
              />
            </template>
          </div>

          <p
            v-if="!results.length && unfilteredCount"
            class="muted"
          >
            {{ plural(unfilteredCount, 'system') }} would match without the survey and colony
            limits. Turn off some of the switches to see
            {{ unfilteredCount === 1 ? 'it' : 'them' }}.
          </p>
          <p
            v-else-if="!results.length"
            class="muted"
          >
            No single system has all of these planets. Try removing a condition, choosing a lower
            grade, or searching for fewer planets.
          </p>
          <p
            v-if="found.hiddenCount"
            class="muted text-body-medium mb-4"
          >
            {{ plural(found.hiddenCount, 'hidden story system') }} also
            {{ found.hiddenCount === 1 ? 'matches' : 'match' }}.
          </p>

          <SystemCard
            v-for="r in results.slice(0, shown)"
            :key="r.system.id"
            :system="r.system"
            :matches="r.matches"
            :distance="r.distance"
            :asked="askedConditions"
          />
          <v-btn
            v-if="results.length > shown"
            variant="tonal"
            block
            @click="shown += PAGE"
          >
            Show {{ Math.min(PAGE, results.length - shown) }} more
          </v-btn>
        </template>
      </section>
    </div>
  </div>
</template>

<style scoped>
.page-header {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px 16px;
  max-width: 1400px;
  margin: 0 auto;
  padding: 24px 24px 0;
}
.layout {
  display: grid;
  grid-template-columns: 400px minmax(0, 1fr);
  max-width: 1400px;
  margin: 0 auto;
}
.search {
  position: sticky;
  top: var(--v-layout-top);
  align-self: start;
  max-height: calc(100vh - var(--v-layout-top));
  overflow-y: auto;
  padding: 24px;
}
.results {
  padding: 24px 24px 48px;
  min-width: 0;
}
.toolbar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 12px;
  margin-bottom: 16px;
  min-height: 40px;
}
.from {
  flex: 0 1 260px;
  min-width: 200px;
}
.sort {
  flex: 0 1 170px;
  min-width: 150px;
}
.empty {
  padding: 18vh 16px;
  text-align: center;
}
@media (max-width: 960px) {
  .page-header {
    padding: 16px 16px 0;
  }
  .layout {
    grid-template-columns: minmax(0, 1fr);
  }
  .search {
    position: static;
    max-height: none;
    padding: 16px 16px 0;
  }
  .results {
    padding: 24px 16px 48px;
  }
  .empty {
    padding: 32px 16px;
  }
}
</style>

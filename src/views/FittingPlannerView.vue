<script setup>
import { computed, onActivated, ref, useTemplateRef, watch } from 'vue'
import { useRouter } from 'vue-router'
import {
  mdiAlertOutline,
  mdiContentSaveOutline,
  mdiExportVariant,
  mdiImport,
  mdiPlaylistPlus,
} from '@mdi/js'
import { APP_NAME } from '../router/index.js'
import { findShip, fittingPath, savedPath, shipPath, ships } from '../utils/ships.js'
import { HULL_SIZES } from '../utils/shipSearch.js'
import {
  cleanFit,
  emptyFit,
  fitFromLoadout,
  fitProblems,
  isEmptyFit,
  isOtherVersion,
  loadoutsFor,
  pointsUsed,
  sameFit,
} from '../utils/fitting.js'
import { useFitting } from '../composables/useFitting.js'
import { useSavedFittingsStore } from '../stores/savedFittings.js'
import { startup } from '../utils/startup.js'
import AddToFleetDialog from '../components/AddToFleetDialog.vue'
import ExportFittingsDialog from '../components/ExportFittingsDialog.vue'
import ImportFittingsDialog from '../components/ImportFittingsDialog.vue'
import NoticeBar from '../components/NoticeBar.vue'
import SaveFittingDialog from '../components/SaveFittingDialog.vue'
import FittingFighters from '../components/FittingFighters.vue'
import FittingHullmods from '../components/FittingHullmods.vue'
import FittingWeapons from '../components/FittingWeapons.vue'
import FluxPanel from '../components/FluxPanel.vue'
import ShipSlotMap from '../components/ShipSlotMap.vue'
import { selectText } from '../utils/selectText.js'

const props = defineProps({
  slug: { type: String, default: undefined },
  savedId: { type: String, default: undefined },
})
const router = useRouter()

const ship = computed(() => (props.slug ? findShip(props.slug) : null))
const fit = useFitting(ship)
const showHidden = ref(false)
const activeSlot = ref(null)
const weaponMounts = useTemplateRef('weaponMounts')

const shipChoices = computed(() =>
  ships
    .filter((s) => showHidden.value || !s.hidden || s.id === ship.value?.id)
    .map((s) => ({
      title: s.name,
      value: s.slug,
      props: { subtitle: `${HULL_SIZES[s.size]} · ${s.tech}` },
    })),
)
const chooseShip = (slug) => slug && router.push(fittingPath({ slug }))

const presets = computed(() =>
  loadoutsFor(ship.value).map((l) => ({ title: l.name || 'Default', value: l.id })),
)
function loadPreset(id) {
  const preset = loadoutsFor(ship.value).find((l) => l.id === id)
  if (preset)
    replaceFit(fitFromLoadout(ship.value, preset), `Loaded the ${preset.name || 'Default'} preset.`)
}

// ---- Saved fittings ----

const savedFittings = useSavedFittingsStore()
const notice = ref(null)
const saving = ref(false)
const exporting = ref(false)
const importing = ref(false)

const savedAs = computed(() =>
  ship.value && fit.value.name ? savedFittings.findNamed(ship.value.id, fit.value.name) : null,
)
const unchanged = computed(
  () => savedAs.value && sameFit(cleanFit(ship.value, savedAs.value.fit), fit.value),
)

/** Swap in another fit. If that would lose work that isn't saved anywhere, offer to undo it. */
function replaceFit(next, text) {
  const old = JSON.parse(JSON.stringify(fit.value))
  const on = ship.value
  const kept =
    isEmptyFit(old) ||
    sameFit(old, next) ||
    savedFittings.list.some((s) => s.shipId === on.id && sameFit(cleanFit(on, s.fit), old))
  fit.value = next
  const undo = () => {
    if (ship.value === on) fit.value = old
  }
  notice.value = kept ? { text } : { text, action: 'Undo', run: undo }
}

// A link with ?saved=id opens that fitting. The id then leaves the address, so a refresh keeps later edits.
watch(
  [() => props.savedId, ship],
  ([id, on]) => {
    if (!id || !on) return
    const entry = savedFittings.find(id)
    if (entry?.shipId === on.id)
      replaceFit({ ...cleanFit(on, entry.fit), name: entry.name }, `Opened “${entry.name}”.`)
    else notice.value = { text: 'That fitting is no longer saved.' }
    router.replace(fittingPath(on)).then(() => setTitle())
  },
  { immediate: true },
)

function onImported({ added, existing, message }) {
  const [one, ...more] = [...added, ...existing]
  const on = ships.find((s) => s.id === one.shipId)
  notice.value = {
    text: message,
    action: more.length ? 'View' : 'Open',
    run: () => router.push(more.length ? '/fittings' : savedPath(on, one.id)),
  }
}
function onSaved(entry) {
  fit.value.name = entry.name
  fit.value.gameVersion = entry.fit.gameVersion
  if (savingForFleet.value) return chooseFleet(entry)
  notice.value = {
    text: `Saved “${entry.name}”.`,
    action: 'View Saved',
    run: () => router.push('/fittings'),
  }
}

// Fleets hold saved fittings, so one with changes is saved first.
const savingForFleet = ref(false)
const addingToFleet = ref(false)
const forFleet = ref(null)
function chooseFleet(entry) {
  forFleet.value = entry
  addingToFleet.value = true
}
function addToFleet() {
  if (unchanged.value) return chooseFleet(savedAs.value)
  savingForFleet.value = true
  saving.value = true
}
watch(saving, (now) => now || (savingForFleet.value = false))
const onAddedToFleet = ({ fleet, message }) =>
  (notice.value = {
    text: message,
    action: 'View Fleet',
    run: () => router.push(`/fleets/${fleet.id}`),
  })

const points = computed(() => pointsUsed(ship.value, fit.value))
const left = computed(() => ship.value.stats.ordnancePoints - points.value.total)
const problems = computed(() => fitProblems(ship.value, fit.value))

const setTitle = () =>
  (document.title = `${ship.value ? `${ship.value.name} Fitting` : 'Fitting Planner'} · ${APP_NAME}`)
watch(ship, () => ((activeSlot.value = null), setTitle()), { immediate: true })
onActivated(setTitle)
</script>

<template>
  <div class="page">
    <h1 class="text-headline-small mb-4">Fitting Planner</h1>

    <div
      class="layout"
      :class="{ choosing: !ship }"
    >
      <aside class="side">
        <v-autocomplete
          :model-value="ship ? slug : null"
          :items="shipChoices"
          label="Ship"
          placeholder="Choose a ship"
          persistent-placeholder
          @click="selectText"
          @focusin="selectText"
          @update:model-value="chooseShip"
        />
        <v-switch
          v-model="showHidden"
          class="mt-2"
          label="Include Hidden Codex Items (Spoilers)"
        />

        <template v-if="ship">
          <ShipSlotMap
            class="mt-3"
            :ship="ship"
            :filled="fit.weapons"
            :active="activeSlot"
            @pick="(id) => weaponMounts.goTo(id)"
          />
          <p class="mt-3">
            <span class="text-title-medium">{{ ship.name }}</span>
            <span class="muted"> · {{ ship.designation }} · </span>
            <router-link
              :to="shipPath(ship)"
              class="link"
              >Ship page</router-link
            >
          </p>

          <section
            class="mt-4"
            aria-label="Ordnance points"
          >
            <div class="between">
              <h2 class="text-title-medium">Ordnance Points</h2>
              <span
                class="num"
                :class="{ over: left < 0 }"
                >{{ points.total }} / {{ ship.stats.ordnancePoints }}</span
              >
            </div>
            <v-progress-linear
              class="my-2"
              :model-value="(points.total / ship.stats.ordnancePoints) * 100"
              :color="left < 0 ? 'error' : 'primary'"
              height="8"
              rounded
              aria-hidden="true"
            />
            <p
              class="text-body-medium"
              :class="left < 0 ? 'over' : 'muted'"
            >
              {{ left < 0 ? `${-left} over budget` : `${left} left` }}
            </p>
            <p
              v-if="left < 0"
              class="muted text-body-small mt-1"
              role="status"
            >
              It can’t be saved, exported or added to a fleet until it’s within budget.
            </p>
          </section>

          <FluxPanel
            v-model="fit"
            class="mt-5"
            :ship="ship"
          />
        </template>
      </aside>

      <div
        v-if="!ship"
        class="empty"
      >
        <h2 class="text-title-large">
          {{ slug ? 'Ship not found' : 'Which ship are you fitting?' }}
        </h2>
        <p class="muted">
          {{
            slug
              ? 'There’s no ship at this address. Choose one from the list instead.'
              : 'Choose a ship to fit its weapons, fighters and hullmods.'
          }}
        </p>
        <div class="actions start mt-4">
          <v-btn
            to="/fittings"
            variant="tonal"
            color="primary"
            >Fittings</v-btn
          >
          <v-btn
            variant="text"
            color="primary"
            :prepend-icon="mdiImport"
            @click="importing = true"
            >Import</v-btn
          >
        </div>
      </div>

      <div
        v-else
        class="main"
      >
        <div class="actions">
          <v-autocomplete
            v-if="presets.length"
            :key="ship.id"
            :items="presets"
            label="Load Preset"
            placeholder="Choose a loadout from the game"
            persistent-placeholder
            density="compact"
            class="preset"
            @click="selectText"
            @focusin="selectText"
            @update:model-value="loadPreset"
          />
          <v-btn
            variant="tonal"
            color="primary"
            :prepend-icon="mdiContentSaveOutline"
            :disabled="left < 0"
            @click="saving = true"
            >Save</v-btn
          >
          <v-btn
            variant="text"
            color="primary"
            :prepend-icon="mdiPlaylistPlus"
            :disabled="left < 0"
            @click="addToFleet"
            >Add to Fleet</v-btn
          >
          <v-btn
            variant="text"
            color="primary"
            :prepend-icon="mdiExportVariant"
            :disabled="left < 0"
            @click="exporting = true"
            >Export</v-btn
          >
          <v-btn
            variant="text"
            color="primary"
            :prepend-icon="mdiImport"
            @click="importing = true"
            >Import</v-btn
          >
          <v-btn
            variant="text"
            color="primary"
            @click="replaceFit(emptyFit(), 'Cleared the fitting.')"
            >Clear Fitting</v-btn
          >
        </div>
        <p class="muted text-body-medium mb-5">
          <template v-if="savedAs">{{
            unchanged ? `Saved as “${savedAs.name}”.` : `Unsaved changes to “${savedAs.name}”.`
          }}</template>
          <template v-else>Not saved yet.</template>
          <router-link
            to="/fittings"
            class="link ml-1"
            >View Fittings</router-link
          >
        </p>

        <v-alert
          v-if="isOtherVersion(fit)"
          color="secondary"
          :icon="mdiAlertOutline"
          variant="tonal"
          class="mb-6"
          role="status"
        >
          This fitting was made for Starsector {{ fit.gameVersion }}, and you have
          {{ startup.gameVersion }}. Costs and stats may have changed, and anything no longer in the
          game is left out. When you’re happy with it, save it to mark it as up to date.
        </v-alert>

        <v-alert
          v-if="problems.length"
          type="error"
          variant="tonal"
          class="mb-6"
          role="status"
        >
          <p
            v-for="p in problems"
            :key="p"
          >
            {{ p }}
          </p>
        </v-alert>

        <FittingWeapons
          ref="weaponMounts"
          v-model="fit"
          v-model:active="activeSlot"
          class="mb-8"
          :ship="ship"
          :show-hidden="showHidden"
        />
        <FittingFighters
          v-model="fit"
          class="mb-8"
          :ship="ship"
          :show-hidden="showHidden"
        />
        <FittingHullmods
          v-model="fit"
          :ship="ship"
          :show-hidden="showHidden"
        />
      </div>
    </div>

    <SaveFittingDialog
      v-if="ship"
      v-model="saving"
      :ship="ship"
      :fit="fit"
      :reason="savingForFleet ? 'Save this fitting first, then choose a fleet for it.' : undefined"
      @saved="onSaved"
    />
    <AddToFleetDialog
      v-model="addingToFleet"
      :fitting="forFleet"
      @added="onAddedToFleet"
    />
    <ExportFittingsDialog
      v-if="ship"
      v-model="exporting"
      :fittings="[{ name: fit.name || `${ship.name} Fitting`, shipId: ship.id, fit }]"
    />
    <ImportFittingsDialog
      v-model="importing"
      @imported="onImported"
    />
    <NoticeBar v-model="notice" />
  </div>
</template>

<style scoped>
.page {
  max-width: 1400px;
  margin: 0 auto;
  padding: 24px 24px 48px;
}
.layout {
  display: grid;
  grid-template-columns: 380px minmax(0, 1fr);
  gap: 32px;
}
.side {
  position: sticky;
  top: calc(var(--v-layout-top) + 16px);
  align-self: start;
  max-height: calc(100vh - var(--v-layout-top) - 32px);
  overflow-y: auto;
  padding: 6px 8px 6px 0;
}
.between {
  display: flex;
  justify-content: space-between;
  gap: 12px;
}
.over {
  color: rgb(var(--v-theme-error));
  font-weight: 500;
}
.link {
  color: rgb(var(--v-theme-primary));
}
.actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px 12px;
  margin-bottom: 10px;
}
.start {
  justify-content: center;
}
.preset {
  flex: 0 1 360px;
  min-width: 220px;
}
.empty {
  padding: 12vh 16px;
  text-align: center;
}
@media (max-width: 960px) {
  .page {
    padding: 16px 16px 40px;
  }
  .layout {
    grid-template-columns: minmax(0, 1fr);
  }
  .side {
    position: static;
    max-height: none;
    padding-right: 0;
  }
  .empty {
    padding: 32px 16px;
  }
}
</style>

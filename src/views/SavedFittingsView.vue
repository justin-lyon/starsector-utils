<script setup>
import { computed, ref } from 'vue'
import { mdiAlertOutline, mdiDeleteOutline, mdiExportVariant, mdiImport, mdiPencilOutline } from '@mdi/js'
import { useSavedFittings } from '../composables/useSavedFittings.js'
import { vItemInfo } from '../composables/useItemInfo.js'
import { MAX_NAME, hullmodById } from '../utils/fitting.js'
import { SAVED_SORTS, blankSavedFilters, describeSaved, savedOptions, searchSaved, sortSaved, tally } from '../utils/savedSearch.js'
import { savedPath } from '../utils/ships.js'
import { startup } from '../utils/startup.js'
import { HULL_SIZES } from '../utils/shipSearch.js'
import ExportFittingsDialog from '../components/ExportFittingsDialog.vue'
import ImportFittingsDialog from '../components/ImportFittingsDialog.vue'
import NoticeBar from '../components/NoticeBar.vue'
import ShipImage from '../components/ShipImage.vue'

const { saved, findNamed, rename, remove, restore } = useSavedFittings()

const filters = ref(blankSavedFilters())
const sortBy = ref('savedAt')
const notice = ref(null)

const all = computed(() => saved.value.map(describeSaved).filter(Boolean))
const unknown = computed(() => saved.value.length - all.value.length)
const options = computed(() => savedOptions(all.value))
const results = computed(() => sortSaved(searchSaved(all.value, filters.value), sortBy.value))
const filtered = computed(() => Boolean(filters.value.text || filters.value.hulls.length || filters.value.hullmods.length))
const plural = (n, word) => `${n} ${word}${n === 1 ? '' : 's'}`

const importing = ref(false)
const exporting = ref(false)
const toExport = ref([])
function openExport(list) {
  toExport.value = list
  exporting.value = true
}

async function tryTo(action) {
  try {
    await action()
  } catch (err) {
    notice.value = { text: err.message }
  }
}
const removeWithUndo = (item) =>
  tryTo(async () => {
    const entry = saved.value.find((s) => s.id === item.id)
    await remove(item.id)
    notice.value = { text: `Deleted “${item.name}”.`, action: 'Undo', run: () => tryTo(() => restore(entry)) }
  })

const renaming = ref(null)
const newName = ref('')
const renameError = ref('')
function startRename(item) {
  renaming.value = item
  newName.value = item.name
  renameError.value = ''
}
async function finishRename() {
  const name = newName.value?.trim()
  const item = renaming.value
  if (!name) return (renameError.value = 'Give the fitting a name.')
  const other = findNamed(item.shipId, name)
  if (other && other.id !== item.id) return (renameError.value = `Another ${item.ship.name} fitting already has this name.`)
  try {
    await rename(item.id, name)
    renaming.value = null
  } catch (err) {
    renameError.value = err.message
  }
}

const weaponText = (item) => tally([...item.weapons, ...item.wings].map((w) => w.name)).map(([name, n]) => (n > 1 ? `${n} × ${name}` : name)).join(', ')
const addedMods = (item) => [...item.fit.sMods.map((id) => ({ id, builtIn: true })), ...item.fit.hullmods.map((id) => ({ id, builtIn: false }))]
</script>

<template>
  <div class="page">
    <div class="head">
      <h1 class="text-headline-small">Fittings</h1>
      <div class="buttons">
        <v-btn variant="tonal" color="primary" :prepend-icon="mdiImport" @click="importing = true">Import</v-btn>
        <v-btn v-if="results.length" variant="tonal" color="primary" :prepend-icon="mdiExportVariant" @click="openExport(results)">
          {{ filtered ? `Export These ${results.length}` : 'Export All' }}
        </v-btn>
      </div>
    </div>

    <div v-if="!all.length" class="empty">
      <h2 class="text-title-large">No saved fittings yet</h2>
      <p class="muted mb-4">Fit a ship and choose Save, or import a string someone shared.</p>
      <v-btn to="/fitting-planner" variant="tonal" color="primary">Open Fitting Planner</v-btn>
    </div>

    <template v-else>
      <div class="filters">
        <v-text-field v-model="filters.text" label="Search" placeholder="Name, hull, weapon or hullmod" persistent-placeholder clearable autocomplete="off" />
        <v-autocomplete v-model="filters.hulls" label="Hull" :items="options.hulls" multiple chips closable-chips clear-on-select />
        <v-autocomplete v-model="filters.hullmods" label="Has Hullmods" :items="options.hullmods" multiple chips closable-chips clear-on-select />
        <v-select v-model="sortBy" label="Sort by" :items="SAVED_SORTS" />
      </div>
      <div class="count">
        <h2 class="text-title-medium num" aria-live="polite">{{ results.length ? plural(results.length, 'fitting') : 'No fittings match' }}</h2>
        <v-btn v-if="filtered" variant="text" color="primary" size="small" @click="filters = blankSavedFilters()">Reset</v-btn>
      </div>

      <ul class="list">
        <li v-for="item in results" :key="item.id" class="card">
          <router-link :to="savedPath(item.ship, item.id)" class="main">
            <ShipImage :ship="item.ship" :size="84" />
            <div class="text">
              <h3 class="text-title-medium">{{ item.name }}</h3>
              <p class="muted text-body-medium">{{ item.ship.name }} · {{ HULL_SIZES[item.ship.size] }}</p>
              <p class="text-body-medium num">
                <span :class="{ over: item.points > item.ship.stats.ordnancePoints }">{{ item.points }} / {{ item.ship.stats.ordnancePoints }} OP</span>
                <span class="muted"> · {{ plural(item.fit.capacitors, 'capacitor') }} · {{ plural(item.fit.vents, 'vent') }}</span>
              </p>
            </div>
          </router-link>
          <div class="body">
            <p v-if="weaponText(item)" class="muted text-body-small">{{ weaponText(item) }}</p>
            <div v-if="addedMods(item).length" class="chips">
              <v-chip v-for="m in addedMods(item)" :key="m.id" v-item-info="{ kind: 'hullmod', ship: item.ship, fit: item.fit, ...m }" size="small" label :variant="m.builtIn ? 'tonal' : 'outlined'" :color="m.builtIn ? 'secondary' : undefined">
                {{ hullmodById.get(m.id).name }}<template v-if="m.builtIn"> (built in)</template>
              </v-chip>
            </div>
            <p v-if="item.problems.length" class="over text-body-small">{{ item.problems.join(' ') }}</p>
            <p v-if="item.otherVersion" class="version text-body-small">
              <v-icon :icon="mdiAlertOutline" size="18" />
              <span>Made for Starsector {{ item.fit.gameVersion }}. You have {{ startup.gameVersion }}.</span>
            </p>
            <p v-else class="muted text-body-small">{{ item.fit.gameVersion ? `Starsector ${item.fit.gameVersion}` : 'Game version not recorded' }}</p>
          </div>
          <div class="tools">
            <v-btn :to="savedPath(item.ship, item.id)" variant="text" color="primary" size="small">Open</v-btn>
            <v-spacer />
            <v-btn :icon="mdiPencilOutline" variant="text" size="small" title="Rename" :aria-label="`Rename ${item.name}`" @click="startRename(item)" />
            <v-btn :icon="mdiExportVariant" variant="text" size="small" title="Export" :aria-label="`Export ${item.name}`" @click="openExport([item])" />
            <v-btn :icon="mdiDeleteOutline" variant="text" size="small" title="Delete" :aria-label="`Delete ${item.name}`" @click="removeWithUndo(item)" />
          </div>
        </li>
      </ul>
    </template>
    <p v-if="unknown" class="muted text-body-medium mt-4">{{ plural(unknown, 'saved fitting') }} can’t be shown because the ship isn’t in your game data.</p>

    <ImportFittingsDialog v-model="importing" @imported="({ message }) => (notice = { text: message })" />
    <ExportFittingsDialog v-model="exporting" :fittings="toExport" />
    <v-dialog :model-value="Boolean(renaming)" max-width="460" @update:model-value="renaming = null">
      <v-card rounded="xl" class="pa-2">
        <form @submit.prevent="finishRename">
          <v-card-title>Rename Fitting</v-card-title>
          <v-card-text>
            <v-text-field v-model="newName" label="Name" autofocus autocomplete="off" :maxlength="MAX_NAME" :error-messages="renameError" @update:model-value="renameError = ''" />
          </v-card-text>
          <v-card-actions>
            <v-spacer />
            <v-btn variant="text" @click="renaming = null">Cancel</v-btn>
            <v-btn type="submit" variant="tonal" color="primary">Rename</v-btn>
          </v-card-actions>
        </form>
      </v-card>
    </v-dialog>
    <NoticeBar v-model="notice" />
  </div>
</template>

<style scoped>
.page { max-width: 1400px; margin: 0 auto; padding: 24px 24px 48px; }
.head { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 12px; margin-bottom: 20px; }
.buttons { display: flex; gap: 8px; }
.filters { display: grid; grid-template-columns: 1.3fr 1fr 1.3fr 180px; gap: 12px; align-items: start; }
.count { display: flex; align-items: center; gap: 8px; min-height: 32px; margin: 18px 0 12px; }
.list { list-style: none; margin: 0; padding: 0; display: grid; grid-template-columns: repeat(auto-fill, minmax(min(100%, 380px), 1fr)); gap: 14px; }
.card { display: flex; flex-direction: column; border: 1px solid rgba(var(--v-theme-surface-variant), 0.6); border-radius: 20px; background: rgb(var(--v-theme-surface)); }
.main { display: flex; align-items: center; gap: 16px; padding: 16px 16px 8px; border-radius: 20px; color: inherit; text-decoration: none; }
.main:hover h3 { text-decoration: underline; }
.main:focus-visible { outline: 2px solid rgb(var(--v-theme-primary)); outline-offset: -2px; }
.text { min-width: 0; overflow-wrap: anywhere; }
.body { flex: 1; display: grid; align-content: start; gap: 10px; padding: 4px 16px 8px; }
.chips { display: flex; flex-wrap: wrap; gap: 6px; }
.tools { display: flex; align-items: center; padding: 4px 8px 8px; }
.version { display: flex; gap: 6px; align-items: center; color: rgb(var(--v-theme-secondary)); }
.over { color: rgb(var(--v-theme-error)); }
.empty { padding: 12vh 16px; text-align: center; }
@media (max-width: 960px) {
  .page { padding: 16px 16px 40px; }
  .filters { grid-template-columns: minmax(0, 1fr); }
}
</style>

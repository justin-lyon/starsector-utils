<script setup>
import { computed, ref } from 'vue'
import { useRouter } from 'vue-router'
import {
  mdiDeleteOutline,
  mdiExportVariant,
  mdiImport,
  mdiPencilOutline,
  mdiPlaylistPlus,
} from '@mdi/js'
import { useSavedFittingsStore } from '../stores/savedFittings.js'
import { MAX_NAME } from '../utils/fitting.js'
import {
  SAVED_SORTS,
  blankSavedFilters,
  describeSaved,
  savedOptions,
  searchSaved,
  sortSaved,
} from '../utils/savedSearch.js'
import AddToFleetDialog from '../components/AddToFleetDialog.vue'
import ExportFittingsDialog from '../components/ExportFittingsDialog.vue'
import FittingCard from '../components/FittingCard.vue'
import ImportFittingsDialog from '../components/ImportFittingsDialog.vue'
import NoticeBar from '../components/NoticeBar.vue'

const savedFittings = useSavedFittingsStore()

const filters = ref(blankSavedFilters())
const sortBy = ref('savedAt')
const notice = ref(null)

const all = computed(() => savedFittings.list.map(describeSaved).filter(Boolean))
// Ones over budget can't be exported or added to a fleet.
const exportable = computed(() => results.value.filter((s) => !s.over))
const unknown = computed(() => savedFittings.list.length - all.value.length)
const options = computed(() => savedOptions(all.value))
const results = computed(() => sortSaved(searchSaved(all.value, filters.value), sortBy.value))
const filtered = computed(() =>
  Boolean(filters.value.text || filters.value.hulls.length || filters.value.hullmods.length),
)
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
    const undo = await savedFittings.remove(item.id)
    notice.value = { text: `Deleted “${item.name}”.`, action: 'Undo', run: () => tryTo(undo) }
  })

const router = useRouter()
const addingToFleet = ref(false)
const forFleet = ref(null)
function openAddToFleet(item) {
  forFleet.value = item
  addingToFleet.value = true
}
const onAddedToFleet = ({ fleet, message }) =>
  (notice.value = {
    text: message,
    action: 'View Fleet',
    run: () => router.push(`/fleets/${fleet.id}`),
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
  const other = savedFittings.findNamed(item.shipId, name)
  if (other && other.id !== item.id)
    return (renameError.value = `Another ${item.ship.name} fitting already has this name.`)
  try {
    await savedFittings.rename(item.id, name)
    renaming.value = null
  } catch (err) {
    renameError.value = err.message
  }
}
</script>

<template>
  <div class="page">
    <div class="head">
      <h1 class="text-headline-small">Fittings</h1>
      <div class="buttons">
        <v-btn
          variant="tonal"
          color="primary"
          :prepend-icon="mdiImport"
          @click="importing = true"
          >Import</v-btn
        >
        <v-btn
          v-if="exportable.length"
          variant="tonal"
          color="primary"
          :prepend-icon="mdiExportVariant"
          @click="openExport(exportable)"
        >
          {{ filtered ? `Export These ${exportable.length}` : 'Export All' }}
        </v-btn>
      </div>
    </div>

    <div
      v-if="!all.length"
      class="empty"
    >
      <h2 class="text-title-large">No saved fittings yet</h2>
      <p class="muted mb-4">Fit a ship and choose Save, or import a string someone shared.</p>
      <v-btn
        to="/fitting-planner"
        variant="tonal"
        color="primary"
        >Open Fitting Planner</v-btn
      >
    </div>

    <template v-else>
      <div class="filters">
        <v-text-field
          v-model="filters.text"
          label="Search"
          placeholder="Name, hull, weapon or hullmod"
          persistent-placeholder
          clearable
          autocomplete="off"
        />
        <v-autocomplete
          v-model="filters.hulls"
          label="Hull"
          :items="options.hulls"
          multiple
          chips
          closable-chips
          clear-on-select
        />
        <v-autocomplete
          v-model="filters.hullmods"
          label="Has Hullmods"
          :items="options.hullmods"
          multiple
          chips
          closable-chips
          clear-on-select
        />
        <v-select
          v-model="sortBy"
          label="Sort by"
          :items="SAVED_SORTS"
        />
      </div>
      <div class="count">
        <h2
          class="text-title-medium num"
          aria-live="polite"
        >
          {{ results.length ? plural(results.length, 'fitting') : 'No fittings match' }}
        </h2>
        <v-btn
          v-if="filtered"
          variant="text"
          color="primary"
          size="small"
          @click="filters = blankSavedFilters()"
          >Reset</v-btn
        >
      </div>

      <ul class="list">
        <FittingCard
          v-for="item in results"
          :key="item.id"
          :item="item"
        >
          <v-btn
            :icon="mdiPlaylistPlus"
            variant="text"
            size="small"
            title="Add to Fleet"
            :aria-label="`Add ${item.name} to a fleet`"
            :disabled="item.over > 0"
            @click="openAddToFleet(item)"
          />
          <v-btn
            :icon="mdiPencilOutline"
            variant="text"
            size="small"
            title="Rename"
            :aria-label="`Rename ${item.name}`"
            @click="startRename(item)"
          />
          <v-btn
            :icon="mdiExportVariant"
            variant="text"
            size="small"
            title="Export"
            :aria-label="`Export ${item.name}`"
            :disabled="item.over > 0"
            @click="openExport([item])"
          />
          <v-btn
            :icon="mdiDeleteOutline"
            variant="text"
            size="small"
            title="Delete"
            :aria-label="`Delete ${item.name}`"
            @click="removeWithUndo(item)"
          />
        </FittingCard>
      </ul>
    </template>
    <p
      v-if="unknown"
      class="muted text-body-medium mt-4"
    >
      {{ plural(unknown, 'saved fitting') }} can’t be shown because the ship isn’t in your game
      data.
    </p>

    <ImportFittingsDialog
      v-model="importing"
      @imported="(result) => (notice = result.fleet ? result.notice : { text: result.notice.text })"
    />
    <ExportFittingsDialog
      v-model="exporting"
      :fittings="toExport"
    />
    <AddToFleetDialog
      v-model="addingToFleet"
      :fitting="forFleet"
      @added="onAddedToFleet"
    />
    <v-dialog
      :model-value="Boolean(renaming)"
      max-width="460"
      @update:model-value="renaming = null"
    >
      <v-card
        rounded="xl"
        class="pa-2"
      >
        <form @submit.prevent="finishRename">
          <v-card-title>Rename Fitting</v-card-title>
          <v-card-text>
            <v-text-field
              v-model="newName"
              label="Name"
              autofocus
              autocomplete="off"
              :maxlength="MAX_NAME"
              :error-messages="renameError"
              @update:model-value="renameError = ''"
            />
          </v-card-text>
          <v-card-actions>
            <v-spacer />
            <v-btn
              variant="text"
              @click="renaming = null"
              >Cancel</v-btn
            >
            <v-btn
              type="submit"
              variant="tonal"
              color="primary"
              >Rename</v-btn
            >
          </v-card-actions>
        </form>
      </v-card>
    </v-dialog>
    <NoticeBar v-model="notice" />
  </div>
</template>

<style scoped>
.page {
  max-width: 1400px;
  margin: 0 auto;
  padding: 24px 24px 48px;
}
.head {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  margin-bottom: 20px;
}
.buttons {
  display: flex;
  gap: 8px;
}
.filters {
  display: grid;
  grid-template-columns: 1.3fr 1fr 1.3fr 180px;
  gap: 12px;
  align-items: start;
}
.count {
  display: flex;
  align-items: center;
  gap: 8px;
  min-height: 32px;
  margin: 18px 0 12px;
}
.list {
  list-style: none;
  margin: 0;
  padding: 0;
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(min(100%, 380px), 1fr));
  gap: 14px;
}
.empty {
  padding: 12vh 16px;
  text-align: center;
}
@media (max-width: 960px) {
  .page {
    padding: 16px 16px 40px;
  }
  .filters {
    grid-template-columns: minmax(0, 1fr);
  }
}
</style>

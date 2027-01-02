<script setup>
import { computed, ref, useTemplateRef } from 'vue'
import { useRouter } from 'vue-router'
import { mdiDeleteOutline, mdiExportVariant, mdiImport, mdiPencilOutline, mdiPlus } from '@mdi/js'
import { useSortable } from '../composables/useSortable.js'
import { useFleetsStore } from '../stores/fleets.js'
import { useSavedFittingsStore } from '../stores/savedFittings.js'
import { fleetItems, fleetSummary, overNames } from '../utils/savedSearch.js'
import DragHandle from '../components/DragHandle.vue'
import ExportFittingsDialog from '../components/ExportFittingsDialog.vue'
import FleetDialog from '../components/FleetDialog.vue'
import ImportFittingsDialog from '../components/ImportFittingsDialog.vue'
import NoticeBar from '../components/NoticeBar.vue'
import ShipImage from '../components/ShipImage.vue'

const MAX_PICTURES = 6

const router = useRouter()
const fleets = useFleetsStore()
const savedFittings = useSavedFittingsStore()
const notice = ref(null)

const cards = computed(() =>
  fleets.list.map((fleet) => {
    const items = fleetItems(fleet, savedFittings.find)
    return { ...fleet, items, over: overNames(items) }
  }),
)

const importing = ref(false)
const exporting = ref(false)
const exported = ref(null)
function openExport(fleet) {
  exported.value = fleet
  exporting.value = true
}

const editing = ref(false)
const edited = ref(null)
function edit(fleet) {
  edited.value = fleet
  editing.value = true
}
// A new fleet opens, ready for its first fitting.
const onSaved = (fleet) => edited.value || router.push(`/fleets/${fleet.id}`)

async function tryTo(action) {
  try {
    await action()
  } catch (err) {
    notice.value = { text: err.message }
  }
}
const removeWithUndo = (fleet) =>
  tryTo(async () => {
    const undo = await fleets.remove(fleet.id)
    notice.value = {
      text: `Deleted “${fleet.name}”. Its fittings are still saved.`,
      action: 'Undo',
      run: () => tryTo(undo),
    }
  })

const { move, moved } = useSortable(useTemplateRef('list'), cards, (order) =>
  tryTo(() => fleets.reorderFleets(order)),
)
</script>

<template>
  <div class="page">
    <div class="head">
      <h1 class="text-headline-small">Fleets</h1>
      <div
        v-if="cards.length"
        class="buttons"
      >
        <v-btn
          variant="tonal"
          color="primary"
          :prepend-icon="mdiImport"
          @click="importing = true"
          >Import</v-btn
        >
        <v-btn
          variant="tonal"
          color="primary"
          :prepend-icon="mdiPlus"
          @click="edit(null)"
          >New Fleet</v-btn
        >
      </div>
    </div>

    <div
      v-if="!cards.length"
      class="empty"
    >
      <h2 class="text-title-large mb-1">No fleets yet</h2>
      <p class="muted mb-4">
        A fleet is a named group of your saved fittings. You can also import one someone shared.
      </p>
      <v-btn
        variant="tonal"
        color="primary"
        :prepend-icon="mdiPlus"
        @click="edit(null)"
        >New Fleet</v-btn
      >
      <v-btn
        variant="text"
        color="primary"
        class="ml-2"
        :prepend-icon="mdiImport"
        @click="importing = true"
        >Import</v-btn
      >
    </div>

    <ul
      v-else
      ref="list"
      class="list"
      :class="{ sortable: cards.length > 1 }"
    >
      <li
        v-for="(fleet, index) in cards"
        :key="fleet.id"
        class="card"
      >
        <router-link
          :to="`/fleets/${fleet.id}`"
          class="main"
        >
          <h2 class="text-title-large">{{ fleet.name }}</h2>
          <p class="muted text-body-medium num">{{ fleetSummary(fleet.items) }}</p>
          <p
            v-if="fleet.over"
            class="over text-body-medium"
          >
            Can’t be exported while over budget: {{ fleet.over }}
          </p>
          <p
            v-if="fleet.description"
            class="description text-body-medium"
          >
            {{ fleet.description }}
          </p>
          <div
            v-if="fleet.items.length"
            class="pictures"
          >
            <span
              v-for="item in fleet.items.slice(0, MAX_PICTURES)"
              :key="item.id"
              class="picture"
            >
              <ShipImage
                :ship="item.ship"
                :size="48"
              />
              <span
                v-if="item.count > 1"
                class="text-body-medium num"
                >× {{ item.count }}</span
              >
            </span>
            <span
              v-if="fleet.items.length > MAX_PICTURES"
              class="muted text-body-medium num"
              >+ {{ fleet.items.length - MAX_PICTURES }} more</span
            >
          </div>
        </router-link>
        <DragHandle
          v-if="cards.length > 1"
          class="corner"
          :name="fleet.name"
          @move="(step) => move(index, index + step)"
        />
        <div class="tools">
          <v-btn
            :to="`/fleets/${fleet.id}`"
            variant="text"
            color="primary"
            size="small"
            >Open</v-btn
          >
          <v-spacer />
          <v-btn
            :icon="mdiPencilOutline"
            variant="text"
            size="small"
            title="Edit"
            :aria-label="`Edit ${fleet.name}`"
            @click="edit(fleet)"
          />
          <v-btn
            :icon="mdiExportVariant"
            variant="text"
            size="small"
            title="Export"
            :aria-label="`Export ${fleet.name}`"
            :disabled="!fleet.items.length || Boolean(fleet.over)"
            @click="openExport(fleet)"
          />
          <v-btn
            :icon="mdiDeleteOutline"
            variant="text"
            size="small"
            title="Delete"
            :aria-label="`Delete ${fleet.name}`"
            @click="removeWithUndo(fleet)"
          />
        </div>
      </li>
    </ul>
    <p
      class="d-sr-only"
      role="status"
    >
      {{ moved }}
    </p>

    <FleetDialog
      v-model="editing"
      :fleet="edited"
      @saved="onSaved"
    />
    <ExportFittingsDialog
      v-model="exporting"
      :fleet="exported"
      :fittings="exported?.items"
    />
    <ImportFittingsDialog
      v-model="importing"
      @imported="(result) => (notice = result.notice)"
    />
    <NoticeBar v-model="notice" />
  </div>
</template>

<style scoped>
.over {
  color: rgb(var(--v-theme-error));
}
.buttons {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
}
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
.list {
  list-style: none;
  margin: 0;
  padding: 0;
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(min(100%, 380px), 1fr));
  gap: 14px;
}
.card {
  position: relative;
  display: flex;
  flex-direction: column;
  border: 1px solid rgba(var(--v-theme-surface-variant), 0.6);
  border-radius: 20px;
  background: rgb(var(--v-theme-surface));
}
.main {
  flex: 1;
  display: grid;
  align-content: start;
  gap: 6px;
  padding: 16px 16px 8px;
  border-radius: 20px;
  color: inherit;
  text-decoration: none;
  overflow-wrap: anywhere;
}
.sortable .main {
  padding-right: 52px;
}
.corner {
  position: absolute;
  top: 10px;
  right: 8px;
}
.main:hover h2 {
  text-decoration: underline;
}
.main:focus-visible {
  outline: 2px solid rgb(var(--v-theme-primary));
  outline-offset: -2px;
}
.description {
  display: -webkit-box;
  -webkit-box-orient: vertical;
  -webkit-line-clamp: 3;
  overflow: hidden;
}
.pictures {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px 12px;
  margin-top: 6px;
}
.picture {
  display: flex;
  align-items: center;
  gap: 6px;
}
.tools {
  display: flex;
  align-items: center;
  padding: 4px 8px 8px;
}
.empty {
  padding: 12vh 16px;
  text-align: center;
}
@media (max-width: 960px) {
  .page {
    padding: 16px 16px 40px;
  }
}
</style>

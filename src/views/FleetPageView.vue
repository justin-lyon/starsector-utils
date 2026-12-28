<script setup>
import { computed, onActivated, ref, watch } from 'vue'
import { mdiArrowLeft, mdiPencilOutline, mdiPlus } from '@mdi/js'
import { APP_NAME } from '../router/index.js'
import { useFleets } from '../composables/useFleets.js'
import { useSavedFittings } from '../composables/useSavedFittings.js'
import { fleetItems, fleetSummary } from '../utils/savedSearch.js'
import AddFittingsDialog from '../components/AddFittingsDialog.vue'
import FittingCard from '../components/FittingCard.vue'
import FleetDialog from '../components/FleetDialog.vue'
import NoticeBar from '../components/NoticeBar.vue'
import ShipCount from '../components/ShipCount.vue'

const props = defineProps({ id: { type: String, required: true } })

const { find, setCount, removeFitting } = useFleets()
const { find: findFitting } = useSavedFittings()
const notice = ref(null)
const adding = ref(false)
const editing = ref(false)

const fleet = computed(() => find(props.id))
const items = computed(() => (fleet.value ? fleetItems(fleet.value, findFitting) : []))
const unknown = computed(() => (fleet.value?.fittings.length ?? 0) - items.value.length)

async function tryTo(action) {
  try {
    await action()
  } catch (err) {
    notice.value = { text: err.message }
  }
}
const removeWithUndo = (item) =>
  tryTo(async () => {
    const undo = await removeFitting(props.id, item.id)
    notice.value = {
      text: `Removed “${item.name}” from this fleet.`,
      action: 'Undo',
      run: () => tryTo(undo),
    }
  })

const setTitle = () => (document.title = `${fleet.value?.name ?? 'Fleet not found'} · ${APP_NAME}`)
watch(
  () => props.id,
  () => ((notice.value = null), setTitle()),
)
onActivated(setTitle)
</script>

<template>
  <div class="page">
    <v-btn
      to="/fleets"
      variant="text"
      color="primary"
      class="mb-2 ml-n4"
      :prepend-icon="mdiArrowLeft"
      >Fleets</v-btn
    >

    <div
      v-if="!fleet"
      class="empty"
    >
      <h1 class="text-headline-small mb-2">Fleet not found</h1>
      <p class="muted">It may have been deleted. Choose another from Fleets.</p>
    </div>

    <template v-else>
      <div class="head">
        <div class="about">
          <h1 class="text-headline-small">{{ fleet.name }}</h1>
          <p
            class="muted text-body-medium num"
            aria-live="polite"
          >
            {{ fleetSummary(items) }}
          </p>
          <p
            v-if="fleet.description"
            class="description mt-2"
          >
            {{ fleet.description }}
          </p>
        </div>
        <div class="buttons">
          <v-btn
            variant="text"
            color="primary"
            :prepend-icon="mdiPencilOutline"
            @click="editing = true"
            >Edit</v-btn
          >
          <v-btn
            variant="tonal"
            color="primary"
            :prepend-icon="mdiPlus"
            @click="adding = true"
            >Add Fittings</v-btn
          >
        </div>
      </div>

      <ul
        v-if="items.length"
        class="list"
      >
        <FittingCard
          v-for="item in items"
          :key="item.id"
          :item="item"
        >
          <ShipCount
            :name="item.name"
            :count="item.count"
            @change="(n) => tryTo(() => setCount(fleet.id, item.id, n))"
          />
          <v-btn
            variant="text"
            size="small"
            class="ml-2"
            :aria-label="`Remove ${item.name} from this fleet`"
            @click="removeWithUndo(item)"
            >Remove</v-btn
          >
        </FittingCard>
      </ul>
      <div
        v-else-if="!unknown"
        class="empty"
      >
        <h2 class="text-title-large mb-1">No fittings in this fleet</h2>
        <p class="muted">Choose Add Fittings to search the ones you’ve saved.</p>
      </div>
      <p
        v-if="unknown"
        class="muted text-body-medium mt-4"
      >
        {{ unknown }} more fitting{{ unknown === 1 ? '' : 's' }} can’t be shown because the ship
        isn’t in your game data.
      </p>

      <AddFittingsDialog
        v-model="adding"
        :fleet="fleet"
      />
      <FleetDialog
        v-model="editing"
        :fleet="fleet"
        @saved="setTitle"
      />
    </template>
    <NoticeBar v-model="notice" />
  </div>
</template>

<style scoped>
.page {
  max-width: 1400px;
  margin: 0 auto;
  padding: 20px 24px 48px;
}
.head {
  display: flex;
  flex-wrap: wrap;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px 32px;
  margin-bottom: 24px;
}
.about {
  flex: 1 1 320px;
  min-width: 0;
  overflow-wrap: anywhere;
}
.description {
  max-width: 75ch;
  white-space: pre-line;
}
.buttons {
  display: flex;
  gap: 8px;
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
    padding: 12px 16px 40px;
  }
}
</style>

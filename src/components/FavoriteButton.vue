<script setup>
import { computed, ref } from 'vue'
import { mdiStar, mdiStarOutline } from '@mdi/js'
import { useFavoritesStore } from '../stores/favorites.js'
import NoticeBar from './NoticeBar.vue'

const props = defineProps({ ship: { type: Object, required: true } })

const favorites = useFavoritesStore()
const on = computed(() => favorites.has(props.ship))
const problem = ref(null)

async function press() {
  try {
    await favorites.toggle(props.ship)
  } catch (err) {
    problem.value = { text: `Couldn’t change your favorites. ${err.message}` }
  }
}
</script>

<template>
  <span>
    <v-btn
      :icon="on ? mdiStar : mdiStarOutline"
      :color="on ? 'secondary' : 'on-surface-variant'"
      variant="text"
      density="comfortable"
      :title="on ? 'Remove from Favorites' : 'Add to Favorites'"
      :aria-label="`Favorite ${ship.name}`"
      :aria-pressed="on"
      @click="press"
    />
    <NoticeBar
      v-if="problem"
      v-model="problem"
    />
  </span>
</template>

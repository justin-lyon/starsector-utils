<script setup>
import { computed, ref } from 'vue'
import { mdiStar, mdiStarOutline } from '@mdi/js'
import { useFavoriteShips } from '../composables/useFavoriteShips.js'
import NoticeBar from './NoticeBar.vue'

const props = defineProps({ ship: { type: Object, required: true } })

const { isFavorite, toggle } = useFavoriteShips()
const on = computed(() => isFavorite(props.ship))
const problem = ref(null)

async function press() {
  try {
    await toggle(props.ship)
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

<script setup>
import { computed, onActivated, watch } from 'vue'
import { mdiArrowLeft } from '@mdi/js'
import { APP_NAME } from '../router/index.js'
import { findShip, ships } from '../utils/ships.js'
import ShipDetails from '../components/ShipDetails.vue'

const props = defineProps({ slug: String })

const ship = computed(() => findShip(props.slug))
// Don't give away a hidden version from the page of an ordinary ship.
const related = computed(() =>
  ships.filter((s) => s.baseId === ship.value.baseId && s.id !== ship.value.id && (ship.value.hidden || !s.hidden)),
)

const setTitle = () => (document.title = `${ship.value?.name ?? 'Ship not found'} · ${APP_NAME}`)
watch(ship, setTitle, { immediate: true })
onActivated(setTitle)
</script>

<template>
  <div class="page">
    <v-btn to="/ship-search" variant="text" color="primary" class="mb-4 ml-n4" :prepend-icon="mdiArrowLeft">Ship Search</v-btn>

    <ShipDetails v-if="ship" :ship="ship" :related="related" page />
    <div v-else class="empty">
      <h1 class="text-headline-small mb-2">Ship not found</h1>
      <p class="muted">There’s no ship at this address. Check the link, or look for the ship in Ship Search.</p>
    </div>
  </div>
</template>

<style scoped>
.page { max-width: 1200px; margin: 0 auto; padding: 20px 24px 48px; }
.empty { padding: 14vh 16px; text-align: center; }
@media (max-width: 1099px) {
  .page { padding: 12px 16px 40px; }
}
</style>

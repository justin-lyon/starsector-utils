import { ref } from 'vue'
import { acceptHMRUpdate, defineStore } from 'pinia'
import { listFavoriteShips, setFavoriteShip } from '../api/backend.js'

/** The player's favorite ships. */
export const useFavoritesStore = defineStore('favorites', () => {
  // Ship ids.
  const ids = ref(new Set())

  async function load() {
    ids.value = new Set(await listFavoriteShips())
  }

  const has = (ship) => ids.value.has(ship.id)

  function mark(id, favorite) {
    if (favorite) ids.value.add(id)
    else ids.value.delete(id)
  }

  /** Add or remove a favorite. The star changes at once, and changes back if storing it fails. */
  async function toggle(ship) {
    const favorite = !has(ship)
    mark(ship.id, favorite)
    try {
      await setFavoriteShip(ship.id, favorite)
    } catch (err) {
      mark(ship.id, !favorite)
      throw err
    }
  }

  return { ids, load, has, toggle }
})

if (import.meta.hot) import.meta.hot.accept(acceptHMRUpdate(useFavoritesStore, import.meta.hot))

import { ref } from 'vue'
import { setFavoriteShip } from '../api/backend.js'
import { startup } from '../utils/startup.js'

// The ids of the player's favorite ships, shared by every page.
const favorites = ref(new Set(startup.favoriteShips))

function mark(id, favorite) {
  const ids = new Set(favorites.value)
  if (favorite) ids.add(id)
  else ids.delete(id)
  favorites.value = ids
}

export function useFavoriteShips() {
  const isFavorite = (ship) => favorites.value.has(ship.id)

  /** Add or remove a favorite. The star changes at once, and changes back if storing it fails. */
  async function toggle(ship) {
    const favorite = !isFavorite(ship)
    mark(ship.id, favorite)
    try {
      await setFavoriteShip(ship.id, favorite)
    } catch (err) {
      mark(ship.id, !favorite)
      throw err
    }
  }

  return { isFavorite, toggle }
}

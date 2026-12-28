import { useDraftsStore } from './drafts.js'
import { useFavoritesStore } from './favorites.js'
import { useFleetsStore } from './fleets.js'
import { useSavedFittingsStore } from './savedFittings.js'

/** Read everything the player has stored. A new store that reads from the database goes here too. */
export function loadStores(pinia) {
  const stores = [useDraftsStore, useFavoritesStore, useFleetsStore, useSavedFittingsStore]
  return Promise.all(stores.map((useStore) => useStore(pinia).load()))
}

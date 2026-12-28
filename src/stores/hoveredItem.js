import { shallowRef } from 'vue'
import { acceptHMRUpdate, defineStore } from 'pinia'

/** The weapon, fighter wing or hullmod the mouse is over. v-item-info sets it. */
export const useHoveredItemStore = defineStore('hoveredItem', () => {
  // { kind: 'weapon' | 'wing' | 'hullmod', id, ship, fit, builtIn, x, y }, or null.
  const item = shallowRef(null)
  return { item }
})

if (import.meta.hot) import.meta.hot.accept(acceptHMRUpdate(useHoveredItemStore, import.meta.hot))

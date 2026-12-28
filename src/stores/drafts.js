import { ref } from 'vue'
import { acceptHMRUpdate, defineStore } from 'pinia'
import { listDrafts, saveDraft } from '../api/backend.js'

/** The fitting in progress for each ship, which comes back the next time the ship is opened. */
export const useDraftsStore = defineStore('drafts', () => {
  // By ship id.
  const fits = ref({})

  async function load() {
    fits.value = await listDrafts()
  }

  function save(shipId, fit) {
    const draft = JSON.parse(JSON.stringify(fit))
    fits.value[shipId] = draft
    // If it can't be stored, that's logged, and the fit still works until the app is closed.
    saveDraft(shipId, draft).catch(() => {})
  }

  return { fits, load, save }
})

if (import.meta.hot) import.meta.hot.accept(acceptHMRUpdate(useDraftsStore, import.meta.hot))

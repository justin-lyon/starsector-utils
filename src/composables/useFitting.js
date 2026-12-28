import { ref, watch } from 'vue'
import { saveDraft } from '../api/backend.js'
import { cleanFit, emptyFit, isEmptyFit } from '../utils/fitting.js'
import { startup } from '../utils/startup.js'

/** The fit for the given ship (a ref). Changes are stored as they're made, separately for each ship. */
export function useFitting(ship) {
  const { drafts } = startup
  const load = (s) => {
    if (!s) return null
    const draft = cleanFit(s, drafts[s.id])
    // An empty one starts fresh, so it isn't tied to the version of the game it was last opened with.
    return isEmptyFit(draft) ? { ...emptyFit(), name: draft.name } : draft
  }
  const fit = ref(load(ship.value))

  // Load before the page redraws, so a fit is never shown on the wrong ship.
  watch(ship, (s) => (fit.value = load(s)), { flush: 'sync' })
  watch(
    fit,
    (value) => {
      if (!value || !ship.value) return
      drafts[ship.value.id] = JSON.parse(JSON.stringify(value))
      // If it can't be stored, that's logged, and the fit still works until the app is closed.
      saveDraft(ship.value.id, drafts[ship.value.id]).catch(() => {})
    },
    { deep: true },
  )
  return fit
}

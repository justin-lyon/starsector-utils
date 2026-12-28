import { ref, watch } from 'vue'
import { useDraftsStore } from '../stores/drafts.js'
import { cleanFit, emptyFit, isEmptyFit } from '../utils/fitting.js'

/** The fit for the given ship (a ref). Changes are stored as they're made, separately for each ship. */
export function useFitting(ship) {
  const drafts = useDraftsStore()
  const load = (s) => {
    if (!s) return null
    const draft = cleanFit(s, drafts.fits[s.id])
    // An empty one starts fresh, so it isn't tied to the version of the game it was last opened with.
    return isEmptyFit(draft) ? { ...emptyFit(), name: draft.name } : draft
  }
  const fit = ref(load(ship.value))

  // Load before the page redraws, so a fit is never shown on the wrong ship.
  watch(ship, (s) => (fit.value = load(s)), { flush: 'sync' })
  watch(
    fit,
    (value) => {
      if (value && ship.value) drafts.save(ship.value.id, value)
    },
    { deep: true },
  )
  return fit
}

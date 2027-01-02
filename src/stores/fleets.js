import { ref } from 'vue'
import { acceptHMRUpdate, defineStore } from 'pinia'
import { deleteFleet, listFleets, saveFleet, saveFleetOrder } from '../api/backend.js'

export const MAX_FLEET_NAME = 60
export const MAX_FLEET_DESCRIPTION = 500
export const MAX_COUNT = 99

const sameName = (a, b) => a.trim().toLowerCase() === b.trim().toLowerCase()
const byName = (a, b) => a.name.localeCompare(b.name) || a.id.localeCompare(b.id)
// Where the player put them. Ones without a place come last, by name.
const inOrder = (a, b) => (a.position ?? Infinity) - (b.position ?? Infinity) || byName(a, b)

const wholeCount = (n) => Math.min(MAX_COUNT, Math.max(1, Math.round(n) || 1))

/** The player's fleets, which are named groups of saved fittings. */
export const useFleetsStore = defineStore('fleets', () => {
  // In order: [{ id, name, description, fittings, position }].
  // `fittings` is [{ id, count }]: a saved fitting's id, and how many ships use it.
  const list = ref([])

  async function load() {
    list.value = (await listFleets()).sort(inOrder)
  }

  const send = (fleet) => saveFleet({ ...fleet, fittings: fleet.fittings.map((f) => ({ ...f })) })

  /** Store a fleet, then show it. If storing fails this throws, and the list stays as it was. */
  async function store(fleet) {
    await send(fleet)
    list.value = [...list.value.filter((f) => f.id !== fleet.id), fleet].sort(inOrder)
    return fleet
  }

  const find = (id) => list.value.find((f) => f.id === id) ?? null
  const fleetsWith = (fittingId) =>
    list.value.filter((f) => f.fittings.some((x) => x.id === fittingId))

  /** Create a fleet, or change the name and description of the one with this id. */
  async function save({ id, name, description }, fittings = []) {
    const title = name?.trim()
    if (!title) throw new Error('Give the fleet a name.')
    if (list.value.some((f) => f.id !== id && sameName(f.name, title)))
      throw new Error('You already have a fleet with this name.')
    const fleet = find(id) ?? { id: crypto.randomUUID(), fittings }
    return store({ ...fleet, name: title, description: description?.trim() ?? '' })
  }

  /**
   * Add an imported fleet without replacing any. A taken name gets a number. `fittings` is a list of
   * { id, count }, where the same fitting can appear twice. Resolves to { fleet, added }, where
   * `added` is false if the player already has this fleet.
   */
  async function addImported({ name, description, fittings }) {
    const counts = new Map()
    for (const { id, count } of fittings)
      counts.set(id, wholeCount((counts.get(id) ?? 0) + wholeCount(count)))
    const title = name.slice(0, MAX_FLEET_NAME).trim()
    const about = description.slice(0, MAX_FLEET_DESCRIPTION).trim()
    const twin = list.value.find(
      (f) =>
        (sameName(f.name, title) || f.name.startsWith(`${title} (`)) &&
        f.description === about &&
        f.fittings.length === counts.size &&
        f.fittings.every((x) => counts.get(x.id) === x.count),
    )
    if (twin) return { fleet: twin, added: false }
    let free = title
    for (let n = 2; list.value.some((f) => sameName(f.name, free)); n++) free = `${title} (${n})`
    const entries = [...counts].map(([id, count]) => ({ id, count }))
    return { fleet: await save({ name: free, description: about }, entries), added: true }
  }

  async function setCount(id, fittingId, count) {
    const fleet = find(id)
    const whole = wholeCount(count)
    return store({
      ...fleet,
      fittings: fleet.fittings.map((f) => (f.id === fittingId ? { ...f, count: whole } : f)),
    })
  }
  /** Add one ship with this saved fitting. */
  async function addFitting(id, fittingId) {
    const fleet = find(id)
    const entry = fleet.fittings.find((f) => f.id === fittingId)
    if (entry) return setCount(id, fittingId, entry.count + 1)
    return store({ ...fleet, fittings: [...fleet.fittings, { id: fittingId, count: 1 }] })
  }

  // Changes that show before they're stored: what was last stored, and how many are waiting.
  const unstored = new Map()
  /**
   * Show a change at once, then store it. If that fails this throws, and what was last stored shows
   * again. `key` says what's being changed, which can change again before it's stored.
   */
  async function showThenStore(key, { before, after, show, store }) {
    const progress = unstored.get(key) ?? { stored: before, waiting: 0 }
    unstored.set(key, progress)
    progress.waiting++
    show(after)
    try {
      await store(after)
      progress.stored = after
    } finally {
      // Until the last one is done, a newer change is showing.
      if (!--progress.waiting) {
        unstored.delete(key)
        show(progress.stored)
      }
    }
  }

  /**
   * Put a fleet's fittings in this order, given as a list of their ids. Any that aren't in it, such
   * as ones that can't be shown, keep their places.
   */
  async function reorder(id, order) {
    const fleet = find(id)
    const entries = new Map(fleet.fittings.map((f) => [f.id, f]))
    const moved = order.filter((x) => entries.has(x))
    const fittings = fleet.fittings.map((f) =>
      order.includes(f.id) ? entries.get(moved.shift()) : f,
    )
    await showThenStore(id, {
      before: fleet,
      after: { ...fleet, fittings },
      show: (shown) => (list.value = list.value.map((f) => (f.id === id ? shown : f))),
      store: send,
    })
  }

  /** Put the fleets themselves in this order, given as a list of all their ids. */
  async function reorderFleets(order) {
    await showThenStore('fleets', {
      before: new Map(list.value.map((f) => [f.id, f.position])),
      after: new Map(order.map((id, position) => [id, position])),
      show: (positions) =>
        (list.value = list.value
          .map((f) => (positions.has(f.id) ? { ...f, position: positions.get(f.id) } : f))
          .sort(inOrder)),
      store: () => saveFleetOrder(order),
    })
  }

  /** Where a fitting is in a fleet, for putting it back later. */
  const placeOf = (fleet, fittingId) => {
    const position = fleet.fittings.findIndex((f) => f.id === fittingId)
    return { fleetId: fleet.id, position, entry: fleet.fittings[position] }
  }
  async function putBack({ fleetId, position, entry }) {
    const fleet = find(fleetId)
    if (!fleet || fleet.fittings.some((f) => f.id === entry.id)) return
    await store({ ...fleet, fittings: fleet.fittings.toSpliced(position, 0, entry) })
  }
  /** Take a fitting out of a fleet. Resolves to a function that puts it back. */
  async function removeFitting(id, fittingId) {
    const fleet = find(id)
    const place = placeOf(fleet, fittingId)
    await store({ ...fleet, fittings: fleet.fittings.filter((f) => f.id !== fittingId) })
    return () => putBack(place)
  }

  /** Delete a fleet, but not its fittings. Resolves to a function that brings it back. */
  async function remove(id) {
    const fleet = find(id)
    await deleteFleet(id)
    list.value = list.value.filter((f) => f.id !== id)
    return () => store(fleet)
  }

  /**
   * A saved fitting is being deleted, which the database takes out of its fleets by itself.
   * Do the same here. Returns a function that puts it back in all of them.
   */
  function forgetFitting(fittingId) {
    const places = fleetsWith(fittingId).map((f) => placeOf(f, fittingId))
    list.value = list.value.map((f) => ({
      ...f,
      fittings: f.fittings.filter((x) => x.id !== fittingId),
    }))
    return async () => {
      for (const place of places) await putBack(place)
    }
  }

  return {
    list,
    load,
    find,
    save,
    addImported,
    addFitting,
    setCount,
    reorder,
    reorderFleets,
    removeFitting,
    remove,
    forgetFitting,
  }
})

if (import.meta.hot) import.meta.hot.accept(acceptHMRUpdate(useFleetsStore, import.meta.hot))

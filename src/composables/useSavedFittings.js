import { ref } from 'vue'
import { deleteFitting, saveFittings } from '../api/backend.js'
import { sameFit } from '../utils/fitting.js'
import { startup } from '../utils/startup.js'
import { useFleets } from './useFleets.js'

// One list shared by every page, newest first: [{ id, name, shipId, fit, savedAt }]
const saved = ref(startup.savedFittings)

const sameName = (a, b) => a.trim().toLowerCase() === b.trim().toLowerCase()
const newId = () => crypto.randomUUID()
const plain = (value) => JSON.parse(JSON.stringify(value))

/** Store fittings, then show them. If storing fails this throws, and the list stays as it was. */
async function store(entries) {
  await saveFittings(plain(entries))
  const ids = new Set(entries.map((e) => e.id))
  saved.value = [...entries, ...saved.value.filter((s) => !ids.has(s.id))].sort(
    (a, b) => b.savedAt - a.savedAt,
  )
}

export function useSavedFittings() {
  const { forgetFitting } = useFleets()
  const find = (id) => saved.value.find((s) => s.id === id) ?? null
  /** The saved fitting with this name on this ship, if there is one. */
  const findNamed = (shipId, name) =>
    saved.value.find((s) => s.shipId === shipId && sameName(s.name, name)) ?? null

  /** Save a fitting for the current version of the game. One with the same ship and name is replaced. */
  async function save({ name, shipId, fit }) {
    const id = findNamed(shipId, name)?.id ?? newId()
    const gameVersion = startup.gameVersion ?? fit.gameVersion
    const entry = {
      id,
      name: name.trim(),
      shipId,
      fit: { ...plain(fit), name: name.trim(), gameVersion },
      savedAt: Date.now(),
    }
    await store([entry])
    return entry
  }

  /** Add imported fittings without replacing any. Ones already saved are skipped, and a taken name gets a number. */
  async function addAll(fittings) {
    const added = []
    const existing = []
    for (const { name, shipId, fit } of fittings) {
      const onShip = [...added, ...saved.value].filter((s) => s.shipId === shipId)
      const twin = onShip.find(
        (s) => (sameName(s.name, name) || s.name.startsWith(`${name} (`)) && sameFit(s.fit, fit),
      )
      if (twin) {
        existing.push(twin)
        continue
      }
      let free = name
      for (let n = 2; onShip.some((s) => sameName(s.name, free)); n++) free = `${name} (${n})`
      added.push({
        id: newId(),
        name: free,
        shipId,
        fit: { ...plain(fit), name: free },
        savedAt: Date.now(),
      })
    }
    if (added.length) await store(added)
    return { added, existing }
  }

  async function rename(id, name) {
    const entry = find(id)
    await store([{ ...entry, name: name.trim(), fit: { ...entry.fit, name: name.trim() } }])
  }
  /** Delete a fitting, which takes it out of its fleets. Resolves to a function that puts it all back. */
  async function remove(id) {
    const entry = find(id)
    await deleteFitting(id)
    saved.value = saved.value.filter((s) => s.id !== id)
    const putBackInFleets = forgetFitting(id)
    return async () => {
      await store([entry])
      await putBackInFleets()
    }
  }

  return { saved, find, findNamed, save, addAll, rename, remove }
}

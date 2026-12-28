import { CONDITIONS, TIERS, conditionName, typeInfo } from './gameData.js'

/** Build the choices for the search form from what the save really contains. */
export function searchOptions(systems) {
  const planets = systems.flatMap((s) => s.planets)

  const counts = new Map()
  for (const p of planets) {
    const { name, color } = typeInfo(p.type)
    const row = counts.get(name) ?? { title: name, value: name, color, count: 0 }
    row.count++
    counts.set(name, row)
  }
  const types = [...counts.values()].sort((a, b) => a.title.localeCompare(b.title))

  const present = new Set(planets.flatMap((p) => p.conditions))
  const tiered = new Set(Object.values(TIERS).flat())
  const conditions = []
  for (const [group, ids] of Object.entries(TIERS)) {
    if (!ids.some((id) => present.has(id))) continue
    conditions.push({ type: 'subheader', title: group })
    ids.forEach((id, i) => {
      conditions.push({
        title: conditionName(id) + (i < ids.length - 1 ? ' or better' : ''),
        value: id,
      })
    })
  }
  const plain = [...present].filter((id) => !tiered.has(id))
  const environment = Object.keys(CONDITIONS).filter((id) => plain.includes(id))
  const modded = plain.filter((id) => !CONDITIONS[id]).sort()
  for (const [group, ids] of [
    ['Environment', environment],
    ['Added by mods', modded],
  ]) {
    if (!ids.length) continue
    conditions.push({ type: 'subheader', title: group })
    ids.forEach((id) => conditions.push({ title: conditionName(id), value: id }))
  }
  return { types, conditions }
}

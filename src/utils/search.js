import { TIERS, typeInfo } from './gameData.js'

const tierOf = new Map()
for (const ids of Object.values(TIERS)) ids.forEach((id, i) => tierOf.set(id, ids.slice(i)))

/** Every condition id that satisfies a request for `id` (itself or a better grade). */
export const acceptedFor = (id) => tierOf.get(id) ?? [id]

export function isBlank(req) {
  return !req.type && !req.conditions?.length && !req.name?.trim() && !req.maxHazard
}

export function planetFits(planet, req) {
  if (req.type && typeInfo(planet.type).name !== req.type) return false
  if (req.name?.trim() && !planet.name.toLowerCase().includes(req.name.trim().toLowerCase()))
    return false
  if (req.maxHazard && Math.round(planet.hazard * 100) > req.maxHazard) return false
  return (req.conditions ?? []).every((id) =>
    acceptedFor(id).some((c) => planet.conditions.includes(c)),
  )
}

/**
 * Give every wanted planet its own, different planet from `planets`.
 * Returns the ids of a complete assignment, or null when it can't be done.
 * (Augmenting-path matching: a greedy pick could hand a planet to a loose
 * requirement that a stricter one needed.)
 */
export function assign(planets, wanted) {
  const slots = wanted.flatMap((req) => {
    const fits = planets.filter((p) => planetFits(p, req)).map((p) => p.id)
    return Array.from({ length: req.count || 1 }, () => fits)
  })
  const takenBy = new Map()
  const place = (slot, seen) => {
    for (const id of slots[slot]) {
      if (seen.has(id)) continue
      seen.add(id)
      if (!takenBy.has(id) || place(takenBy.get(id), seen)) {
        takenBy.set(id, slot)
        return true
      }
    }
    return false
  }
  for (let i = 0; i < slots.length; i++) if (!place(i, new Set())) return null
  return [...takenBy.keys()]
}

/**
 * Systems that contain all the wanted planets at once.
 * Each result lists `matches`: every planet that fits at least one request.
 */
export function searchSystems(systems, requirements, options = {}) {
  const { surveyedOnly, excludeColonizedPlanets, excludeColonizedSystems, showHidden } = options
  const wanted = requirements.filter((r) => !isBlank(r))
  if (!wanted.length) return { results: [], hiddenCount: 0 }
  const results = []
  let hiddenCount = 0
  for (const system of systems) {
    if (excludeColonizedSystems && system.colonized) continue
    const pool = system.planets.filter(
      (p) => (!surveyedOnly || p.survey === 'FULL') && (!excludeColonizedPlanets || !p.colony),
    )
    if (!assign(pool, wanted)) continue
    if (system.hidden && !showHidden) {
      hiddenCount++
      continue
    }
    results.push({
      system,
      matches: pool.filter((p) => wanted.some((r) => planetFits(p, r))).map((p) => p.id),
    })
  }
  return { results, hiddenCount }
}

const UNITS_PER_LIGHT_YEAR = 2000
export function lightYears(a, b) {
  if (!a || !b) return null
  return Math.hypot(a.x - b.x, a.y - b.y) / UNITS_PER_LIGHT_YEAR
}

// Searching, filtering and sorting for the Fittings page.
import {
  cleanFit,
  fitProblems,
  hullmodById,
  isOtherVersion,
  limits,
  overBudget,
  pointsUsed,
  weaponById,
  wingById,
} from './fitting.js'
import { ships } from './ships.js'

const shipById = new Map(ships.map((s) => [s.id, s]))

/** Count repeated names: ["A", "A", "B"] becomes [["A", 2], ["B", 1]]. */
export function tally(names) {
  const counts = new Map()
  for (const name of names) counts.set(name, (counts.get(name) ?? 0) + 1)
  return [...counts]
}

/** Everything a saved fitting's card and the filters need, or null if its ship isn't in the game data. */
export function describeSaved(saved) {
  const ship = shipById.get(saved.shipId)
  if (!ship) return null
  const fit = cleanFit(ship, saved.fit)
  const weapons = Object.values(fit.weapons).map((id) => weaponById.get(id))
  const wings = fit.wings.filter(Boolean).map((id) => wingById.get(id))
  // Every hullmod the ship ends up with, including the ones it always has.
  const hullmodIds = [
    ...new Set([...fit.sMods, ...fit.hullmods, ...ship.hullmods.map((m) => m.id)]),
  ]
  const names = [
    ...weapons,
    ...wings,
    ...hullmodIds.map((id) => hullmodById.get(id)).filter(Boolean),
  ].map((x) => x.name)
  return {
    ...saved,
    ship,
    fit,
    weapons,
    wings,
    hullmodIds,
    points: pointsUsed(ship, fit).total,
    over: overBudget(ship, fit),
    problems: fitProblems(ship, fit),
    otherVersion: isOtherVersion(fit),
    text: [saved.name, ship.name, ship.designation, fit.gameVersion ?? '', ...names]
      .join('\n')
      .toLowerCase(),
  }
}

export const blankSavedFilters = () => ({ text: '', hulls: [], hullmods: [] })

/** Every word typed must appear, any chosen hull may match, and every chosen hullmod must be there. */
export function searchSaved(list, { text, hulls, hullmods }) {
  const words = (text ?? '').toLowerCase().split(/\s+/).filter(Boolean)
  return list.filter(
    (s) =>
      words.every((w) => s.text.includes(w)) &&
      (!hulls.length || hulls.includes(s.shipId)) &&
      hullmods.every((id) => s.hullmodIds.includes(id)),
  )
}

/** The hulls and hullmods found in the saved fittings, for the filter lists. */
export function savedOptions(list) {
  const options = (entries) =>
    [...new Map(entries)]
      .map(([value, title]) => ({ value, title }))
      .sort((a, b) => a.title.localeCompare(b.title))
  return {
    hulls: options(list.map((s) => [s.shipId, s.ship.name])),
    hullmods: options(
      list.flatMap((s) =>
        s.hullmodIds
          .filter((id) => hullmodById.has(id))
          .map((id) => [id, hullmodById.get(id).name]),
      ),
    ),
  }
}

export const SAVED_SORTS = [
  { title: 'Last Saved', value: 'savedAt' },
  { title: 'Name', value: 'name' },
  { title: 'Hull', value: 'hull' },
]
export function sortSaved(list, by) {
  const order = {
    savedAt: (a, b) => b.savedAt - a.savedAt,
    name: (a, b) => a.name.localeCompare(b.name),
    hull: (a, b) => a.ship.name.localeCompare(b.ship.name) || a.name.localeCompare(b.name),
  }
  return [...list].sort(order[by])
}

/** The fittings in a fleet, described and with their `count`. `find` looks up a saved fitting. Ones for unknown ships are left out. */
export const fleetItems = (fleet, find) =>
  fleet.fittings.flatMap(({ id, count }) => {
    const saved = find(id)
    const item = saved && describeSaved(saved)
    return item ? [{ ...item, count }] : []
  })

export const shipTotal = (items) => items.reduce((sum, s) => sum + s.count, 0)
/** The names of the fittings over budget, which keep a fleet from being exported. */
export const overNames = (items) =>
  items
    .filter((s) => s.over)
    .map((s) => `“${s.name}”`)
    .join(', ')

/** Such as "3 / 30 ships · 45 deployment points", for a list from fleetItems. */
export function fleetSummary(items) {
  const count = (n, word) => `${n} ${word}${n === 1 ? '' : 's'}`
  const points = items.reduce((sum, s) => sum + s.count * (s.ship.stats.deploymentPoints ?? 0), 0)
  return `${shipTotal(items)} / ${limits.fleetShips} ships · ${count(points, 'deployment point')}`
}

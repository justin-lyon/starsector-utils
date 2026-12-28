// The rules for fitting a ship. Everything here works on plain data:
//   fit = { weapons: { slotId: weaponId }, wings: [wingId], hullmods: [id], sMods: [id], vents, capacitors, name, gameVersion }
// `sMods` are hullmods the player builds in, which then cost no ordnance points.
// `name` is the saved fitting this one came from, or ''. `gameVersion` is the Starsector
// version it was made for, or null if that wasn't recorded.
import { startup } from './startup.js'

export const { weapons, wings, loadouts, hullmods } = startup

const byId = (list) => new Map(list.map((item) => [item.id, item]))
export const weaponById = byId(weapons)
export const wingById = byId(wings)
export const hullmodById = byId(hullmods)

/** Most vents, and most capacitors, by hull size. */
export const MAX_FLUX = { FRIGATE: 10, DESTROYER: 20, CRUISER: 30, CAPITAL_SHIP: 50 }
export const FLUX_PER_CAPACITOR = 200
export const DISSIPATION_PER_VENT = 10
export const MAX_S_MODS = 2
export const MAX_LOGISTICS = 2
export const MAX_NAME = 60

export const emptyFit = () => ({
  weapons: {},
  wings: [],
  hullmods: [],
  sMods: [],
  vents: 0,
  capacitors: 0,
  name: '',
  gameVersion: startup.gameVersion,
})

// ---- Weapons ----

const SIZES = ['SMALL', 'MEDIUM', 'LARGE']
const PARTS = {
  BALLISTIC: ['BALLISTIC'],
  ENERGY: ['ENERGY'],
  MISSILE: ['MISSILE'],
  HYBRID: ['BALLISTIC', 'ENERGY'],
  SYNERGY: ['ENERGY', 'MISSILE'],
  COMPOSITE: ['BALLISTIC', 'MISSILE'],
}

/**
 * Same size: the weapon goes in its own type of mount, any mixed mount that
 * includes that type, or a universal one. A mixed weapon also goes in either
 * of its single types. One size smaller: only in a mount of exactly its type.
 */
export function slotAccepts(slot, weapon) {
  const step = SIZES.indexOf(slot.size) - SIZES.indexOf(weapon.size)
  if (step === 1) return slot.type === weapon.mountType
  if (step !== 0) return false
  if (slot.type === 'UNIVERSAL' || slot.type === weapon.mountType) return true
  const mount = PARTS[slot.type] ?? []
  const parts = PARTS[weapon.mountType] ?? []
  // Two different mixes, such as a hybrid weapon in a synergy mount, don't fit.
  return (mount.length === 1 || parts.length === 1) && parts.some((p) => mount.includes(p))
}

export const weaponsFor = (slot, showHidden) =>
  weapons.filter((w) => !w.builtInOnly && (showHidden || !w.hidden) && slotAccepts(slot, w))

// ---- Fighter bays ----

const has = (ship, fit, id) =>
  ship.hullmods.some((m) => m.id === id) || fit.hullmods.includes(id) || fit.sMods.includes(id)

/** Bays the player can fill. Built-in wings take up their own. */
export function openBays(ship, fit) {
  let bays = ship.stats.fighterBays - ship.wings.length
  if (has(ship, fit, 'converted_bay')) bays += 2
  if (has(ship, fit, 'converted_hangar')) bays += has(ship, fit, 'vast_hangar') ? 2 : 1
  return Math.max(0, bays)
}

// ---- Ordnance points ----

export function weaponCost(ship, fit, weapon) {
  const discount =
    weapon.size === 'LARGE' && weapon.type === 'BALLISTIC' && has(ship, fit, 'hbi') ? 10 : 0
  return Math.max(0, (weapon.stats.ordnancePoints ?? 0) - discount)
}
export const hullmodCost = (ship, mod) => mod.cost[ship.size] ?? 0

export function pointsUsed(ship, fit) {
  const sum = (ids, lookup, cost) =>
    ids.reduce((total, id) => total + (lookup.has(id) ? cost(lookup.get(id)) : 0), 0)
  const parts = {
    weapons: sum(Object.values(fit.weapons), weaponById, (w) => weaponCost(ship, fit, w)),
    fighters: sum(fit.wings.filter(Boolean), wingById, (w) => w.stats.ordnancePoints ?? 0),
    hullmods: sum(fit.hullmods, hullmodById, (m) => hullmodCost(ship, m)),
    flux: fit.vents + fit.capacitors,
  }
  return { ...parts, total: parts.weapons + parts.fighters + parts.hullmods + parts.flux }
}

/** The most capacitors or vents the ship can have with the ordnance points left. Over budget, that's what it has now. */
export function fluxLimit(ship, fit, key) {
  const left = Math.floor(ship.stats.ordnancePoints - pointsUsed(ship, fit).total)
  return Math.min(MAX_FLUX[ship.size], fit[key] + Math.max(0, left))
}

export const fluxStats = (ship, fit) => ({
  capacity: ship.stats.fluxCapacity + fit.capacitors * FLUX_PER_CAPACITOR,
  dissipation: ship.stats.fluxDissipation + fit.vents * DISSIPATION_PER_VENT,
})

// ---- Hullmods ----

// Pairs the game won't allow together.
const CONFLICTS = [
  ['targetingunit', 'dedicated_targeting_core'],
  ['targetingunit', 'advancedcore'],
  ['targetingunit', 'distributed_fire_control'],
  ['dedicated_targeting_core', 'advancedcore'],
  ['dedicated_targeting_core', 'distributed_fire_control'],
  ['advancedoptics', 'high_scatter_amp'],
  ['frontemitter', 'adaptiveshields'],
  ['frontshield', 'shield_shunt'],
  ['safetyoverrides', 'fluxshunt'],
]
const NEEDS_SHIELD = [
  'advancedshieldemitter',
  'extendedshieldemitter',
  'hardenedshieldemitter',
  'stabilizedshieldemitter',
  'frontemitter',
  'adaptiveshields',
  'shield_shunt',
]

export const isLogistics = (mod) => mod.categories.includes('Logistics')

/**
 * Why this hullmod can't go on this ship as it's fitted now, or null if it can.
 * The rules come from the game's hullmod files. Some hullmods keep theirs in
 * compiled code, so a rare restriction could be missing here.
 */
export function hullmodProblem(ship, fit, mod) {
  const capital = ship.size === 'CAPITAL_SHIP'
  const shielded = ship.shield === 'OMNI' || ship.shield === 'FRONT'
  const phase = ship.shield === 'PHASE'
  if (ship.hullmods.some((m) => m.id === mod.id)) return 'Already comes with this ship'
  if (hullmodCost(ship, mod) === 0) return 'Not available for this hull size'
  if (mod.tags.includes('phase') && !phase) return 'Only for phase ships'
  if (mod.tags.includes('non_phase') && phase) return 'Not for phase ships'

  if (mod.id === 'frontshield') {
    if (phase || ship.defense) return 'This ship can’t have shields'
    if (shielded) return 'This ship already has shields'
  }
  if (NEEDS_SHIELD.includes(mod.id)) {
    if (!shielded && !has(ship, fit, 'frontshield')) return 'This ship has no shields'
    if (mod.id !== 'shield_shunt' && has(ship, fit, 'shield_shunt'))
      return 'Shield Shunt removes the shields'
  }
  if (mod.id === 'frontemitter' && ship.shield !== 'OMNI')
    return 'This ship already has front shields'
  if (mod.id === 'adaptiveshields' && ship.shield === 'OMNI')
    return 'This ship already has omni shields'

  if (mod.id === 'safetyoverrides') {
    if (capital) return 'Not for capital ships'
    if (has(ship, fit, 'civgrade') && !has(ship, fit, 'militarized_subsystems'))
      return 'Not for civilian ships'
  }
  if (mod.id === 'militarized_subsystems' && !has(ship, fit, 'civgrade'))
    return 'Only for civilian ships'
  if (
    mod.id === 'converted_fighterbay' &&
    (!ship.wings.length || ship.stats.fighterBays > ship.wings.length)
  )
    return 'Needs built-in fighter wings only'
  if (mod.id === 'converted_hangar' && (ship.stats.fighterBays || has(ship, fit, 'converted_bay')))
    return 'This ship already has fighter bays'

  for (const pair of CONFLICTS) {
    const other = pair[0] === mod.id ? pair[1] : pair[1] === mod.id ? pair[0] : null
    if (other && has(ship, fit, other))
      return `Doesn’t work with ${hullmodById.get(other)?.name ?? other}`
  }
  return null
}

const logisticsCount = (fit) =>
  fit.hullmods.filter((id) => isLogistics(hullmodById.get(id) ?? { categories: [] })).length

/** Why a hullmod can't be added, limits included. `builtIn` is true when building it in. */
export function addHullmodProblem(ship, fit, mod, builtIn) {
  if (fit.sMods.includes(mod.id) || (!builtIn && fit.hullmods.includes(mod.id)))
    return 'Already added'
  const problem = hullmodProblem(ship, fit, mod)
  if (problem) return problem
  if (builtIn) {
    if (mod.tags.includes('no_build_in')) return 'Can’t be built in'
    if (fit.sMods.length >= MAX_S_MODS) return `Only ${MAX_S_MODS} can be built in`
  } else if (isLogistics(mod) && logisticsCount(fit) >= MAX_LOGISTICS)
    return `Only ${MAX_LOGISTICS} logistics hullmods allowed`
  return null
}

/** Everything wrong with a fit, in words the player can act on. */
export function fitProblems(ship, fit) {
  const problems = []
  const over = pointsUsed(ship, fit).total - ship.stats.ordnancePoints
  if (over > 0) problems.push(`Over budget by ${over} ordnance ${over === 1 ? 'point' : 'points'}.`)
  if (logisticsCount(fit) > MAX_LOGISTICS)
    problems.push(
      `Only ${MAX_LOGISTICS} logistics hullmods are allowed. Remove one or build one in.`,
    )
  if (fit.sMods.length > MAX_S_MODS)
    problems.push(`${fit.sMods.length} hullmods are built in. The normal limit is ${MAX_S_MODS}.`)
  for (const id of [...fit.hullmods, ...fit.sMods]) {
    const mod = hullmodById.get(id)
    const problem = mod && hullmodProblem(ship, fit, mod)
    if (problem)
      problems.push(`${mod.name}: ${problem.charAt(0).toLowerCase()}${problem.slice(1)}.`)
  }
  return problems
}

// ---- Presets and saved fits ----

/** A new fit gets the current version. One from elsewhere keeps its own, which may not be known. */
function versionOf(raw) {
  if (!raw) return startup.gameVersion
  return typeof raw.gameVersion === 'string'
    ? raw.gameVersion.trim().slice(0, MAX_NAME) || null
    : null
}
/** Whether a fit was made for a different version of Starsector than the one imported. */
export const isOtherVersion = (fit) =>
  Boolean(startup.gameVersion && fit.gameVersion && fit.gameVersion !== startup.gameVersion)

/** Drop anything that doesn't belong on this ship, such as after a game update. */
export function cleanFit(ship, raw) {
  const fit = { ...emptyFit(), ...raw }
  const slots = new Map(ship.slots.map((s) => [s.id, s]))
  const max = MAX_FLUX[ship.size]
  const amount = (n) => Math.min(max, Math.max(0, Math.round(Number(n)) || 0))
  const own = new Set(ship.hullmods.map((m) => m.id))
  const mods = (ids) =>
    [...new Set(ids)].filter(
      (id) => hullmodById.has(id) && !hullmodById.get(id).builtInOnly && !own.has(id),
    )
  const sMods = mods(fit.sMods)
  const result = {
    weapons: Object.fromEntries(
      Object.entries(fit.weapons).filter(
        ([slot, id]) =>
          slots.has(slot) && weaponById.has(id) && slotAccepts(slots.get(slot), weaponById.get(id)),
      ),
    ),
    wings: [],
    hullmods: mods(fit.hullmods).filter((id) => !sMods.includes(id)),
    sMods,
    vents: amount(fit.vents),
    capacitors: amount(fit.capacitors),
    name: typeof fit.name === 'string' ? fit.name.trim().slice(0, MAX_NAME) : '',
    gameVersion: versionOf(raw),
  }
  result.wings = fit.wings
    .slice(0, openBays(ship, result))
    .map((id) => (wingById.has(id) ? id : null))
  return result
}

/** Whether two fits hold the same things, whatever they're called and whatever order things were added in. */
export function sameFit(a, b) {
  const key = (f) => {
    const wings = [...f.wings]
    while (wings.length && !wings.at(-1)) wings.pop()
    return JSON.stringify([
      Object.entries(f.weapons).sort(([x], [y]) => (x < y ? -1 : 1)),
      wings.map((w) => w ?? null),
      [...f.hullmods].sort(),
      [...f.sMods].sort(),
      f.vents,
      f.capacitors,
    ])
  }
  return key(a) === key(b)
}
export const isEmptyFit = (fit) => sameFit(fit, emptyFit())

export const loadoutsFor = (ship) => loadouts.filter((l) => l.shipId === ship.id)

export const fitFromLoadout = (ship, loadout) =>
  cleanFit(ship, {
    weapons: Object.assign({}, ...loadout.weaponGroups.map((g) => g.weapons)),
    wings: loadout.wings,
    hullmods: loadout.hullmods,
    sMods: [...loadout.sMods, ...loadout.permanentMods],
    vents: loadout.vents,
    capacitors: loadout.capacitors,
    gameVersion: startup.gameVersion,
  })

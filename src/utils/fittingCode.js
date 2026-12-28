// Turns fittings, or a fleet of them, into a string that can be pasted anywhere, and back again.
// The string is a prefix followed by compressed JSON in URL-safe base64. "SSU1." holds a list of
// fittings. "SSF1." holds { n: name, d: description, f: fittings }, and each of those fittings has
// q, the number of ships that use it.
import { deflateSync, inflateSync, strFromU8, strToU8 } from 'fflate'
import { cleanFit, overBudget } from './fitting.js'
import { ships } from './ships.js'

const FITTINGS = 'SSU1.'
const FLEET = 'SSF1.'

const toBase64 = (bytes) =>
  btoa(Array.from(bytes, (b) => String.fromCharCode(b)).join(''))
    .replace(/\+/g, '-')
    .replace(/\//g, '_')
    .replace(/=+$/, '')
const fromBase64 = (text) =>
  Uint8Array.from(atob(text.replace(/-/g, '+').replace(/_/g, '/')), (c) => c.charCodeAt(0))

const pack = (prefix, data) =>
  prefix + toBase64(deflateSync(strToU8(JSON.stringify(data)), { level: 9 }))
const short = ({ name, shipId, fit }) => ({
  n: name,
  s: shipId,
  w: fit.weapons,
  f: fit.wings,
  h: fit.hullmods,
  b: fit.sMods,
  v: fit.vents,
  c: fit.capacitors,
  g: fit.gameVersion ?? undefined,
})

/** `fittings` is a list of { name, shipId, fit }. */
export const encodeFittings = (fittings) => pack(FITTINGS, fittings.map(short))
/** `fittings` is a list of { name, shipId, fit, count }. */
export const encodeFleet = ({ name, description, fittings }) =>
  pack(FLEET, {
    n: name,
    d: description || undefined,
    f: fittings.map((x) => ({ ...short(x), q: x.count })),
  })

const texts = (list) => (Array.isArray(list) ? list.filter((x) => typeof x === 'string') : [])
const pairs = (map) =>
  map && typeof map === 'object' && !Array.isArray(map)
    ? Object.fromEntries(Object.entries(map).filter(([, id]) => typeof id === 'string'))
    : {}
const countParts = (fit) =>
  Object.keys(fit.weapons).length +
  fit.wings.filter(Boolean).length +
  fit.hullmods.length +
  fit.sMods.length

/**
 * Read an exported string. Throws an error with a message for the player if
 * it can't be read. Returns the fittings, how many were for ships this copy
 * doesn't know, how many were over budget, and how many weapons, fighters and
 * hullmods had to be left out. For a fleet, `fleet` is its { name, description }
 * and each fitting has a `count`. Otherwise `fleet` is null.
 */
export function decodeString(code) {
  // Chat programs and emails often break a long string into lines.
  const text = code.replace(/\s+/g, '')
  if (!text) throw new Error('Paste an exported string first.')
  const prefix = [FITTINGS, FLEET].find((p) => text.startsWith(p))
  if (!prefix)
    throw new Error(
      `This isn’t a string from Starsector Utils. They start with “${FITTINGS}” or “${FLEET}”`,
    )
  let data
  let list
  try {
    data = JSON.parse(strFromU8(inflateSync(fromBase64(text.slice(prefix.length)))))
    list = prefix === FLEET ? data.f : data
    if (!Array.isArray(list)) throw new Error()
  } catch {
    throw new Error('This string is damaged or incomplete. Copy the whole string and try again.')
  }

  const word = (value) => (typeof value === 'string' ? value.trim() : '')
  const fleet =
    prefix === FLEET ? { name: word(data.n) || 'Imported Fleet', description: word(data.d) } : null
  const result = { fleet, fittings: [], unknownShips: 0, overBudget: 0, leftOut: 0 }
  for (const item of list) {
    const ship = ships.find((s) => s.id === item?.s)
    if (!ship) {
      result.unknownShips++
      continue
    }
    const raw = {
      weapons: pairs(item.w),
      wings: Array.isArray(item.f) ? item.f.map((id) => (typeof id === 'string' ? id : null)) : [],
      hullmods: texts(item.h),
      sMods: texts(item.b),
      vents: item.v,
      capacitors: item.c,
      name: item.n,
      gameVersion: item.g,
    }
    const fit = cleanFit(ship, raw)
    if (overBudget(ship, fit)) {
      result.overBudget++
      continue
    }
    result.leftOut += Math.max(0, countParts(raw) - countParts(fit))
    const fitting = { name: fit.name || `${ship.name} Fitting`, shipId: ship.id, fit }
    result.fittings.push(fleet ? { ...fitting, count: Number(item.q) || 1 } : fitting)
  }
  return result
}

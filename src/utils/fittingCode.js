// Turns fittings into a string that can be pasted anywhere, and back again.
// The string is "SSU1." followed by compressed JSON in URL-safe base64.
import { deflateSync, inflateSync, strFromU8, strToU8 } from 'fflate'
import { cleanFit, overBudget } from './fitting.js'
import { ships } from './ships.js'

const PREFIX = 'SSU1.'

const toBase64 = (bytes) =>
  btoa(Array.from(bytes, (b) => String.fromCharCode(b)).join(''))
    .replace(/\+/g, '-')
    .replace(/\//g, '_')
    .replace(/=+$/, '')
const fromBase64 = (text) =>
  Uint8Array.from(atob(text.replace(/-/g, '+').replace(/_/g, '/')), (c) => c.charCodeAt(0))

/** `fittings` is a list of { name, shipId, fit }. */
export function encodeFittings(fittings) {
  const list = fittings.map(({ name, shipId, fit }) => ({
    n: name,
    s: shipId,
    w: fit.weapons,
    f: fit.wings,
    h: fit.hullmods,
    b: fit.sMods,
    v: fit.vents,
    c: fit.capacitors,
    g: fit.gameVersion ?? undefined,
  }))
  return PREFIX + toBase64(deflateSync(strToU8(JSON.stringify(list)), { level: 9 }))
}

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
 * hullmods had to be left out.
 */
export function decodeFittings(code) {
  // Chat programs and emails often break a long string into lines.
  const text = code.replace(/\s+/g, '')
  if (!text) throw new Error('Paste an exported fitting first.')
  if (!text.startsWith(PREFIX))
    throw new Error('This isn’t a fitting string from Starsector Utils. They start with “SSU1.”')
  let list
  try {
    list = JSON.parse(strFromU8(inflateSync(fromBase64(text.slice(PREFIX.length)))))
    if (!Array.isArray(list)) throw new Error()
  } catch {
    throw new Error('This string is damaged or incomplete. Copy the whole string and try again.')
  }

  const result = { fittings: [], unknownShips: 0, overBudget: 0, leftOut: 0 }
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
    result.fittings.push({ name: fit.name || `${ship.name} Fitting`, shipId: ship.id, fit })
  }
  return result
}

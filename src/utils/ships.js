import { startup } from './startup.js'

/** "Buffalo Mk.II" becomes "buffalo-mk-ii". */
export const slugify = (name) =>
  name
    .toLowerCase()
    .replace(/['’]/g, '')
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-|-$/g, '')

/** Give every ship a slug for its page address. A repeated name falls back to the ship's id. */
export function withSlugs(ships) {
  const used = new Set()
  return ships.map((ship) => {
    let slug = slugify(ship.name)
    if (!slug || used.has(slug)) slug = slugify(ship.id)
    used.add(slug)
    return { ...ship, slug }
  })
}

export const ships = withSlugs(startup.ships)
export const shipPath = (ship) => `/ship/${ship.slug}`
export const fittingPath = (ship) => `/fitting-planner/${ship.slug}`
/** Opens a saved fitting. */
export const savedPath = (ship, id) => `${fittingPath(ship)}?saved=${id}`
export const findShip = (slug) => ships.find((s) => s.slug === slug) ?? null

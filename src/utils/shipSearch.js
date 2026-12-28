export const HULL_SIZES = {
  FRIGATE: 'Frigate',
  DESTROYER: 'Destroyer',
  CRUISER: 'Cruiser',
  CAPITAL_SHIP: 'Capital',
}
export const SHIELDS = {
  OMNI: 'Omni Shield',
  FRONT: 'Front Shield',
  PHASE: 'Phase Cloak',
  NONE: 'No Shield',
}
export const MOUNT_SIZES = { SMALL: 'Small', MEDIUM: 'Medium', LARGE: 'Large' }
export const MOUNT_TYPES = {
  BALLISTIC: 'Ballistic',
  ENERGY: 'Energy',
  MISSILE: 'Missile',
  HYBRID: 'Hybrid',
  SYNERGY: 'Synergy',
  COMPOSITE: 'Composite',
  UNIVERSAL: 'Universal',
}

// Which mounts can hold each kind of weapon.
const HOLDS = {
  BALLISTIC: ['BALLISTIC', 'HYBRID', 'COMPOSITE', 'UNIVERSAL'],
  ENERGY: ['ENERGY', 'HYBRID', 'SYNERGY', 'UNIVERSAL'],
  MISSILE: ['MISSILE', 'SYNERGY', 'COMPOSITE', 'UNIVERSAL'],
}

export const ROLES = {
  warship: { title: 'Warship', test: (s) => !s.hints.includes('CIVILIAN') },
  carrier: { title: 'Carrier', test: (s) => s.hints.includes('CARRIER') },
  phase: { title: 'Phase Ship', test: (s) => s.shield === 'PHASE' },
  civilian: { title: 'Civilian', test: (s) => s.hints.includes('CIVILIAN') },
  freighter: { title: 'Freighter', test: (s) => s.hints.includes('FREIGHTER') },
  tanker: { title: 'Tanker', test: (s) => s.hints.includes('TANKER') },
  transport: {
    title: 'Transport or Liner',
    test: (s) => s.hints.includes('TRANSPORT') || s.hints.includes('LINER'),
  },
}

/** Stats that can be filtered and sorted. */
export const STATS = {
  deploymentPoints: 'Deployment Points',
  ordnancePoints: 'Ordnance Points',
  hull: 'Hull',
  armor: 'Armor',
  fluxCapacity: 'Flux Capacity',
  fluxDissipation: 'Flux Dissipation',
  speed: 'Top Speed',
  shieldEfficiency: 'Shield Efficiency',
  fighterBays: 'Fighter Bays',
  burn: 'Max Burn',
  cargo: 'Cargo',
  fuel: 'Fuel',
  minCrew: 'Minimum Crew',
  maxCrew: 'Maximum Crew',
  maintenance: 'Maintenance',
  value: 'Base Value',
}

export const blankFilters = () => ({
  name: '',
  sizes: [],
  techs: [],
  roles: [],
  shields: [],
  systems: [],
  hullmods: [],
  mounts: [],
  stats: [],
  excludeDamaged: true,
  excludeVariants: false,
  showHidden: false,
})

/** Every favorite was picked by the player, so none are left out until they ask. */
export const favoriteFilters = () => ({
  ...blankFilters(),
  excludeDamaged: false,
  showHidden: true,
})

/** True when the ship has enough separate mounts for every request at once. */
function hasMounts(ship, requests) {
  const slots = ship.mounts.flatMap((m) => Array(m.count).fill(m))
  // Hardest to place first is not enough on its own, so back out of dead ends.
  const wanted = requests
    .filter((r) => r.size && r.type)
    .flatMap((r) => Array(r.count || 1).fill(r))
  const place = (n, used) => {
    if (n === wanted.length) return true
    const tried = new Set()
    return slots.some((slot, i) => {
      if (
        used.has(i) ||
        slot.size !== wanted[n].size ||
        !HOLDS[wanted[n].type].includes(slot.type) ||
        tried.has(slot.type)
      )
        return false
      tried.add(slot.type)
      return place(n + 1, new Set(used).add(i))
    })
  }
  return wanted.length <= slots.length && place(0, new Set())
}

function passesStat(ship, { stat, compare, value }) {
  if (!stat || value === '' || value == null || Number.isNaN(Number(value))) return true
  const actual = ship.stats[stat]
  if (actual == null) return false
  return compare === 'max' ? actual <= Number(value) : actual >= Number(value)
}

const any = (chosen, test) => !chosen.length || chosen.some(test)

export function shipMatches(ship, f) {
  const name = f.name?.trim().toLowerCase()
  return (
    (!name || `${ship.name} ${ship.designation}`.toLowerCase().includes(name)) &&
    any(f.sizes, (s) => ship.size === s) &&
    any(f.techs, (t) => ship.tech === t) &&
    any(f.roles, (r) => ROLES[r].test(ship)) &&
    any(f.shields, (s) => ship.shield === s) &&
    any(f.systems, (name) => ship.system?.name === name) &&
    f.hullmods.every((id) => ship.hullmods.some((m) => m.id === id)) &&
    f.stats.every((s) => passesStat(ship, s)) &&
    hasMounts(ship, f.mounts) &&
    !(f.excludeDamaged && ship.damaged) &&
    !(f.excludeVariants && ship.id !== ship.baseId)
  )
}

/** Matching ships, with a count of matches left out because they're spoilers. */
export function searchShips(ships, filters) {
  const matches = ships.filter((s) => shipMatches(s, filters))
  const results = filters.showHidden ? matches : matches.filter((s) => !s.hidden)
  return { results, hiddenCount: matches.length - results.length }
}

const SIZE_ORDER = Object.keys(HULL_SIZES)
export function sortShips(ships, by, descending) {
  const key = by === 'size' ? (s) => SIZE_ORDER.indexOf(s.size) : (s) => s.stats[by]
  const flip = descending ? -1 : 1
  return [...ships].sort((a, b) => {
    const tie = a.name.localeCompare(b.name)
    if (by === 'name') return flip * tie
    const [x, y] = [key(a), key(b)]
    // Ships without the stat go last either way.
    if (x == null || y == null) return (x == null) - (y == null) || tie
    return flip * (x - y) || tie
  })
}

/** Choices for the filter form, from the ships that can currently be shown. */
export function shipOptions(ships) {
  const unique = (list) => [...new Set(list)].sort((a, b) => a.localeCompare(b))
  const mods = new Map(ships.flatMap((s) => s.hullmods.map((m) => [m.id, m.name])))
  return {
    techs: unique(ships.map((s) => s.tech)),
    systems: unique(ships.flatMap((s) => s.system?.name ?? [])),
    hullmods: [...mods]
      .map(([value, title]) => ({ value, title }))
      .sort((a, b) => a.title.localeCompare(b.title)),
  }
}

export function formatStat(stat, value) {
  if (value == null) return '–'
  if (stat === 'value') return `${value.toLocaleString()} credits`
  return value.toLocaleString()
}

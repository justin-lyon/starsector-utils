/**
 * The imported game data, and where it came from. It doesn't change while the app is open, so it
 * isn't in a store. main.js fills this in before loading the pages, so they can use it straight away.
 */
export const startup = {
  installFolder: null,
  picturesFolder: '',
  // The Starsector version the game data came from, such as "0.98.5a-RC10", or null if it can't be told.
  gameVersion: null,
  ships: [],
  weapons: [],
  wings: [],
  loadouts: [],
  hullmods: [],
  // How many hullmods can be built in, how many logistics ones can be added, and how many ships a
  // fleet can have.
  limits: { builtIn: 2, logistics: 2, fleetShips: 30 },
}

/** Set until the app closes, if the player chose to go on without importing an updated game. */
export const KEEP_OLD_DATA = 'keep-old-data'

/** Put the game data in its place, sorted by name. */
export function addGameData({ ships, fittings, hullmods, limits }) {
  const byName = (a, b) => a.name.localeCompare(b.name) || a.id.localeCompare(b.id)
  Object.assign(startup, {
    ships: ships.sort(byName),
    weapons: fittings.weapons.sort(byName),
    wings: fittings.wings.sort(byName),
    loadouts: fittings.loadouts.sort((a, b) => a.shipId.localeCompare(b.shipId) || byName(a, b)),
    hullmods: hullmods.sort(byName),
    limits,
  })
}

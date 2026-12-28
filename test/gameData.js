// The game's data isn't part of this project, so tests that need it use what
// the app has imported on this computer, and are skipped if there's nothing.
// Import this before anything that uses the data.
import { existsSync, readFileSync } from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import process from 'node:process'
import { addGameData, startup } from '../src/utils/startup.js'

const localData = {
  win32: process.env.LOCALAPPDATA ?? path.join(os.homedir(), 'AppData', 'Local'),
  darwin: path.join(os.homedir(), 'Library', 'Application Support'),
}
const folder =
  process.env.STARSECTOR_UTILS_DATA ??
  path.join(
    localData[process.platform] ??
      process.env.XDG_DATA_HOME ??
      path.join(os.homedir(), '.local', 'share'),
    'io.jlyon.starsector-utils',
    'game-data',
  )

const found = existsSync(path.join(folder, 'ships.json'))
if (found) {
  const read = (name) => JSON.parse(readFileSync(path.join(folder, `${name}.json`), 'utf8'))
  startup.gameVersion = '2.0a'
  const [ships, fittings, hullmods] = ['ships', 'fittings', 'hullmods'].map(read)
  addGameData({ ships, fittings, hullmods, limits: { builtIn: 2, logistics: 2, fleetShips: 30 } })
}

/** Give this to a test that needs the game's data. */
export const needsGame = { skip: found ? false : 'run the app and import Starsector first' }

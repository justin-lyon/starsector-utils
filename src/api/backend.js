// Everything the window asks the Rust side to do. The commands themselves are in src-tauri/src/commands.
import { getVersion } from '@tauri-apps/api/app'
import { invoke } from '@tauri-apps/api/core'
import { open } from '@tauri-apps/plugin-dialog'
import { relaunch } from '@tauri-apps/plugin-process'
import { check } from '@tauri-apps/plugin-updater'
import { logError } from '../utils/log.js'

/** A failed command gives plain text. Log it, and turn it into an Error so callers can use `err.message`. */
async function call(command, args) {
  try {
    return await invoke(command, args)
  } catch (reason) {
    logError(`${command} failed`, reason)
    throw reason instanceof Error ? reason : new Error(String(reason))
  }
}

/** { installFolder, ready, picturesFolder } */
export const getSetup = () => call('get_setup')
/** The Starsector folder if it's in one of the usual places, or null. */
export const findInstallFolder = () => call('find_install_folder')
/** Delete the imported game data and build it again from this folder. Resolves to what was imported. */
export const setInstallFolder = (folder) => call('set_install_folder', { folder })
/** Ask the player for a folder. Resolves to null if they cancel. */
export const pickFolder = (startIn) =>
  open({
    directory: true,
    title: 'Choose Your Starsector Folder',
    defaultPath: startIn ?? undefined,
  })
/** { ships, fittings, hullmods, limits } */
export const loadGameData = () => call('load_game_data')

/** The campaigns in the Starsector folder: [{ id, character, level, location, gameDate, saved, modified }] */
export const listCampaigns = () => call('list_campaigns')
/** One campaign's star systems. */
export const readCampaign = (id) => call('read_campaign', { id })

export const listFittings = () => call('list_fittings')
export const saveFittings = (fittings) => call('save_fittings', { fittings })
export const deleteFitting = (id) => call('delete_fitting', { id })
/** The fitting in progress for each ship, by ship id. */
export const listDrafts = () => call('list_drafts')
export const saveDraft = (shipId, fit) => call('save_draft', { shipId, fit })

/** The ids of the player's favorite ships. */
export const listFavoriteShips = () => call('list_favorite_ships')
export const setFavoriteShip = (shipId, favorite) => call('set_favorite_ship', { shipId, favorite })

/**
 * Every fleet: [{ id, name, description, fittings, position }]. `fittings` is [{ id, count }], and
 * `position` is null if the player hasn't put it in a place.
 */
export const listFleets = () => call('list_fleets')
/** Add a fleet, or replace the one with the same id. */
export const saveFleet = (fleet) => call('save_fleet', { fleet })
/** Put the fleets in this order, given as a list of their ids. */
export const saveFleetOrder = (ids) => call('save_fleet_order', { ids })
export const deleteFleet = (id) => call('delete_fleet', { id })

// While developing, the app never asks GitHub. Set VITE_PRETEND_UPDATE to a version to see an update offered.
const pretendVersion = import.meta.env?.VITE_PRETEND_UPDATE
export const UPDATES_ON = !import.meta.env?.DEV || Boolean(pretendVersion)

/** The newer version of this app on GitHub, or null. Its `downloadAndInstall` does what it says. */
export async function findUpdate() {
  if (import.meta.env?.DEV)
    return pretendVersion
      ? (await import('../utils/pretendUpdate.js')).pretendUpdate(pretendVersion)
      : null
  return check({ timeout: 20000 })
}
export const restartApp = () => relaunch()
export const appVersion = () => getVersion()

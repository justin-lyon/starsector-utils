import { computed, ref, shallowRef } from 'vue'
import { acceptHMRUpdate, defineStore } from 'pinia'
import { findUpdate, restartApp } from '../api/backend.js'
import { logError } from '../utils/log.js'

export const RELEASES_PAGE = 'github.com/justin-lyon/starsector-utils/releases'

/** Looks for a newer version of this app and installs it. */
export const useUpdaterStore = defineStore('updater', () => {
  const update = shallowRef(null)
  // null, 'checking', 'current', 'downloading' or 'installing'
  const status = ref(null)
  const progress = ref(null)
  const error = ref('')
  const hidden = ref(false)

  const busy = computed(() => ['checking', 'downloading', 'installing'].includes(status.value))

  /** Look for a newer release. With `quiet`, a failure only goes in the log, since the player didn't ask. */
  async function check({ quiet = false } = {}) {
    if (busy.value) return
    status.value = 'checking'
    error.value = ''
    try {
      update.value = await findUpdate()
      hidden.value = false
      status.value = update.value ? null : 'current'
    } catch (err) {
      logError('Couldn’t check for updates', err)
      status.value = null
      if (!quiet)
        error.value = 'Couldn’t check for updates. Make sure you’re online, then try again.'
    }
  }

  /** Download the update, install it and restart. On Windows the installer closes and reopens the app itself. */
  async function install() {
    if (busy.value || !update.value) return
    status.value = 'downloading'
    progress.value = null
    error.value = ''
    let size = 0
    let received = 0
    try {
      await update.value.downloadAndInstall(({ event, data }) => {
        if (event === 'Started') size = data.contentLength ?? 0
        if (event === 'Progress') received += data.chunkLength
        if (event === 'Finished') status.value = 'installing'
        progress.value = size ? Math.min(100, Math.round((received / size) * 100)) : null
      })
      await restartApp()
    } catch (err) {
      logError('Couldn’t install the update', err)
      status.value = null
      error.value = `Couldn’t install the update. Try again, or download it from ${RELEASES_PAGE}.`
    }
  }

  const hide = () => (hidden.value = true)

  return { update, status, progress, error, hidden, busy, check, install, hide }
})

if (import.meta.hot) import.meta.hot.accept(acceptHMRUpdate(useUpdaterStore, import.meta.hot))

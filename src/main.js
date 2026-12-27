import '@fontsource/roboto/400.css'
import '@fontsource/roboto/500.css'
import '@fontsource/roboto/700.css'
import './reset.css'
import 'vuetify/styles'
import './style.css'
import { createApp } from 'vue'
import { getSetup, listDrafts, listFavoriteShips, listFittings, listFleets, loadGameData } from './api/backend.js'
import { vuetify } from './plugins/vuetify.js'
import { KEEP_OLD_DATA, addGameData, startup } from './utils/startup.js'

const open = (page, props) => createApp(page, props).use(vuetify)

async function start() {
  const { installFolder, ready, picturesFolder, gameVersion, outdated } = await getSetup()
  Object.assign(startup, { installFolder, picturesFolder, gameVersion })
  if (!ready || (outdated && !sessionStorage.getItem(KEEP_OLD_DATA))) {
    const { default: SetupView } = await import('./views/SetupView.vue')
    return open(SetupView, { installFolder, canSkip: ready }).mount('#app')
  }

  const [gameData, savedFittings, drafts, favoriteShips, fleets] = await Promise.all([loadGameData(), listFittings(), listDrafts(), listFavoriteShips(), listFleets()])
  addGameData(gameData)
  Object.assign(startup, { savedFittings, drafts, favoriteShips, fleets })
  // These use the data above as soon as they load, so they come after it.
  const [{ default: App }, { default: router }] = await Promise.all([import('./App.vue'), import('./router/index.js')])
  open(App).use(router).mount('#app')
}

start().catch(async (err) => {
  console.error(err)
  const { default: SetupView } = await import('./views/SetupView.vue')
  open(SetupView, { installFolder: startup.installFolder, problem: err.message }).mount('#app')
})

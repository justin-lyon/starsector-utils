import '@fontsource/roboto/400.css'
import '@fontsource/roboto/500.css'
import '@fontsource/roboto/700.css'
import './reset.css'
import 'vuetify/styles'
import './style.css'
import { createApp } from 'vue'
import { createPinia } from 'pinia'
import { getSetup, loadGameData } from './api/backend.js'
import { vuetify } from './plugins/vuetify.js'
import { logError, logUncaughtErrors } from './utils/log.js'
import { KEEP_OLD_DATA, addGameData, startup } from './utils/startup.js'

logUncaughtErrors()

function open(page, props) {
  const app = createApp(page, props).use(vuetify)
  app.config.errorHandler = (err, _instance, info) => logError(`Error in a page (${info})`, err)
  return app
}

async function start() {
  const { installFolder, ready, picturesFolder, gameVersion, outdated } = await getSetup()
  Object.assign(startup, { installFolder, picturesFolder, gameVersion })
  if (!ready || (outdated && !sessionStorage.getItem(KEEP_OLD_DATA))) {
    const { default: SetupView } = await import('./views/SetupView.vue')
    return open(SetupView, { installFolder, canSkip: ready }).mount('#app')
  }

  addGameData(await loadGameData())
  // These use the game data as soon as they load, so they come after it.
  const [{ default: App }, { default: router }, { loadStores }] = await Promise.all([
    import('./App.vue'),
    import('./router/index.js'),
    import('./stores/index.js'),
  ])
  const pinia = createPinia()
  await loadStores(pinia)
  open(App).use(pinia).use(router).mount('#app')
}

start().catch(async (err) => {
  logError('The app couldn’t start', err)
  const { default: SetupView } = await import('./views/SetupView.vue')
  open(SetupView, { installFolder: startup.installFolder, problem: err.message }).mount('#app')
})

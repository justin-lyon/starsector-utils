import { createRouter, createWebHistory } from 'vue-router'
import {
  mdiBookmarkMultipleOutline,
  mdiEarth,
  mdiHexagonMultipleOutline,
  mdiHomeOutline,
  mdiRocketLaunchOutline,
  mdiStarOutline,
  mdiWrenchOutline,
} from '@mdi/js'
import HomeView from '../views/HomeView.vue'
import { hideItemInfo } from '../composables/useItemInfo.js'

export const APP_NAME = 'Starsector Utils'

/**
 * Every page in the app. The navigation tray and the Home page are both built
 * from this list, so adding a page here is all it takes to make it appear.
 * Home comes first. The order of the others doesn't matter.
 */
export const pages = [
  {
    path: '/',
    name: 'home',
    component: HomeView,
    meta: { title: 'Home', icon: mdiHomeOutline },
  },
  {
    path: '/planet-search',
    name: 'planet-search',
    component: () => import('../views/PlanetSearchView.vue'),
    meta: {
      title: 'Planet Search',
      icon: mdiEarth,
      description: 'Find star systems that contain the planets you want in one of your campaigns.',
    },
  },
  {
    path: '/ship-search',
    name: 'ship-search',
    component: () => import('../views/ShipSearchView.vue'),
    meta: {
      title: 'Ship Search',
      icon: mdiRocketLaunchOutline,
      description:
        'Filter every ship in the game by size, weapons, stats and more, then see its details.',
    },
  },
  {
    path: '/favorite-ships',
    name: 'favorite-ships',
    component: () => import('../views/FavoriteShipsView.vue'),
    meta: {
      title: 'Favorite Ships',
      icon: mdiStarOutline,
      description:
        'Browse just the ships you’ve starred, with the same filters and details as Ship Search.',
    },
  },
  {
    path: '/fitting-planner',
    name: 'fitting-planner',
    component: () => import('../views/FittingPlannerView.vue'),
    meta: {
      title: 'Fitting Planner',
      icon: mdiWrenchOutline,
      description:
        'Fit a ship with weapons, fighters and hullmods, and set its vents and capacitors.',
    },
  },
  {
    path: '/fittings',
    name: 'fittings',
    component: () => import('../views/FittingsView.vue'),
    meta: {
      title: 'Fittings',
      icon: mdiBookmarkMultipleOutline,
      description:
        'Browse the fittings you’ve saved, by name, hull or hullmod, and share them as text.',
    },
  },
  {
    path: '/fleets',
    name: 'fleets',
    component: () => import('../views/FleetsView.vue'),
    meta: {
      title: 'Fleets',
      icon: mdiHexagonMultipleOutline,
      description: 'Group your saved fittings into fleets, each with its own name and description.',
    },
  },
]

const [home, ...others] = pages
/** Every page but Home, in alphabetical order. */
export const tools = others.sort((a, b) => a.meta.title.localeCompare(b.meta.title))
/** The same, with Home first. */
export const trayPages = [home, ...tools]

// Pages reached from another page or the top bar, so they're not in the navigation tray.
const detailPages = [
  {
    path: '/settings',
    name: 'settings',
    component: () => import('../views/SettingsView.vue'),
    meta: { title: 'Settings' },
  },
  {
    path: '/ship/:slug',
    name: 'ship',
    component: () => import('../views/ShipPageView.vue'),
    props: true,
    meta: { title: 'Ship' },
  },
  {
    path: '/fleets/:id',
    name: 'fleet',
    component: () => import('../views/FleetPageView.vue'),
    props: true,
    meta: { title: 'Fleet' },
  },
  {
    path: '/fitting-planner/:slug',
    name: 'fitting-planner-ship',
    component: () => import('../views/FittingPlannerView.vue'),
    // ?saved=id opens a saved fitting.
    props: (route) => ({ slug: route.params.slug, savedId: route.query.saved }),
    meta: { title: 'Fitting Planner' },
  },
]

const router = createRouter({
  history: createWebHistory(),
  routes: [...pages, ...detailPages, { path: '/:unknown(.*)*', redirect: '/' }],
  scrollBehavior: (to, from, savedPosition) => savedPosition ?? { top: 0 },
})

router.afterEach((to) => {
  hideItemInfo()
  document.title = to.name === 'home' ? APP_NAME : `${to.meta.title} · ${APP_NAME}`
})

export default router

import assert from 'node:assert/strict'
import { beforeEach, test } from 'node:test'
import { createPinia } from 'pinia'
import { emptyFit } from '../src/utils/fitting.js'

// Stands in for the Rust side.
const answers = {
  list_drafts: { wolf: { ...emptyFit(), vents: 3 } },
  list_favorite_ships: ['wolf'],
  list_fittings: [{ id: '1', name: 'Dart', shipId: 'wolf', fit: emptyFit(), savedAt: 1 }],
  list_fleets: ['Main', 'Alpha'].map((name) => ({ id: name, name, description: '', fittings: [] })),
}
let failing = false
globalThis.window = {
  __TAURI_INTERNALS__: {
    invoke: async (command) => {
      if (failing) throw 'disk is full'
      return structuredClone(answers[command])
    },
  },
}
console.error = () => {}
const { loadStores } = await import('../src/stores/index.js')
const { useDraftsStore } = await import('../src/stores/drafts.js')
const { useFavoritesStore } = await import('../src/stores/favorites.js')
const { useFleetsStore } = await import('../src/stores/fleets.js')
const { useSavedFittingsStore } = await import('../src/stores/savedFittings.js')

let pinia
beforeEach(() => {
  failing = false
  pinia = createPinia()
})

test('everything the player stored is there when the app opens', async () => {
  await loadStores(pinia)
  assert.equal(useDraftsStore(pinia).fits.wolf.vents, 3)
  assert.ok(useFavoritesStore(pinia).has({ id: 'wolf' }))
  assert.equal(useSavedFittingsStore(pinia).find('1').name, 'Dart')
  assert.deepEqual(
    useFleetsStore(pinia).list.map((f) => f.name),
    ['Alpha', 'Main'],
  )
})

test('the app says so if something can’t be read, instead of opening without it', async () => {
  failing = true
  await assert.rejects(loadStores(pinia), /disk is full/)
})

test('a star changes back if it can’t be stored', async () => {
  await loadStores(pinia)
  const favorites = useFavoritesStore(pinia)
  await favorites.toggle({ id: 'conquest' })
  assert.deepEqual([...favorites.ids], ['wolf', 'conquest'])
  failing = true
  await assert.rejects(favorites.toggle({ id: 'wolf' }), /disk is full/)
  assert.ok(favorites.has({ id: 'wolf' }))
})

import assert from 'node:assert/strict'
import { beforeEach, test } from 'node:test'
import { createPinia, setActivePinia } from 'pinia'
import { emptyFit } from '../src/utils/fitting.js'

// Stands in for the Rust side.
const calls = []
let failing = false
globalThis.window = {
  __TAURI_INTERNALS__: {
    invoke: async (command, args) => {
      if (failing) throw 'disk is full'
      calls.push([command, structuredClone(args)])
    },
  },
}
const { useFleetsStore } = await import('../src/stores/fleets.js')
const { useSavedFittingsStore } = await import('../src/stores/savedFittings.js')
const { fleetSummary } = await import('../src/utils/savedSearch.js')
let fleets
let fittings

/** "a×2 b" for easy comparing. */
const inside = (id) =>
  fleets
    .find(id)
    .fittings.map((f) => (f.count > 1 ? `${f.id}×${f.count}` : f.id))
    .join(' ')
const one = (id) => ({ id, count: 1 })

beforeEach(() => {
  setActivePinia(createPinia())
  fleets = useFleetsStore()
  fittings = useSavedFittingsStore()
  calls.length = 0
})

test('a fleet needs a name that isn’t taken', async () => {
  const a = await fleets.save({ name: ' Main ', description: ' Big guns ' })
  assert.deepEqual([a.name, a.description, a.fittings], ['Main', 'Big guns', []])
  await assert.rejects(fleets.save({ name: '  ' }), /Give the fleet a name/)
  await assert.rejects(fleets.save({ name: 'MAIN' }), /already have/)
  await fleets.addFitting(a.id, 'x')
  await fleets.save({ id: a.id, name: 'main', description: '' })
  assert.deepEqual(fleets.find(a.id), {
    id: a.id,
    name: 'main',
    description: '',
    fittings: [one('x')],
  })
  await fleets.save({ name: 'Alpha' }, [one('x')])
  assert.deepEqual(
    fleets.list.map((f) => f.name),
    ['Alpha', 'main'],
  )
})

test('adding a fitting again adds another ship, and counts can be set', async () => {
  const { id } = await fleets.save({ name: 'Main' }, [one('a')])
  await fleets.addFitting(id, 'b')
  await fleets.addFitting(id, 'b')
  assert.equal(inside(id), 'a b×2')
  await fleets.setCount(id, 'a', 12)
  assert.equal(inside(id), 'a×12 b×2')
  await fleets.setCount(id, 'a', 0)
  await fleets.setCount(id, 'b', 1000)
  assert.equal(inside(id), 'a b×99')
})

test('a removed fitting goes back where it was, with its count', async () => {
  const { id } = await fleets.save({ name: 'Main' }, [one('a'), { id: 'b', count: 3 }, one('c')])
  const undo = await fleets.removeFitting(id, 'b')
  assert.equal(inside(id), 'a c')
  await undo()
  assert.equal(inside(id), 'a b×3 c')
  assert.deepEqual(calls.at(-1), [
    'save_fleet',
    {
      fleet: {
        id,
        name: 'Main',
        description: '',
        fittings: [one('a'), { id: 'b', count: 3 }, one('c')],
      },
    },
  ])
  const restore = await fleets.remove(id)
  assert.equal(fleets.find(id), null)
  await restore()
  assert.equal(inside(id), 'a b×3 c')
})

test('deleting a saved fitting takes it out of its fleets until undone', async () => {
  const wolf = await fittings.save({ name: 'Dart', shipId: 'wolf', fit: emptyFit() })
  const first = await fleets.save({ name: 'One' }, [{ id: wolf.id, count: 4 }, one('z')])
  const second = await fleets.save({ name: 'Two' }, [one('z')])
  const undo = await fittings.remove(wolf.id)
  assert.deepEqual([inside(first.id), inside(second.id)], ['z', 'z'])
  await undo()
  assert.deepEqual([inside(first.id), inside(second.id)], [`${wolf.id}×4 z`, 'z'])
  assert.equal(fittings.list.length, 1)
})

test('totals count every ship', () => {
  const item = (count, deploymentPoints) => ({ count, ship: { stats: { deploymentPoints } } })
  assert.equal(fleetSummary([item(3, 5), item(1, 40)]), '4 / 30 ships · 55 deployment points')
  assert.equal(fleetSummary([item(1, 1)]), '1 / 30 ships · 1 deployment point')
})

test('nothing changes on screen if it can’t be stored', async () => {
  const { id } = await fleets.save({ name: 'Main' }, [one('a'), one('b')])
  failing = true
  await assert.rejects(fleets.reorder(id, ['b', 'a']), /disk is full/)
  await assert.rejects(fleets.removeFitting(id, 'a'), /disk is full/)
  await assert.rejects(fleets.setCount(id, 'a', 5), /disk is full/)
  await assert.rejects(fleets.remove(id), /disk is full/)
  failing = false
  assert.equal(inside(id), 'a b')
})

test('an imported fleet never replaces one, and isn’t added twice', async () => {
  await fleets.save({ name: 'Main' }, [one('z')])
  const shared = {
    name: 'main',
    description: 'Shared',
    fittings: [{ id: 'a', count: 2 }, one('b'), { id: 'a', count: 1 }, { id: 'c', count: 5000 }],
  }
  const { fleet, added } = await fleets.addImported(shared)
  assert.deepEqual([fleet.name, fleet.description, added], ['main (2)', 'Shared', true])
  assert.equal(inside(fleet.id), 'a×3 b c×99')
  assert.deepEqual(await fleets.addImported(shared), { fleet: fleets.find(fleet.id), added: false })
  assert.equal(fleets.list.length, 2)
})

test('fittings can be put in a new order', async () => {
  const { id } = await fleets.save({ name: 'Main' }, ['a', 'b', 'c', 'd'].map(one))
  await fleets.setCount(id, 'c', 3)
  await fleets.reorder(id, ['c', 'a', 'b', 'd'])
  assert.equal(inside(id), 'c×3 a b d')
  // b can't be shown, so it isn't in the new order.
  await fleets.reorder(id, ['d', 'c', 'a'])
  assert.equal(inside(id), 'd c×3 b a')
})

test('moving again before the last move is stored doesn’t lose either', async () => {
  const { id } = await fleets.save({ name: 'Main' }, ['a', 'b', 'c'].map(one))
  // Answer each save only when told to.
  const { invoke } = globalThis.window.__TAURI_INTERNALS__
  const waiting = []
  globalThis.window.__TAURI_INTERNALS__.invoke = () =>
    new Promise((resolve, reject) => waiting.push({ resolve, reject }))
  try {
    const first = fleets.reorder(id, ['b', 'a', 'c'])
    const second = fleets.reorder(id, ['b', 'c', 'a'])
    waiting[0].resolve()
    await first
    assert.equal(inside(id), 'b c a')
    waiting[1].resolve()
    await second
    assert.equal(inside(id), 'b c a')

    // If neither can be stored, it goes back to how it was before both.
    const failures = [fleets.reorder(id, ['c', 'b', 'a']), fleets.reorder(id, ['c', 'a', 'b'])]
    for (const { reject } of waiting.slice(2)) reject('disk is full')
    for (const failure of failures) await assert.rejects(failure, /disk is full/)
    assert.equal(inside(id), 'b c a')
  } finally {
    globalThis.window.__TAURI_INTERNALS__.invoke = invoke
  }
})

test('fleets are in order of name until the player moves one', async () => {
  const names = () => fleets.list.map((f) => f.name).join(' ')
  const ids = {}
  for (const name of ['C', 'A', 'B']) ids[name] = (await fleets.save({ name })).id
  assert.equal(names(), 'A B C')
  failing = true
  await assert.rejects(fleets.reorderFleets([ids.C, ids.A, ids.B]), /disk is full/)
  failing = false
  assert.equal(names(), 'A B C')

  await fleets.reorderFleets([ids.C, ids.A, ids.B])
  assert.equal(names(), 'C A B')
  assert.deepEqual(calls.at(-1), ['save_fleet_order', { ids: [ids.C, ids.A, ids.B] }])

  // New ones go last, and changing or restoring one leaves it where it is.
  await fleets.save({ name: 'AA' })
  await fleets.save({ id: ids.C, name: 'Z' })
  await fleets.addFitting(ids.A, 'x')
  const undo = await fleets.remove(ids.A)
  assert.equal(names(), 'Z B AA')
  await undo()
  assert.equal(names(), 'Z A B AA')
})

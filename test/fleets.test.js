import assert from 'node:assert/strict'
import { beforeEach, test } from 'node:test'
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
const { useFleets } = await import('../src/composables/useFleets.js')
const { useSavedFittings } = await import('../src/composables/useSavedFittings.js')
const { fleets, find, save, addFitting, setCount, removeFitting, remove } = useFleets()
const { fleetSummary } = await import('../src/utils/savedSearch.js')
const fittings = useSavedFittings()

/** "a×2 b" for easy comparing. */
const inside = (id) =>
  find(id)
    .fittings.map((f) => (f.count > 1 ? `${f.id}×${f.count}` : f.id))
    .join(' ')
const one = (id) => ({ id, count: 1 })

beforeEach(() => {
  fleets.value = []
  fittings.saved.value = []
  calls.length = 0
})

test('a fleet needs a name that isn’t taken', async () => {
  const a = await save({ name: ' Main ', description: ' Big guns ' })
  assert.deepEqual([a.name, a.description, a.fittings], ['Main', 'Big guns', []])
  await assert.rejects(save({ name: '  ' }), /Give the fleet a name/)
  await assert.rejects(save({ name: 'MAIN' }), /already have/)
  await addFitting(a.id, 'x')
  await save({ id: a.id, name: 'main', description: '' })
  assert.deepEqual(find(a.id), { id: a.id, name: 'main', description: '', fittings: [one('x')] })
  await save({ name: 'Alpha' }, [one('x')])
  assert.deepEqual(
    fleets.value.map((f) => f.name),
    ['Alpha', 'main'],
  )
})

test('adding a fitting again adds another ship, and counts can be set', async () => {
  const { id } = await save({ name: 'Main' }, [one('a')])
  await addFitting(id, 'b')
  await addFitting(id, 'b')
  assert.equal(inside(id), 'a b×2')
  await setCount(id, 'a', 12)
  assert.equal(inside(id), 'a×12 b×2')
  await setCount(id, 'a', 0)
  await setCount(id, 'b', 1000)
  assert.equal(inside(id), 'a b×99')
})

test('a removed fitting goes back where it was, with its count', async () => {
  const { id } = await save({ name: 'Main' }, [one('a'), { id: 'b', count: 3 }, one('c')])
  const undo = await removeFitting(id, 'b')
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
  const restore = await remove(id)
  assert.equal(find(id), null)
  await restore()
  assert.equal(inside(id), 'a b×3 c')
})

test('deleting a saved fitting takes it out of its fleets until undone', async () => {
  const wolf = await fittings.save({ name: 'Dart', shipId: 'wolf', fit: emptyFit() })
  const first = await save({ name: 'One' }, [{ id: wolf.id, count: 4 }, one('z')])
  const second = await save({ name: 'Two' }, [one('z')])
  const undo = await fittings.remove(wolf.id)
  assert.deepEqual([inside(first.id), inside(second.id)], ['z', 'z'])
  await undo()
  assert.deepEqual([inside(first.id), inside(second.id)], [`${wolf.id}×4 z`, 'z'])
  assert.equal(fittings.saved.value.length, 1)
})

test('totals count every ship', () => {
  const item = (count, deploymentPoints) => ({ count, ship: { stats: { deploymentPoints } } })
  assert.equal(fleetSummary([item(3, 5), item(1, 40)]), '4 ships · 55 deployment points')
  assert.equal(fleetSummary([item(1, 1)]), '1 ship · 1 deployment point')
})

test('nothing changes on screen if it can’t be stored', async () => {
  const { id } = await save({ name: 'Main' }, [one('a')])
  failing = true
  await assert.rejects(removeFitting(id, 'a'), /disk is full/)
  await assert.rejects(setCount(id, 'a', 5), /disk is full/)
  await assert.rejects(remove(id), /disk is full/)
  failing = false
  assert.equal(inside(id), 'a')
})

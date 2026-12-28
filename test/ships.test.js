import assert from 'node:assert/strict'
import { test } from 'node:test'
import { needsGame } from './gameData.js'
import { findShip, ships, withSlugs } from '../src/utils/ships.js'
import { blankFilters, favoriteFilters, searchShips, sortShips } from '../src/utils/shipSearch.js'

const find = (filters, from = ships) =>
  searchShips(from, { ...blankFilters(), ...filters }).results.map((s) => s.id)

test('filters combine', needsGame, () => {
  assert.ok(find({}).length > 100)
  assert.deepEqual(find({ name: 'wolf', excludeVariants: true }), ['wolf'])
  const fast = find({
    sizes: ['FRIGATE'],
    shields: ['PHASE'],
    stats: [{ stat: 'speed', compare: 'min', value: '150' }],
  })
  assert.ok(fast.includes('afflictor') && !fast.includes('wolf'))
  assert.ok(!find({}).includes('wolf_d') && find({ excludeDamaged: false }).includes('wolf_d'))
  assert.ok(!find({}).includes('ziggurat') && find({ showHidden: true }).includes('ziggurat'))
})

test('damaged and hidden ships show among favorites', () => {
  const ship = (id, more) => ({
    id,
    baseId: id,
    name: id,
    damaged: false,
    hidden: false,
    stats: {},
    hullmods: [],
    mounts: [],
    ...more,
  })
  const list = [
    ship('a', { damaged: true }),
    ship('b', { hidden: true }),
    ship('c', { baseId: 'a' }),
  ]
  assert.deepEqual(find(favoriteFilters(), list), ['a', 'b', 'c'])
  assert.deepEqual(find({}, list), ['c'])
})

test('a mount can’t be counted twice', () => {
  const ship = {
    id: 'x',
    name: 'X',
    hidden: false,
    damaged: false,
    stats: {},
    hullmods: [],
    mounts: [
      { size: 'LARGE', type: 'UNIVERSAL', mount: 'TURRET', count: 1 },
      { size: 'LARGE', type: 'ENERGY', mount: 'TURRET', count: 1 },
    ],
  }
  const want = (...types) =>
    find({ mounts: types.map((type) => ({ size: 'LARGE', type, count: 1 })) }, [ship]).length
  assert.equal(want('ENERGY', 'MISSILE'), 1)
  assert.equal(want('BALLISTIC', 'MISSILE'), 0)
})

test('sorting keeps ships without the stat last', () => {
  const s = (id, v) => ({ id, name: id, stats: { shieldEfficiency: v } })
  const order = (desc) =>
    sortShips([s('a', null), s('b', 1), s('c', 0.6)], 'shieldEfficiency', desc).map((x) => x.id)
  assert.deepEqual(
    [order(false), order(true)],
    [
      ['c', 'b', 'a'],
      ['b', 'c', 'a'],
    ],
  )
})

test('every ship has its own page address', needsGame, () => {
  assert.equal(new Set(ships.map((s) => s.slug)).size, ships.length)
  assert.ok(ships.every((s) => /^[a-z0-9]+(-[a-z0-9]+)*$/.test(s.slug)))
  assert.equal(findShip('wolf').id, 'wolf')
  assert.equal(findShip('buffalo-mk-ii').id, 'buffalo2')
  assert.equal(findShip('nope'), null)
  assert.deepEqual(
    withSlugs([
      { id: 'a_1', name: 'Same' },
      { id: 'a_2', name: 'Same' },
    ]).map((s) => s.slug),
    ['same', 'a-2'],
  )
})

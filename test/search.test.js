import assert from 'node:assert/strict'
import { test } from 'node:test'
import { assign, lightYears, searchSystems } from '../src/utils/search.js'
import { hazardOf } from '../src/utils/gameData.js'

const planet = (id, type, conditions = [], extra = {}) => ({
  id,
  name: id,
  type,
  conditions,
  hazard: hazardOf(conditions),
  survey: 'FULL',
  colony: null,
  ...extra,
})
const system = (id, planets, extra = {}) => ({ id, name: id, planets, hidden: false, ...extra })
const ids = (r) => r.results.map((x) => x.system.id)

test('all requested planets must be in the same system', () => {
  const systems = [
    system('both', [planet('a', 'terran'), planet('b', 'gas_giant')]),
    system('one', [planet('c', 'terran')]),
  ]
  assert.deepEqual(ids(searchSystems(systems, [{ type: 'Terran' }, { type: 'Gas Giant' }])), [
    'both',
  ])
})

test('one planet cannot satisfy two requests', () => {
  const systems = [system('s', [planet('a', 'terran', ['habitable'])])]
  assert.deepEqual(
    ids(searchSystems(systems, [{ type: 'Terran' }, { conditions: ['habitable'] }])),
    [],
  )
  assert.deepEqual(ids(searchSystems(systems, [{ type: 'Terran', count: 2 }])), [])
})

test('a loose request gives way to a strict one', () => {
  const planets = [planet('a', 'terran', ['habitable']), planet('b', 'barren', ['habitable'])]
  assert.ok(assign(planets, [{ conditions: ['habitable'] }, { type: 'Terran' }]))
})

test('a grade also accepts better grades, but not worse', () => {
  const systems = [
    system('rich', [planet('a', 'barren', ['ore_rich'])]),
    system('sparse', [planet('b', 'barren', ['ore_sparse'])]),
    system('rare', [planet('c', 'barren', ['rare_ore_rich'])]),
  ]
  assert.deepEqual(ids(searchSystems(systems, [{ conditions: ['ore_moderate'] }])), ['rich'])
})

test('type variants with the same in-game name match together', () => {
  const systems = [system('s', [planet('a', 'barren'), planet('b', 'barren_castiron')])]
  assert.deepEqual(searchSystems(systems, [{ type: 'Barren' }]).results[0].matches, ['a', 'b'])
})

test('filters: surveyed, colonized, hazard, hidden, blank', () => {
  const systems = [
    system('unsurveyed', [planet('a', 'terran', [], { survey: 'NONE' })]),
    system('colony', [planet('b', 'terran', [], { colony: { faction: 'hegemony' } })]),
    system('harsh', [planet('c', 'terran', ['very_hot'])]),
    system('secret', [planet('d', 'terran')], { hidden: true }),
  ]
  const terran = [{ type: 'Terran' }]
  assert.deepEqual(ids(searchSystems(systems, terran, { surveyedOnly: true })), ['colony', 'harsh'])
  assert.deepEqual(ids(searchSystems(systems, terran, { excludeColonizedPlanets: true })), [
    'unsurveyed',
    'harsh',
  ])
  assert.deepEqual(ids(searchSystems(systems, [{ type: 'Terran', maxHazard: 125 }])), [
    'unsurveyed',
    'colony',
  ])
  assert.equal(searchSystems(systems, terran).hiddenCount, 1)
  assert.equal(searchSystems(systems, terran, { showHidden: true }).results.length, 4)
  assert.equal(searchSystems(systems, [{ conditions: [], name: '' }]).results.length, 0)
})

test('excluding colonized systems drops the whole system', () => {
  const systems = [
    system(
      'mixed',
      [planet('a', 'terran', [], { colony: { faction: 'hegemony' } }), planet('b', 'terran')],
      { colonized: true },
    ),
    system('empty', [planet('c', 'terran')], { colonized: false }),
  ]
  const terran = [{ type: 'Terran' }]
  assert.deepEqual(ids(searchSystems(systems, terran, { excludeColonizedPlanets: true })), [
    'mixed',
    'empty',
  ])
  assert.deepEqual(ids(searchSystems(systems, terran, { excludeColonizedSystems: true })), [
    'empty',
  ])
})

test('hazard and distance use the game’s numbers', () => {
  assert.equal(hazardOf(['habitable', 'hot', 'poor_light', 'solar_array']), 0.75)
  assert.equal(lightYears({ x: 0, y: 0 }, { x: 6000, y: 8000 }), 5)
})

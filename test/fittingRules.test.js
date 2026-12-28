import assert from 'node:assert/strict'
import { test } from 'node:test'
import { needsGame } from './gameData.js'
import {
  addHullmodProblem,
  cleanFit,
  emptyFit,
  fitFromLoadout,
  fitProblems,
  fluxLimit,
  fluxStats,
  hullmodById,
  loadouts,
  openBays,
  pointsUsed,
  slotAccepts,
} from '../src/utils/fitting.js'
import { ships } from '../src/utils/ships.js'

const ship = (id) => ships.find((s) => s.id === id)
const fit = (changes) => ({ ...emptyFit(), ...changes })
const problem = (id, mod, changes, builtIn = false) =>
  addHullmodProblem(ship(id), fit(changes), hullmodById.get(mod), builtIn)

test('mounts take the right weapons', () => {
  const ok = (size, type, wSize, mountType) =>
    slotAccepts({ size, type }, { size: wSize, mountType })
  assert.ok(
    ok('SMALL', 'ENERGY', 'SMALL', 'ENERGY') &&
      ok('SMALL', 'HYBRID', 'SMALL', 'ENERGY') &&
      ok('SMALL', 'UNIVERSAL', 'SMALL', 'MISSILE'),
  )
  assert.ok(
    !ok('SMALL', 'HYBRID', 'SMALL', 'MISSILE') && !ok('SMALL', 'ENERGY', 'MEDIUM', 'ENERGY'),
  )
  assert.ok(ok('MEDIUM', 'BALLISTIC', 'SMALL', 'BALLISTIC'), 'one size down in its own type')
  assert.ok(
    !ok('MEDIUM', 'HYBRID', 'SMALL', 'BALLISTIC') &&
      !ok('MEDIUM', 'UNIVERSAL', 'SMALL', 'BALLISTIC'),
    'not in a mixed mount',
  )
  assert.ok(!ok('LARGE', 'BALLISTIC', 'SMALL', 'BALLISTIC'), 'not two sizes down')
  assert.ok(
    ok('SMALL', 'BALLISTIC', 'SMALL', 'HYBRID') && !ok('SMALL', 'SYNERGY', 'SMALL', 'HYBRID'),
    'mixed weapons',
  )
})

test('every preset in the game loads whole and within budget', needsGame, () => {
  for (const l of loadouts) {
    const s = ship(l.shipId)
    const loaded = fitFromLoadout(s, l)
    const slots = new Set(s.slots.map((x) => x.id))
    const expected = l.weaponGroups
      .flatMap((g) => Object.keys(g.weapons))
      .filter((id) => slots.has(id))
    assert.deepEqual(Object.keys(loaded.weapons).sort(), expected.sort(), l.id)
    assert.equal(loaded.wings.length, l.wings.length, l.id)
    assert.deepEqual(
      fitProblems(s, loaded).filter((p) => !p.includes('normal limit')),
      [],
      l.id,
    )
  }
})

test('points and flux add up', needsGame, () => {
  const wolf = ship('wolf')
  const f = fit({
    weapons: { 'WS 001': 'taclaser' },
    hullmods: ['heavyarmor'],
    sMods: ['hardenedshieldemitter'],
    vents: 10,
    capacitors: 5,
  })
  const used = pointsUsed(wolf, f)
  assert.deepEqual([used.hullmods, used.flux, used.total], [8, 15, 8 + 15 + used.weapons])
  assert.deepEqual(fluxStats(wolf, f), { capacity: 3250, dissipation: 250 })
  assert.match(
    fitProblems(
      wolf,
      fit({
        hullmods: [
          'safetyoverrides',
          'heavyarmor',
          'targetingunit',
          'hardenedshieldemitter',
          'missleracks',
          'fluxdistributor',
          'fluxcoil',
          'advancedoptics',
          'hardened_subsystems',
        ],
      }),
    )[0],
    /Over budget/,
  )
})

test('hullmod restrictions', needsGame, () => {
  assert.equal(problem('wolf', 'heavyarmor'), null)
  assert.match(problem('paragon', 'safetyoverrides'), /capital/)
  assert.match(problem('afflictor', 'hardenedshieldemitter'), /no shields/)
  assert.match(problem('wolf', 'phase_anchor'), /phase ships/)
  assert.match(problem('wolf', 'dedicated_targeting_core'), /hull size/)
  assert.match(
    problem('conquest', 'targetingunit', { hullmods: ['dedicated_targeting_core'] }),
    /Dedicated Targeting Core/,
  )
  assert.match(
    problem('wolf', 'expanded_cargo_holds', {
      hullmods: ['augmentedengines', 'additional_berthing'],
    }),
    /logistics/,
  )
  assert.equal(
    problem('wolf', 'expanded_cargo_holds', {
      hullmods: ['augmentedengines'],
      sMods: ['additional_berthing'],
    }),
    null,
  )
  assert.match(problem('wolf', 'safetyoverrides', {}, true), /built in/)
  assert.match(
    problem('wolf', 'heavyarmor', { sMods: ['turretgyros', 'autorepair'] }, true),
    /Only 2/,
  )
})

test('fighter bays', needsGame, () => {
  assert.equal(openBays(ship('legion'), emptyFit()), 4)
  assert.equal(openBays(ship('tempest'), emptyFit()), 0)
  assert.equal(openBays(ship('eagle'), fit({ hullmods: ['converted_hangar'] })), 1)
  assert.equal(openBays(ship('invictus'), fit({ hullmods: ['converted_hangar'] })), 2)
})

test('a saved fit with stale parts is cleaned up', needsGame, () => {
  const clean = cleanFit(ship('wolf'), {
    weapons: { 'WS 001': 'gone', nope: 'taclaser' },
    wings: ['talon_wing'],
    hullmods: ['gone', 'heavyarmor'],
    sMods: ['heavyarmor'],
    vents: 99,
    capacitors: 'x',
  })
  assert.deepEqual(clean, {
    weapons: {},
    wings: [],
    hullmods: [],
    sMods: ['heavyarmor'],
    vents: 10,
    capacitors: 0,
    name: '',
    gameVersion: null,
  })
})

test('capacitors and vents stop at the ordnance points left', () => {
  const ship = { size: 'FRIGATE', stats: { ordnancePoints: 12 }, hullmods: [] }
  const fit = (capacitors, vents) => ({ ...emptyFit(), capacitors, vents })
  assert.equal(fluxLimit(ship, fit(0, 0), 'vents'), 10)
  assert.equal(fluxLimit(ship, fit(9, 1), 'vents'), 3)
  assert.equal(fluxLimit(ship, fit(9, 3), 'vents'), 3)
  // Already over budget, such as from adding a weapon: it can go down but not up.
  assert.equal(fluxLimit(ship, fit(9, 8), 'capacitors'), 9)
})

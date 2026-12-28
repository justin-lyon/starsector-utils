import assert from 'node:assert/strict'
import { test } from 'node:test'
import { needsGame } from './gameData.js'
import {
  cleanFit,
  emptyFit,
  fitFromLoadout,
  isOtherVersion,
  loadouts,
  sameFit,
  weaponById,
} from '../src/utils/fitting.js'
import { decodeString, encodeFittings, encodeFleet } from '../src/utils/fittingCode.js'
import { firing, itemInfo } from '../src/utils/itemInfo.js'
import { describeSaved, savedOptions, searchSaved } from '../src/utils/savedSearch.js'
import { ships } from '../src/utils/ships.js'

const ship = (id) => ships.find((s) => s.id === id)

test('every preset survives export and import', needsGame, () => {
  const list = loadouts.map((l) => ({
    name: `${l.name || l.id} ✦`,
    shipId: l.shipId,
    fit: fitFromLoadout(ship(l.shipId), l),
  }))
  const code = encodeFittings(list)
  assert.match(code, /^SSU1\.[\w-]+$/)
  const back = decodeString(code)
  assert.deepEqual([back.fittings.length, back.unknownShips, back.leftOut], [list.length, 0, 0])
  back.fittings.forEach((f, i) => {
    assert.equal(f.name, list[i].name)
    assert.equal(f.shipId, list[i].shipId)
    assert.ok(sameFit(f.fit, list[i].fit), list[i].name)
  })
})

test('a string can have line breaks, and bad ones are explained', needsGame, () => {
  const code = encodeFittings([{ name: 'Mine', shipId: 'wolf', fit: { ...emptyFit(), vents: 5 } }])
  assert.equal(decodeString(`  ${code.slice(0, 20)}\n${code.slice(20)}\n`).fittings[0].fit.vents, 5)
  assert.throws(() => decodeString(' '), /Paste/)
  assert.throws(() => decodeString('hello'), /isn’t a string from Starsector Utils/)
  assert.throws(() => decodeString(code.slice(0, -12)), /damaged or incomplete/)
  assert.throws(() => decodeString('SSU1.!!!'), /damaged or incomplete/)
})

test('import copes with unknown ships, unknown items and wrong types', needsGame, () => {
  const code = encodeFittings([
    { name: 'A', shipId: 'not_a_ship', fit: emptyFit() },
    {
      name: 7,
      shipId: 'wolf',
      fit: {
        weapons: { 'WS 001': 'nope', x: 3 },
        wings: 'x',
        hullmods: ['heavyarmor', 'nope', {}],
        sMods: null,
        vents: 'lots',
        capacitors: 9999,
      },
    },
  ])
  const { fittings, unknownShips, leftOut } = decodeString(code)
  assert.equal(unknownShips, 1)
  assert.equal(leftOut, 2)
  assert.deepEqual(fittings, [
    {
      name: 'Wolf Fitting',
      shipId: 'wolf',
      fit: { ...emptyFit(), hullmods: ['heavyarmor'], capacitors: 10, gameVersion: null },
    },
  ])
})

test('a whole fleet survives export and import', needsGame, () => {
  const wolf = (name, count, changes) => ({
    name,
    shipId: 'wolf',
    fit: { ...emptyFit(), ...changes },
    count,
  })
  const code = encodeFleet({
    name: 'Zagan Patrol ✦',
    description: 'Two lines\nof notes',
    fittings: [wolf('A', 12, { vents: 3 }), wolf('B', 1, { hullmods: ['heavyarmor'] })],
  })
  assert.match(code, /^SSF1\.[\w-]+$/)
  const { fleet, fittings } = decodeString(code)
  assert.deepEqual(fleet, { name: 'Zagan Patrol ✦', description: 'Two lines\nof notes' })
  assert.deepEqual(
    fittings.map((f) => [f.name, f.count, f.fit.vents, f.fit.hullmods]),
    [
      ['A', 12, 3, []],
      ['B', 1, 0, ['heavyarmor']],
    ],
  )
  assert.equal(decodeString(encodeFittings(fittings)).fleet, null)
  assert.throws(() => decodeString(code.replace('SSF1', 'SSU1')), /damaged/)
})

test('fittings over budget aren’t imported', needsGame, () => {
  const over = { ...emptyFit(), hullmods: ['safetyoverrides', 'heavyarmor', 'fluxdistributor'] }
  for (const id of ['hardenedshieldemitter', 'targetingunit', 'missleracks', 'fluxcoil'])
    over.hullmods.push(id)
  over.vents = over.capacitors = 10
  const wolf = (name, fit) => ({ name, shipId: 'wolf', fit })
  const { fittings, overBudget } = decodeString(
    encodeFittings([wolf('Too much', over), wolf('Fine', emptyFit())]),
  )
  assert.deepEqual([fittings.map((f) => f.name), overBudget], [['Fine'], 1])
  assert.ok(describeSaved({ id: '1', savedAt: 1, ...wolf('Too much', over) }).over > 0)
})

test('saved fittings are found by words, hull and hullmods', needsGame, () => {
  const save = (id, shipId, name, changes) =>
    describeSaved({
      id,
      shipId,
      name,
      savedAt: 1,
      fit: cleanFit(ship(shipId), { ...emptyFit(), ...changes }),
    })
  const list = [
    save('1', 'wolf', 'Fast', { hullmods: ['heavyarmor'], sMods: ['hardenedshieldemitter'] }),
    save('2', 'wolf', 'Slow', { hullmods: ['heavyarmor'] }),
    save('3', 'conquest', 'Big', {}),
  ]
  const ids = (f) =>
    searchSaved(list, { text: '', hulls: [], hullmods: [], ...f })
      .map((s) => s.id)
      .join('')
  assert.equal(ids({}), '123')
  assert.equal(ids({ text: null }), '123')
  assert.equal(ids({ text: 'wolf FAST' }), '1')
  assert.equal(ids({ text: 'heavy armor' }), '12')
  assert.equal(ids({ hulls: ['conquest', 'wolf'] }), '123')
  assert.equal(ids({ hullmods: ['heavyarmor', 'hardenedshieldemitter'] }), '1')
  assert.equal(ids({ hullmods: ['hbi'] }), '3', 'hullmods that come with the ship count')
  assert.deepEqual(
    savedOptions(list).hulls.map((o) => o.title),
    ['Conquest', 'Wolf'],
  )
  assert.equal(describeSaved({ id: '4', shipId: 'gone', name: 'x', fit: emptyFit() }), null)
})

test('weapon figures match the game’s', needsGame, () => {
  const dps = (id) => Math.round(firing(weaponById.get(id)).dps)
  assert.deepEqual(
    [dps('heavyac'), dps('railgun'), dps('hephag'), dps('taclaser')],
    [214, 167, 480, 75],
  )
  assert.equal(Math.round(firing(weaponById.get('hveldriver')).fluxPerSecond), 175)
})

test('every item has details with its numbers filled in', needsGame, () => {
  for (const [kind, list] of [
    ['weapon', [...weaponById.values()].filter((w) => !w.builtInOnly).map((w) => w.id)],
    ['hullmod', ['converted_hangar', 'heavyarmor', 'targetingunit', 'comp_armor']],
  ])
    for (const id of list)
      assert.doesNotMatch(
        JSON.stringify(itemInfo({ kind, id, ship: ship('wolf'), fit: emptyFit() })),
        /%s|NaN|undefined|Infinity/,
        id,
      )
})

test('a fitting keeps its game version, and an older one is flagged', needsGame, () => {
  const wolf = ship('wolf')
  assert.equal(emptyFit().gameVersion, '2.0a')
  assert.equal(cleanFit(wolf, undefined).gameVersion, '2.0a')
  const [old, current, unknown] = ['1.0a', '2.0a', undefined].map((gameVersion) => ({
    ...emptyFit(),
    vents: 1,
    gameVersion,
  }))
  const shared = decodeString(
    encodeFittings(
      [old, current, unknown].map((fit, i) => ({ name: `F${i}`, shipId: 'wolf', fit })),
    ),
  ).fittings
  assert.deepEqual(
    shared.map((f) => f.fit.gameVersion),
    ['1.0a', '2.0a', null],
  )
  assert.deepEqual(
    shared.map((f) => isOtherVersion(f.fit)),
    [true, false, false],
  )
  assert.deepEqual(
    shared.map((f) => describeSaved({ id: '1', savedAt: 1, ...f }).otherVersion),
    [true, false, false],
  )
})

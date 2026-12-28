import assert from 'node:assert/strict'
import { test } from 'node:test'
import { needsGame } from './gameData.js'
import { emptyFit, weaponById } from '../src/utils/fitting.js'
import { fluxBuildUp, timeToFull, weaponFlux } from '../src/utils/flux.js'
import { ships } from '../src/utils/ships.js'

const gun = (stats) => ({ beam: false, barrels: 1, stats })
const beam = (stats) => ({ beam: true, barrels: 1, stats })

test('flux is averaged over the whole firing cycle', () => {
  assert.equal(weaponFlux(gun({ fluxPerShot: 50, chargeDown: 0.5 })).rate, 100)
  assert.equal(
    weaponFlux(gun({ fluxPerShot: 50, burstSize: 3, burstDelay: 0.5, chargeDown: 2 })).rate,
    50,
  )
  assert.equal(weaponFlux(beam({ fluxPerSecond: 60, chargeUp: 0.1, chargeDown: 0.1 })).rate, 60)
  assert.equal(weaponFlux(gun({ damagePerShot: 100, chargeDown: 1 })).rate, 0)
  assert.equal(weaponFlux(beam({})).rate, 0)
})

test('a weapon with charges slows down once they’re used up', () => {
  // Ten shots a second, two of them refilled, so forty charges last five seconds.
  assert.deepEqual(
    weaponFlux(gun({ fluxPerShot: 10, chargeDown: 0.1, ammo: 40, ammoPerSecond: 2 })),
    { rate: 100, sustained: 20, lasts: 5 },
  )
  assert.deepEqual(
    weaponFlux(gun({ fluxPerShot: 10, chargeDown: 1, ammo: 40, ammoPerSecond: 2 })),
    { rate: 10, sustained: 10, lasts: Infinity },
  )
  assert.equal(weaponFlux(gun({ fluxPerShot: 10, chargeDown: 1, ammo: 3 })).sustained, 0)
})

test('time to full flux allows for charges running out', () => {
  const charged = { rate: 100, sustained: 20, lasts: 5 }
  assert.equal(timeToFull(1000, 50, []), 20)
  assert.equal(timeToFull(1000, 0, []), null)
  assert.equal(timeToFull(1000, -50, []), null)
  assert.equal(timeToFull(400, 100, [charged]), 4)
  assert.equal(timeToFull(700, 100, [charged]), 15)
  assert.equal(timeToFull(700, 60, [charged]), null)
})

test('matches the game’s own figures', needsGame, () => {
  // The Tachyon Lance is listed at 462 flux per second.
  assert.equal(Math.round(weaponFlux(weaponById.get('tachyonlance')).rate), 462)
  const ship = (id) => ships.find((s) => s.id === id)
  const wolf = fluxBuildUp(ship('wolf'), {
    ...emptyFit(),
    weapons: { 'WS 001': 'pulselaser' },
    vents: 5,
  })
  assert.deepEqual(
    [wolf.shields, Math.round(wolf.weapons), Math.round(wolf.net), wolf.secondsToFull.toFixed(1)],
    [60, 240, 100, '22.5'],
  )
  // Weapons built into the ship count too, and a phase ship has no shields.
  assert.equal(Math.round(fluxBuildUp(ship('onslaught'), emptyFit()).weapons), 1500)
  assert.equal(fluxBuildUp(ship('afflictor'), emptyFit()).shields, 0)
  for (const s of ships)
    assert.ok(
      Number.isFinite(fluxBuildUp(s, emptyFit()).net) || s.stats.fluxDissipation == null,
      s.id,
    )
})

// How fast a ship's flux builds up with its shields raised and every weapon firing.
import { fluxStats, weaponById, weapons } from './fitting.js'
import { firing } from './itemInfo.js'

const weaponByName = new Map(weapons.map((w) => [w.name, w]))

/**
 * Average flux per second over a weapon's whole firing cycle. `rate` holds while it has charges or
 * ammo, which last for `lasts` seconds, and `sustained` is what it can keep up after that.
 */
export function weaponFlux(w) {
  const s = w.stats
  let perShot = s.fluxPerShot ?? 0
  let shotsPerSecond = 0
  if (w.beam) {
    // A constant beam. A burst beam has a duration, as its burst size.
    if (!s.burstSize) return steady(s.fluxPerSecond ?? 0)
    const ramps = (s.chargeUp ?? 0) + (s.chargeDown ?? 0)
    // The beam costs a third as much on average while it's building up or fading.
    perShot = (s.fluxPerSecond ?? 0) * (s.burstSize + ramps / 3)
    shotsPerSecond = 1 / (s.burstSize + ramps + (s.burstDelay ?? 0))
  } else {
    const { burst, cycle } = firing(w)
    if (cycle) shotsPerSecond = burst / cycle
  }
  const rate = perShot * shotsPerSecond
  const refill = s.ammoPerSecond ?? 0
  if (!rate || !s.ammo || refill >= shotsPerSecond) return steady(rate)
  return { rate, sustained: perShot * refill, lasts: s.ammo / (shotsPerSecond - refill) }
}
const steady = (rate) => ({ rate, sustained: rate, lasts: Infinity })

/** Seconds until flux is full, starting from none, or null if it never is. */
export function timeToFull(capacity, net, sources) {
  let level = 0
  let time = 0
  const limited = sources.filter((s) => s.lasts < Infinity).sort((a, b) => a.lasts - b.lasts)
  for (const { rate, sustained, lasts } of [
    ...limited,
    { rate: 0, sustained: 0, lasts: Infinity },
  ]) {
    if (net > 0 && level + net * (lasts - time) >= capacity) return time + (capacity - level) / net
    if (lasts === Infinity) return null
    level = Math.max(0, level + net * (lasts - time))
    time = lasts
    net -= rate - sustained
  }
}

/** Flux per second from shields and weapons, and what's left of it after dissipation. */
export function fluxBuildUp(ship, fit) {
  const { capacity, dissipation } = fluxStats(ship, fit)
  const fitted = [
    ...Object.values(fit.weapons).map((id) => weaponById.get(id)),
    ...ship.weapons.map((name) => weaponByName.get(name)),
  ]
  const sources = fitted.filter(Boolean).map(weaponFlux)
  const sum = (key) => sources.reduce((total, s) => total + s[key], 0)
  const shields = ship.stats.shieldUpkeep ?? 0
  const net = shields + sum('rate') - dissipation
  return {
    shields,
    weapons: sum('rate'),
    net,
    sustainedNet: shields + sum('sustained') - dissipation,
    secondsToFull: timeToFull(capacity, net, sources),
  }
}

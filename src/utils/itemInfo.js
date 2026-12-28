// Puts together what the details popover says about a weapon, fighter wing or hullmod.
import { MOUNT_SIZES, MOUNT_TYPES } from './shipSearch.js'
import {
  hullmodById,
  hullmodCost,
  hullmodProblem,
  weaponById,
  weaponCost,
  wingById,
} from './fitting.js'

export const DAMAGE_TYPES = {
  KINETIC: { name: 'Kinetic', effect: '200% vs shields, 50% vs armor' },
  HIGH_EXPLOSIVE: { name: 'High Explosive', effect: '200% vs armor, 50% vs shields' },
  FRAGMENTATION: { name: 'Fragmentation', effect: '25% vs shields and armor, 100% vs hull' },
  ENERGY: { name: 'Energy', effect: '100% vs shields, armor and hull' },
}

const whole = (n) => Math.round(n).toLocaleString()
const short = (n) => Number(n.toFixed(n < 10 ? 2 : 1)).toLocaleString()
/** Leave out rows with nothing to say. */
const rows = (list) => list.filter(([, value]) => value != null && value !== '')

/** Damage and flux worked out from the weapon's firing cycle. Beams give theirs per second already. */
export function firing(w) {
  const s = w.stats
  if (w.beam)
    return {
      dps: s.damagePerSecond,
      fluxPerSecond: s.fluxPerSecond,
      fluxPerDamage: s.damagePerSecond ? s.fluxPerSecond / s.damagePerSecond : null,
    }
  const hits = w.warheads?.count ?? 1
  const damage = (w.warheads?.damage ?? s.damagePerShot ?? 0) * hits * w.barrels
  const burst = Math.max(1, s.burstSize ?? 1)
  const cycle = (s.chargeUp ?? 0) + (s.chargeDown ?? 0) + (burst - 1) * (s.burstDelay ?? 0)
  const perSecond = (amount) => (cycle ? (amount * burst) / cycle : null)
  const dps = perSecond(damage)
  const sustained = s.ammoPerSecond ? damage * s.ammoPerSecond : null
  return {
    damage,
    burst,
    cycle,
    dps,
    // Once its charges run out, a weapon is held back by how fast they return.
    sustainedDps: sustained && sustained < dps ? sustained : null,
    fluxPerSecond: perSecond(s.fluxPerShot ?? 0),
    fluxPerDamage: damage ? (s.fluxPerShot ?? 0) / damage : null,
  }
}

function damageText(w, { damage, burst }) {
  if (!damage) return null
  const each = w.warheads?.damage ?? w.stats.damagePerShot
  const hits = damage / each
  const perShot = hits > 1 ? `${whole(each)} × ${hits}` : whole(each)
  return burst > 1 ? `${perShot}, in bursts of ${burst}` : perShot
}

function weaponInfo(w, { ship, fit }) {
  const s = w.stats
  const f = firing(w)
  const type = DAMAGE_TYPES[w.damageType]
  const pulsed = w.beam && s.burstSize > 0
  const cost = ship && fit ? weaponCost(ship, fit, w) : s.ordnancePoints
  const mount =
    w.mountType === w.type
      ? MOUNT_TYPES[w.type]
      : `${MOUNT_TYPES[w.type]}, fits ${MOUNT_TYPES[w.mountType]} mounts`
  return {
    title: w.name,
    subtitle: [`${MOUNT_SIZES[w.size]} ${mount}`, w.role, w.tech].filter(Boolean).join(' · '),
    layers: [w.sprite, w.gunSprite],
    rows: rows([
      ['Ordnance Points', cost],
      ['Range', s.range && whole(s.range)],
      ['Damage Type', f.dps || f.damage ? type?.name : null],
      ['Damage', damageText(w, f)],
      ['EMP Damage', s.emp ? `${whole(s.emp)}${w.beam ? ' / sec' : ''}` : null],
      [
        pulsed ? 'Damage While Firing' : 'Damage per Second',
        !w.hideDps && f.dps ? (pulsed ? `${whole(f.dps)} / sec` : whole(f.dps)) : null,
      ],
      [
        'Damage per Second, Out of Charges',
        !w.hideDps && f.sustainedDps ? whole(f.sustainedDps) : null,
      ],
      ['Beam Duration', pulsed ? `${short(s.burstSize)} sec` : null],
      [
        pulsed ? 'Flux While Firing' : 'Flux per Second',
        f.fluxPerSecond
          ? pulsed
            ? `${whole(f.fluxPerSecond)} / sec`
            : whole(f.fluxPerSecond)
          : f.dps || f.damage
            ? 'None'
            : null,
      ],
      ['Flux per Damage', f.fluxPerDamage ? short(f.fluxPerDamage) : null],
      [
        w.type === 'BALLISTIC' || w.type === 'MISSILE' ? 'Ammo' : 'Charges',
        s.ammo ? whole(s.ammo) : null,
      ],
      ['Reload Rate', s.ammo && s.ammoPerSecond ? `${short(s.ammoPerSecond)} / sec` : null],
      ['Missile Speed', w.speed],
      ['Tracking', w.tracking],
      ['Turn Rate', s.turnRate ? `${whole(s.turnRate)}° / sec` : null],
    ]),
    highlight: (f.dps || f.damage) && type ? type.effect : null,
    text:
      [w.pointDefense && 'Point defense: shoots down missiles and fighters.', w.notes]
        .filter(Boolean)
        .join('\n\n') || null,
    lore: w.description,
  }
}

function wingInfo(w) {
  const s = w.stats
  return {
    title: w.name,
    subtitle: ['Fighter Wing', w.role, w.tech].filter(Boolean).join(' · '),
    layers: [w.sprite],
    rows: rows([
      ['Ordnance Points', s.ordnancePoints ?? 0],
      ['Craft', w.craft],
      ['Hull', s.hull && whole(s.hull)],
      ['Armor', s.armor && whole(s.armor)],
      ['Top Speed', s.speed && whole(s.speed)],
      ['Engagement Range', s.range && whole(s.range)],
      ['Refit Time', s.refitTime ? `${short(s.refitTime)} sec per craft` : null],
      ['Crew per Craft', s.crew],
    ]),
    lore: w.description,
  }
}

function hullmodInfo(m, { ship, fit, builtIn, comesWithShip }) {
  const costs = Object.values(m.cost)
  const installable = costs.some(Boolean)
  const cost = ship && installable && !comesWithShip ? (builtIn ? 0 : hullmodCost(ship, m)) : null
  return {
    title: m.name,
    subtitle: [m.damage ? 'Damage' : 'Hullmod', m.categories.join(', '), m.tech]
      .filter(Boolean)
      .join(' · '),
    layers: [m.sprite],
    rows: rows([
      ['Ordnance Points', cost],
      ['By Hull Size', installable ? costs.join(' / ') : null],
    ]),
    problem: ship && fit && !comesWithShip ? hullmodProblem(ship, fit, m) : null,
    text: m.description ?? m.summary,
    builtInText: m.sModDescription,
    builtIn,
  }
}

/** Details for the popover, or null for something this game version doesn't have. */
export function itemInfo(target) {
  const [lookup, build] = {
    weapon: [weaponById, weaponInfo],
    wing: [wingById, wingInfo],
    hullmod: [hullmodById, hullmodInfo],
  }[target.kind]
  const item = lookup.get(target.id)
  return item ? build(item, target) : null
}

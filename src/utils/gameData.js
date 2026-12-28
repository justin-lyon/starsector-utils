// Names, hazard values and colours taken from Starsector's own data files
// (planets.json, market_conditions.csv, condition_gen_data.csv).
// Anything a mod adds that isn't listed here still works: it is shown under a
// name made from its id.

const P = (name, color) => ({ name, color })

export const PLANET_TYPES = {
  gas_giant: P('Gas Giant', '#dcb464'),
  ice_giant: P('Ice Giant', '#78aad2'),
  lava: P('Volcanic', '#d77337'),
  lava_minor: P('Volcanic', '#d77337'),
  frozen: P('Frozen', '#e1e1ff'),
  frozen1: P('Frozen', '#e1e1ff'),
  frozen2: P('Frozen', '#e1e1ff'),
  frozen3: P('Frozen', '#e1e1ff'),
  barren: P('Barren', '#787d82'),
  barren_castiron: P('Barren', '#787d82'),
  barren2: P('Barren', '#787d82'),
  barren3: P('Barren', '#787d82'),
  barren_venuslike: P('Barren', '#787d82'),
  toxic: P('Toxic', '#ffeb64'),
  toxic_cold: P('Toxic', '#ffeb64'),
  jungle: P('Jungle', '#7fd69a'),
  terran: P('Terran', '#9bb9ff'),
  'terran-eccentric': P('Terran Eccentric', '#8caadc'),
  desert: P('Desert', '#c8aa91'),
  desert1: P('Desert', '#c8aa91'),
  arid: P('Arid', '#d1a67d'),
  cryovolcanic: P('Cryovolcanic', '#9bafff'),
  rocky_metallic: P('Rocky Metallic', '#8a8a66'),
  rocky_unstable: P('Rocky Unstable', '#866f4f'),
  rocky_ice: P('Rocky Ice', '#9b9b9b'),
  water: P('Water', '#2d62ae'),
  irradiated: P('Irradiated', '#c8a0f0'),
  'barren-bombarded': P('Barren-Bombarded', '#66676a'),
  'barren-desert': P('Barren-Desert', '#a57864'),
  tundra: P('Tundra', '#82bec8'),
}

export const STAR_TYPES = {
  star_neutron: P('Neutron Star', '#aabeff'),
  black_hole: P('Black Hole', '#643c64'),
  star_yellow: P('Yellow Star', '#ffff00'),
  star_white: P('White Dwarf', '#ffffff'),
  star_blue_giant: P('Blue Giant', '#7fbeff'),
  star_blue_supergiant: P('Blue Supergiant', '#7fbeff'),
  star_orange: P('Orange Star', '#ff8728'),
  star_orange_giant: P('Orange Giant', '#ff8728'),
  star_red_giant: P('Red Giant', '#ff3b30'),
  star_red_supergiant: P('Red Supergiant', '#ff3b30'),
  star_red_dwarf: P('Red Dwarf', '#ff3b30'),
  star_browndwarf: P('Brown Dwarf', '#f04b14'),
  nebula_center_old: P('Nebula', '#ffa12e'),
  nebula_center_average: P('Nebula', '#9678f0'),
  nebula_center_young: P('Nebula', '#2878ff'),
}

// Conditions that come in grades, worst to best. Asking for one grade also
// accepts every better one.
export const TIERS = {
  Ore: ['ore_sparse', 'ore_moderate', 'ore_abundant', 'ore_rich', 'ore_ultrarich'],
  'Rare ore': [
    'rare_ore_sparse',
    'rare_ore_moderate',
    'rare_ore_abundant',
    'rare_ore_rich',
    'rare_ore_ultrarich',
  ],
  Volatiles: ['volatiles_trace', 'volatiles_diffuse', 'volatiles_abundant', 'volatiles_plentiful'],
  Organics: ['organics_trace', 'organics_common', 'organics_abundant', 'organics_plentiful'],
  Farmland: ['farmland_poor', 'farmland_adequate', 'farmland_rich', 'farmland_bountiful'],
  Ruins: ['ruins_scattered', 'ruins_widespread', 'ruins_extensive', 'ruins_vast'],
}

const C = (name, hazard = 0) => ({ name, hazard })

export const CONDITIONS = {
  habitable: C('Habitable', -0.25),
  mild_climate: C('Mild Climate', -0.25),
  solar_array: C('Orbital Solar Array'),
  water_surface: C('Water-covered Surface', 0.25),
  low_gravity: C('Low Gravity', 0.25),
  high_gravity: C('High Gravity', 0.5),
  cold: C('Cold', 0.25),
  very_cold: C('Extreme Cold', 0.5),
  hot: C('Hot', 0.25),
  very_hot: C('Extreme Heat', 0.5),
  no_atmosphere: C('No Atmosphere', 0.5),
  thin_atmosphere: C('Thin Atmosphere', 0.25),
  toxic_atmosphere: C('Toxic Atmosphere', 0.5),
  dense_atmosphere: C('Dense Atmosphere', 0.5),
  extreme_weather: C('Extreme Weather', 0.25),
  tectonic_activity: C('Tectonic Activity', 0.25),
  extreme_tectonic_activity: C('Extreme Tectonic Activity', 0.5),
  poor_light: C('Poor Light', 0.25),
  dark: C('Darkness', 0.5),
  irradiated: C('Irradiated', 0.5),
  inimical_biosphere: C('Inimical Biosphere', 0.25),
  meteor_impacts: C('Meteor Impacts', 0.5),
  pollution: C('Pollution', 0.25),
  decivilized: C('Decivilized', 0.25),
  decivilized_subpop: C('Decivilized Subpopulation', 0.25),
  volturnian_lobster_pens: C('Volturnian Lobster Pens'),
  ore_sparse: C('Sparse Ore'),
  ore_moderate: C('Moderate Ore'),
  ore_abundant: C('Abundant Ore'),
  ore_rich: C('Rich Ore'),
  ore_ultrarich: C('Ultrarich Ore'),
  rare_ore_sparse: C('Sparse Rare Ore'),
  rare_ore_moderate: C('Moderate Rare Ore'),
  rare_ore_abundant: C('Abundant Rare Ore'),
  rare_ore_rich: C('Rich Rare Ore'),
  rare_ore_ultrarich: C('Ultrarich Rare Ore'),
  volatiles_trace: C('Trace Volatiles'),
  volatiles_diffuse: C('Diffuse Volatiles'),
  volatiles_abundant: C('Abundant Volatiles'),
  volatiles_plentiful: C('Plentiful Volatiles'),
  organics_trace: C('Trace Organics'),
  organics_common: C('Common Organics'),
  organics_abundant: C('Abundant Organics'),
  organics_plentiful: C('Plentiful Organics'),
  farmland_poor: C('Poor Farmland'),
  farmland_adequate: C('Adequate Farmland'),
  farmland_rich: C('Rich Farmland'),
  farmland_bountiful: C('Bountiful Farmland'),
  ruins_scattered: C('Scattered Ruins'),
  ruins_widespread: C('Widespread Ruins'),
  ruins_extensive: C('Extensive Ruins'),
  ruins_vast: C('Vast Ruins'),
}

// Conditions that aren't planet features worth searching: colony state
// (population, events, politics) and old tags that only repeat the planet type.
const NOT_SEARCHABLE = new Set([
  'uninhabitable',
  'ice',
  'desert',
  'arid',
  'water',
  'jungle',
  'terran',
  'barren_marginal',
  'twilight',
  'tundra',
  'cryovolcanic',
  'urbanized_polity',
  'industrial_polity',
  'rural_polity',
  'large_refugee_population',
  'vice_demand',
  'organized_crime',
  'frontier',
  'shipbreaking_center',
  'trade_center',
  'abandoned_station',
  'cottage_industry',
  'outpost',
  'luddic_majority',
  'stealth_minefields',
  'regional_capital',
  'free_market',
  'closed_immigration',
  'dissident',
  'headquarters',
  'hydroponics_complex',
  'recent_unrest',
  'rogue_ai_core',
  'ai_core_admin',
  'pirate_activity',
  'hostile_activity',
  'piracy_respite',
  'established_polity',
  'blockaded',
  'pather_cells',
  'shipping_disruption',
  'comm_relay',
  'nex_faction_condition',
  'IndEvo_ressCond',
])
export const isPlanetCondition = (id) =>
  !NOT_SEARCHABLE.has(id) && !/^(population_\d+|event_)/.test(id)

const FACTIONS = {
  player: 'You',
  hegemony: 'Hegemony',
  independent: 'Independent',
  persean: 'Persean League',
  tritachyon: 'Tri-Tachyon',
  sindrian_diktat: 'Sindrian Diktat',
  luddic_church: 'Luddic Church',
  luddic_path: 'Luddic Path',
  pirates: 'Pirates',
}

export function humanize(id) {
  const words = id
    .replace(/^IndEvo_/, '')
    .replace(/([a-z])([A-Z])/g, '$1 $2')
    .replace(/[_-]+/g, ' ')
    .trim()
  return words.charAt(0).toUpperCase() + words.slice(1)
}
export const typeInfo = (id) =>
  PLANET_TYPES[id] ?? STAR_TYPES[id] ?? { name: humanize(id), color: '#a0a4ab' }
export const conditionName = (id) => CONDITIONS[id]?.name ?? humanize(id)
export const factionName = (id) => FACTIONS[id] ?? humanize(id)

/** Hazard as a fraction (1 = 100%), the way the game adds it up. */
export function hazardOf(conditions) {
  // An orbital solar array cancels Hot and Poor Light.
  const suppressed = conditions.includes('solar_array') ? ['hot', 'poor_light'] : []
  return conditions.reduce(
    (sum, id) => sum + (suppressed.includes(id) ? 0 : (CONDITIONS[id]?.hazard ?? 0)),
    1,
  )
}

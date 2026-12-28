// Gets campaigns from the Rust side ready for Planet Search.
import { hazardOf, isPlanetCondition } from './gameData.js'

/** When a campaign was saved. The game writes it like "2026-12-25 15:01:06.375 UTC". */
function savedAt({ saved, modified }) {
  const time = Date.parse((saved ?? '').replace(' ', 'T').replace(' UTC', 'Z'))
  return new Date(Number.isNaN(time) ? modified : time)
}

/** Campaigns for the list, most recently saved first. */
export function campaignList(campaigns) {
  return campaigns
    .map((c) => ({
      id: c.id,
      name: c.character ?? c.id,
      savedAt: savedAt(c),
      // The game counts years as cycles.
      details: [
        c.level && `Level ${c.level}`,
        c.gameDate && `Cycle ${new Date(c.gameDate).getUTCFullYear()}`,
        c.location,
      ]
        .filter(Boolean)
        .join(' · '),
    }))
    .sort((a, b) => b.savedAt - a.savedAt)
}

/** Keep each planet's own conditions, and work out its hazard from them. */
export function prepareCampaign(save) {
  for (const system of save.systems) {
    for (const planet of system.planets) {
      planet.conditions = planet.conditions.filter(isPlanetCondition)
      planet.hazard = hazardOf(planet.conditions)
    }
  }
  return save
}

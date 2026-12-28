import assert from 'node:assert/strict'
import { test } from 'node:test'
import { campaignList, prepareCampaign } from '../src/utils/campaigns.js'

test('campaigns are listed newest first, with what’s known about each', () => {
  const list = campaignList([
    {
      id: 'save_Old_1',
      character: null,
      level: null,
      location: null,
      gameDate: null,
      saved: null,
      modified: Date.UTC(2020, 0, 1),
    },
    {
      id: 'save_New_2',
      character: 'New',
      level: 7,
      location: 'Hyperspace',
      gameDate: -55608407792000,
      saved: '2026-12-25 15:01:06.375 UTC',
      modified: 5,
    },
  ])
  assert.deepEqual(
    list.map((c) => [c.name, c.details]),
    [
      ['New', 'Level 7 · Cycle 207 · Hyperspace'],
      ['save_Old_1', ''],
    ],
  )
  assert.equal(list[0].savedAt.toISOString(), '2026-12-25T15:01:06.375Z')
})

test('planets keep their own conditions and get a hazard rating', () => {
  const planet = { conditions: ['habitable', 'population_5', 'very_hot', 'free_market'] }
  prepareCampaign({ systems: [{ planets: [planet] }] })
  assert.deepEqual(planet, { conditions: ['habitable', 'very_hot'], hazard: 1.25 })
})

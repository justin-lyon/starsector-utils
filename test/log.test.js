import assert from 'node:assert/strict'
import { beforeEach, test } from 'node:test'

// Stands in for the Rust side, which writes the log file.
const logged = []
let logWorks = true
globalThis.window = {
  __TAURI_INTERNALS__: {
    invoke: async (command, args) => {
      if (command !== 'plugin:log|log') throw 'The disk is full'
      if (!logWorks) throw 'no log'
      logged.push(args.message)
    },
  },
}
console.error = () => {}
const { logError } = await import('../src/utils/log.js')
const { listFleets } = await import('../src/api/backend.js')

beforeEach(() => {
  logged.length = 0
  logWorks = true
})

test('a failed command is logged, and still reaches the page', async () => {
  await assert.rejects(listFleets(), /The disk is full/)
  assert.deepEqual(logged, ['list_fleets failed: The disk is full'])
})

test('an error is logged with where it came from', () => {
  logError('Opening', new Error('Broken'))
  assert.match(logged[0], /^Opening: Error: Broken\n\s+at /)
})

test('a log that can’t be written doesn’t cause more trouble', async () => {
  logWorks = false
  logError('Opening', 'Broken')
  await new Promise((resolve) => setImmediate(resolve))
  assert.deepEqual(logged, [])
})

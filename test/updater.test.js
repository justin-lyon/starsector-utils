import assert from 'node:assert/strict'
import { beforeEach, test } from 'node:test'

// Stands in for the Rust side, which is what talks to GitHub.
let answer = null
let download = async () => {}
let calls = []
globalThis.window = {
  __TAURI_INTERNALS__: {
    transformCallback: (callback) => {
      globalThis.window.lastCallback = callback
      return 1
    },
    invoke: async (command, args) => {
      calls.push(command)
      if (command === 'plugin:updater|check') {
        if (answer instanceof Error) throw answer.message
        return answer
      }
      if (command === 'plugin:updater|download_and_install') return download(args.onEvent)
    },
  },
}
const { useUpdater } = await import('../src/composables/useUpdater.js')
const updater = useUpdater()
const { update, status, progress, error, hidden, check, install, hide } = updater
const newer = { rid: 1, currentVersion: '0.1.0', version: '0.2.0', rawJson: {} }
console.error = () => {}

beforeEach(() => {
  answer = null
  download = async () => {}
  calls = []
  update.value = null
  status.value = null
  error.value = ''
})

test('says when there’s nothing newer', async () => {
  await check()
  assert.deepEqual([update.value, status.value, error.value], [null, 'current', ''])
})

test('offers a newer version, again after Later if asked', async () => {
  answer = newer
  await check({ quiet: true })
  assert.equal(update.value.version, '0.2.0')
  hide()
  assert.equal(hidden.value, true)
  await check()
  assert.equal(hidden.value, false)
})

test('being offline is only mentioned if the player asked', async () => {
  answer = new Error('no network')
  await check({ quiet: true })
  assert.deepEqual([status.value, error.value], [null, ''])
  await check()
  assert.match(error.value, /Couldn’t check for updates/)
})

test('installs, then restarts', async () => {
  answer = newer
  await check()
  await install()
  assert.deepEqual(calls, [
    'plugin:updater|check',
    'plugin:updater|download_and_install',
    'plugin:process|restart',
  ])
})

test('a failed download can be tried again', async () => {
  answer = newer
  await check()
  download = async () => {
    throw 'connection lost'
  }
  await install()
  assert.match(error.value, /Couldn’t install the update.*github\.com/)
  assert.deepEqual(
    [status.value, update.value.version, calls.includes('plugin:process|restart')],
    [null, '0.2.0', false],
  )
  download = async () => {}
  await install()
  assert.equal(error.value, '')
  assert.ok(calls.includes('plugin:process|restart'))
})

test('shows how much has been downloaded', async () => {
  answer = newer
  await check()
  const seen = []
  update.value.downloadAndInstall = async (onEvent) => {
    onEvent({ event: 'Started', data: { contentLength: 200 } })
    onEvent({ event: 'Progress', data: { chunkLength: 50 } })
    seen.push([status.value, progress.value])
    onEvent({ event: 'Finished' })
    seen.push(status.value)
  }
  await install()
  assert.deepEqual(seen, [['downloading', 25], 'installing'])
})

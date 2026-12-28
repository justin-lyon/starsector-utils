import assert from 'node:assert/strict'
import { beforeEach, test } from 'node:test'
import { createPinia, setActivePinia } from 'pinia'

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
const { useUpdaterStore } = await import('../src/stores/updater.js')
let updater
const newer = { rid: 1, currentVersion: '0.1.0', version: '0.2.0', rawJson: {} }
console.error = () => {}

beforeEach(() => {
  answer = null
  download = async () => {}
  calls = []
  setActivePinia(createPinia())
  updater = useUpdaterStore()
})

test('says when there’s nothing newer', async () => {
  await updater.check()
  assert.deepEqual([updater.update, updater.status, updater.error], [null, 'current', ''])
})

test('offers a newer version, again after Later if asked', async () => {
  answer = newer
  await updater.check({ quiet: true })
  assert.equal(updater.update.version, '0.2.0')
  updater.hide()
  assert.equal(updater.hidden, true)
  await updater.check()
  assert.equal(updater.hidden, false)
})

test('being offline is only mentioned if the player asked', async () => {
  answer = new Error('no network')
  await updater.check({ quiet: true })
  assert.deepEqual([updater.status, updater.error], [null, ''])
  await updater.check()
  assert.match(updater.error, /Couldn’t check for updates/)
})

test('installs, then restarts', async () => {
  answer = newer
  await updater.check()
  await updater.install()
  assert.deepEqual(calls, [
    'plugin:updater|check',
    'plugin:updater|download_and_install',
    'plugin:process|restart',
  ])
})

test('a failed download can be tried again', async () => {
  answer = newer
  await updater.check()
  download = async () => {
    throw 'connection lost'
  }
  await updater.install()
  assert.match(updater.error, /Couldn’t install the update.*github\.com/)
  assert.deepEqual(
    [updater.status, updater.update.version, calls.includes('plugin:process|restart')],
    [null, '0.2.0', false],
  )
  download = async () => {}
  await updater.install()
  assert.equal(updater.error, '')
  assert.ok(calls.includes('plugin:process|restart'))
})

test('shows how much has been downloaded', async () => {
  answer = newer
  await updater.check()
  const seen = []
  updater.update.downloadAndInstall = async (onEvent) => {
    onEvent({ event: 'Started', data: { contentLength: 200 } })
    onEvent({ event: 'Progress', data: { chunkLength: 50 } })
    seen.push([updater.status, updater.progress])
    onEvent({ event: 'Finished' })
    seen.push(updater.status)
  }
  await updater.install()
  assert.deepEqual(seen, [['downloading', 25], 'installing'])
})

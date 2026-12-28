// Fails if a release couldn't be used as an update: the private key in GitHub's
// secrets has to be there, and has to go with the public key in tauri.conf.json.
import { spawnSync } from 'node:child_process'
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import process from 'node:process'
import { pathToFileURL } from 'node:url'

/** The id inside a public key or a signature. A key and its signatures share one. Null if it can't be read. */
export function keyId(encoded) {
  const line = Buffer.from(encoded.trim(), 'base64').toString().split('\n')[1] ?? ''
  const bytes = Buffer.from(line, 'base64')
  return bytes.length >= 42 ? bytes.subarray(2, 10).toString('hex') : null
}

function problem() {
  const { pubkey } = JSON.parse(readFileSync('src-tauri/tauri.conf.json', 'utf8')).plugins.updater
  const wanted = keyId(pubkey)
  if (!wanted) return 'The public key in src-tauri/tauri.conf.json is missing or incomplete.'
  if (!process.env.TAURI_SIGNING_PRIVATE_KEY)
    return 'The TAURI_SIGNING_PRIVATE_KEY secret is missing from the repository’s settings.'

  const folder = mkdtempSync(path.join(os.tmpdir(), 'update-key-'))
  try {
    const file = path.join(folder, 'test.txt')
    writeFileSync(file, 'test')
    const { status } = spawnSync(
      process.execPath,
      ['node_modules/@tauri-apps/cli/tauri.js', 'signer', 'sign', file],
      { stdio: 'ignore', timeout: 60000 },
    )
    if (status !== 0)
      return 'The private key can’t be used. Check both TAURI_SIGNING_PRIVATE_KEY and TAURI_SIGNING_PRIVATE_KEY_PASSWORD.'
    return keyId(readFileSync(`${file}.sig`, 'utf8')) === wanted
      ? null
      : 'The private key doesn’t go with the public key in src-tauri/tauri.conf.json.'
  } finally {
    rmSync(folder, { recursive: true, force: true })
  }
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  const found = problem()
  if (found) {
    console.error(`::error::${found} See "Updates" in AGENTS.md.`)
    process.exitCode = 1
  } else console.log('The update key is set up.')
}

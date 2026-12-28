// Writes dist/licenses.txt, with the licenses of every library built into the
// app. Most of them ask for that. It runs after Vite, as part of `tauri build`.
import { execFileSync } from 'node:child_process'
import { readFileSync, readdirSync, writeFileSync } from 'node:fs'
import path from 'node:path'
import process from 'node:process'
import { pathToFileURL } from 'node:url'

const LICENSE_FILE = /^(licen[cs]e|copying|notice|copyright|unlicense)/i

/** What the license files in a library's folder say. */
function licenseTexts(folder) {
  return readdirSync(folder, { withFileTypes: true })
    .filter((entry) => entry.isFile() && LICENSE_FILE.test(entry.name))
    .map((entry) =>
      readFileSync(path.join(folder, entry.name), 'utf8').replace(/\r\n/g, '\n').trim(),
    )
}

/** The npm packages the app uses, and the ones those use. */
function npmLibraries() {
  const { packages } = JSON.parse(readFileSync('package-lock.json', 'utf8'))
  return Object.entries(packages)
    .filter(([folder, info]) => folder && !info.dev && !info.optional && !info.peer)
    .map(([folder]) => {
      const { name, version, license, repository } = JSON.parse(
        readFileSync(path.join(folder, 'package.json'), 'utf8'),
      )
      return {
        name,
        version,
        license,
        link: repository?.url ?? repository,
        texts: licenseTexts(folder),
      }
    })
}

/** The Rust crates that end up in the app on this system. Leaves out ones only used to build or test it. */
function rustLibraries() {
  const target =
    process.env.TAURI_ENV_TARGET_TRIPLE ||
    /host: (.*)/.exec(execFileSync('rustc', ['-vV'], { encoding: 'utf8' }))[1]
  const args = ['metadata', '--format-version', '1', '--locked', '--filter-platform', target]
  const { packages, resolve } = JSON.parse(
    execFileSync('cargo', args, { cwd: 'src-tauri', encoding: 'utf8', maxBuffer: 2 ** 28 }),
  )
  const nodes = new Map(resolve.nodes.map((node) => [node.id, node]))
  const used = new Set()
  const visit = (id) => {
    if (used.has(id)) return
    used.add(id)
    for (const { pkg, dep_kinds: kinds } of nodes.get(id).deps)
      if (kinds.some(({ kind }) => kind === null)) visit(pkg)
  }
  visit(resolve.root)
  return packages
    .filter((crate) => used.has(crate.id) && crate.id !== resolve.root)
    .map((crate) => ({
      name: crate.name,
      version: crate.version,
      license: crate.license,
      link: crate.repository,
      texts: licenseTexts(path.dirname(crate.manifest_path)),
    }))
}

/** One document, with each license text written once for all the libraries that share it. */
export function licenseDocument(libraries) {
  const sorted = libraries.toSorted((a, b) => a.name.localeCompare(b.name))
  const byText = new Map()
  for (const { name, version, texts } of sorted) {
    for (const text of texts) byText.set(text, [...(byText.get(text) ?? []), `${name} ${version}`])
  }
  const line = '-'.repeat(80)
  return [
    'Starsector Utils is built with these libraries.',
    sorted
      .map((l) =>
        [`${l.name} ${l.version}`, l.license ?? 'see below', l.link].filter(Boolean).join(' - '),
      )
      .join('\n'),
    ...[...byText].map(([text, names]) => `${line}\n${names.join(', ')}\n${line}\n\n${text}`),
  ].join('\n\n')
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) {
  const libraries = [...npmLibraries(), ...rustLibraries()]
  writeFileSync('dist/licenses.txt', licenseDocument(libraries))
  console.log(`Wrote the licenses of ${libraries.length} libraries.`)
}

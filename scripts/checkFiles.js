// Fails if Git is tracking anything that looks like it came from Starsector.
// The game's files are licensed, so none of them belong in this repository.
import { execFileSync } from 'node:child_process'
import { statSync } from 'node:fs'
import path from 'node:path'
import process from 'node:process'
import { pathToFileURL } from 'node:url'

const MAX_BYTES = 200 * 1024

// The app's own icons are the only pictures allowed.
const ICONS = /^(app-icon\.svg|src-tauri\/icons\/[^/]+\.(png|ico|icns))$/

// Imported game data is JSON, so each JSON file has to be listed here.
const JSON_FILES = new Set([
  '.vscode/extensions.json',
  'package-lock.json',
  'package.json',
  'src-tauri/capabilities/default.json',
  'src-tauri/tauri.conf.json',
  'src-tauri/tauri.release.conf.json',
])

// Every other kind of file this project uses. Anything else is refused.
const FILE_TYPES = new Set([
  '.css',
  '.html',
  '.js',
  '.lock',
  '.md',
  '.rs',
  '.sql',
  '.toml',
  '.vue',
  '.yml',
])
const FILE_NAMES = new Set([
  '.gitattributes',
  '.gitignore',
  '.prettierignore',
  'LICENSE',
  'pre-commit',
])

/** Why a file isn't allowed in the repository, or null if it's fine. */
export function problemWith(file, bytes = 0) {
  if (ICONS.test(file) || file === 'package-lock.json') return null
  const type = path.posix.extname(file).toLowerCase()
  if (type === '.json') {
    if (!JSON_FILES.has(file)) return 'is JSON that is not on the list of allowed files'
  } else if (!FILE_TYPES.has(type) && !FILE_NAMES.has(path.posix.basename(file))) {
    return 'is not a kind of file this project uses'
  }
  return bytes > MAX_BYTES ? 'is unusually large' : null
}

function main() {
  const files = execFileSync('git', ['ls-files', '-z'], { encoding: 'utf8' })
    .split('\0')
    .filter(Boolean)
  const problems = files.flatMap((file) => {
    const problem = problemWith(file, statSync(file, { throwIfNoEntry: false })?.size)
    return problem ? [`  ${file} ${problem}`] : []
  })
  if (!problems.length) return console.log(`Checked ${files.length} files. No game files found.`)

  console.error(`These may be game files, which must not be published:\n${problems.join('\n')}\n`)
  console.error('To leave one out, run: git rm --cached <file>')
  console.error('If it really belongs to this project, allow it in scripts/checkFiles.js.')
  process.exitCode = 1
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? '').href) main()

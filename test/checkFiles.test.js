import assert from 'node:assert/strict'
import test from 'node:test'
import { problemWith } from '../scripts/checkFiles.js'

test("allows the project's own files", () => {
  for (const file of [
    'src/App.vue',
    'src-tauri/src/lib.rs',
    'src-tauri/icons/icon.png',
    'app-icon.svg',
    'package.json',
    '.gitignore',
    '.github/workflows/test.yml',
  ]) {
    assert.equal(problemWith(file, 1000), null, file)
  }
})

test('refuses game files and data made from them', () => {
  for (const file of [
    'public/ships/wolf/wolf_base.png',
    'src/data/ships.json',
    'hullmods.json',
    'data/hulls/wolf.ship',
    'data/hulls/ship_data.csv',
    'saves/campaign.xml',
    'starfarer.api.zip',
    'starfarer_obf.jar',
    'sounds/music.ogg',
    'src-tauri/icons/ships/wolf.png',
    'starsector-utils.db',
  ]) {
    assert.ok(problemWith(file, 1000), file)
  }
})

test('refuses large files', () => {
  assert.ok(problemWith('src/utils/ships.js', 5_000_000))
})

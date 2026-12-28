import assert from 'node:assert/strict'
import { test } from 'node:test'
import { licenseDocument } from '../scripts/licenses.js'

test('lists every library, and writes shared license texts once', () => {
  const text = licenseDocument([
    {
      name: 'b',
      version: '2.0.0',
      license: 'MIT',
      link: 'https://example.com/b',
      texts: ['Same text'],
    },
    { name: 'a', version: '1.0.0', license: 'MIT', texts: ['Same text', 'A notice'] },
    { name: 'c', version: '3.0.0', texts: [] },
  ])
  assert.match(
    text,
    /a 1\.0\.0 - MIT\nb 2\.0\.0 - MIT - https:\/\/example\.com\/b\nc 3\.0\.0 - see below/,
  )
  assert.equal(text.split('Same text').length, 2)
  assert.match(text, /a 1\.0\.0, b 2\.0\.0\n-+\n\nSame text/)
  assert.match(text, /A notice/)
})

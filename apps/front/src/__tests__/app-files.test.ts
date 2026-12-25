import { readdirSync, readFileSync } from 'node:fs'
import { join } from 'node:path'

import { describe, expect, it } from 'bun:test'

const APP = join(import.meta.dir, '../app')
const files = readdirSync(APP, { recursive: true, withFileTypes: true })
  .filter((entry) => entry.isFile())
  .map((entry) => join(entry.parentPath, entry.name).slice(APP.length + 1))

/** The names that Next.js reads below app/. Anything else belongs elsewhere (AGENTS.md, section 3). */
const RESERVED = [
  /^(page|layout|template|loading|error|global-error|not-found|default)\.tsx$/,
  /^(route|sitemap|robots|manifest)\.ts$/,
  /^(icon|apple-icon|opengraph-image|twitter-image)\.(tsx|png|jpg|svg|ico)$/,
  /^favicon\.ico$/,
]

it('app/ only has files that Next.js reads', () => {
  const others = files.filter(
    (file) => !RESERVED.some((name) => name.test(file.split('/').pop() ?? '')),
  )
  expect(others).toEqual([])
})

describe('every page has a title and a description', () => {
  it.each(files.filter((file) => /(^|\/)page\.tsx$/.test(file)))(
    '%s',
    (file) => {
      expect(readFileSync(join(APP, file), 'utf8')).toMatch(
        /export (const metadata\b[^]*?title:[^]*?description:|async function generateMetadata\b)/,
      )
    },
  )
})

import { describe, expect, it } from 'bun:test'

import { commitOf, stepsOf } from '../yeollin-steps'

const A = 'a'.repeat(40)
const B = 'b'.repeat(40)
const cms = (commit: string) =>
  `source = "git+https://github.com/dev-five-git/yeollin-cms?tag=v0.1.1#${commit}"\n`

describe('commitOf', () => {
  it.each([
    ['with a tag', cms(A) + cms(A)],
    ['with a branch', cms(A).replace('tag=v0.1.1', 'branch=main')],
    ['without either', cms(A).replace('?tag=v0.1.1', '')],
    [
      'next to something else from git',
      `source = "git+https://github.com/dev-five-git/other?branch=main#${B}"\n${cms(A)}`,
    ],
  ])('%s', (_, lock) => {
    expect(commitOf(lock)).toBe(A)
  })

  it.each([
    ['nothing', 'source = "registry+https://example.com"', 'no Yeollin CMS'],
    ['two commits', cms(A) + cms(B), 'twice'],
  ])('refuses %s', (_, lock, reason) => {
    expect(() => commitOf(lock)).toThrow(reason)
  })
})

describe('stepsOf', () => {
  it.each([
    [['init', 'orders'], '.', ['init', 'orders']],
    [['plugin', 'add', 'orders'], 'apps/admin', ['plugin', 'add', 'orders']],
    [
      ['dev', '--copy-mode'],
      'apps/admin',
      ['dev', '--internal-frontend-port', '3002', '--copy-mode'],
    ],
  ])('%p', (given, dir, args) => {
    expect(stepsOf(given)).toEqual([{ args, dir, own: true }])
  })

  it('checks types where everything is put together', () => {
    const dirs = stepsOf(['typecheck']).map(({ dir }) => dir)
    expect(dirs).toEqual([
      'apps/admin',
      'apps/admin/.yeollin/app',
      'apps/admin/.yeollin/app',
    ])
  })
})

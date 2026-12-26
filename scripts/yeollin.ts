/**
 * Runs the command of Yeollin CMS: `bun yeollin <command>` from the root of the repository.
 *
 * The command brings the screens of the CMS along, so it has to be of the same commit as the
 * crates in Cargo.lock. It is built once for each commit and kept in `target/yeollin`.
 */
import { existsSync, readFileSync, rmSync } from 'node:fs'
import { join } from 'node:path'

import { commitOf, REPOSITORY, stepsOf } from './yeollin-steps'

const root = join(import.meta.dir, '..')

function run(command: string[], cwd: string, env = {}) {
  const { exitCode } = Bun.spawnSync(command, {
    cwd,
    env: { ...process.env, ...env },
    stdio: ['inherit', 'inherit', 'inherit'],
  })
  if (exitCode !== 0) process.exit(exitCode ?? 1)
}

function installed() {
  const commit = commitOf(readFileSync(join(root, 'Cargo.lock'), 'utf8'))
  const all = join(root, 'target/yeollin')
  const own = join(all, commit)
  const name = process.platform === 'win32' ? 'yeollin.exe' : 'yeollin'
  const command = join(own, 'bin', name)
  if (!existsSync(command)) {
    rmSync(all, { force: true, recursive: true })
    const source = ['--git', REPOSITORY, '--rev', commit, 'yeollin-cli']
    run(
      ['cargo', 'install', '--locked', '--debug', '--root', own, ...source],
      root,
      // In a folder with the command of another commit, cargo takes that one for this one.
      { CARGO_TARGET_DIR: join(own, 'build') },
    )
    rmSync(join(own, 'build'), { force: true, recursive: true })
  }
  return command
}

for (const { args, dir, own } of stepsOf(process.argv.slice(2)))
  run(own ? [installed(), ...args] : args, join(root, dir))

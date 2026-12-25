export const REPOSITORY = 'https://github.com/dev-five-git/yeollin-cms'

const ADMIN = 'apps/admin'
/** Where the build puts the screens of the CMS and of all plugins together. */
const SCREENS = `${ADMIN}/.yeollin/app`

/** The commit of the CMS that this repository uses. */
export function commitOf(lock: string): string {
  const commits = new Set(
    [...lock.matchAll(/git\+(\S+?)(?:\?\S*?)?#([0-9a-f]{40})"/g)]
      .filter(([, address]) => address === REPOSITORY)
      .map(([, , commit]) => commit),
  )
  const [commit, other] = commits
  if (!commit) throw new Error('Cargo.lock has no Yeollin CMS.')
  if (other)
    throw new Error(
      `Cargo.lock has Yeollin CMS twice (${commit}, ${other}). Every entry in Cargo.toml has to name the same branch.`,
    )
  return commit
}

export interface Step {
  args: string[]
  dir: string
  /** Whether `args` are for the command of the CMS. */
  own: boolean
}

/** What to run for `bun yeollin <args>`, and where. */
export function stepsOf(args: string[]): Step[] {
  const own = (dir: string, ...rest: string[]) => ({
    args: rest,
    dir,
    own: true,
  })
  const other = (dir: string, ...rest: string[]) => ({
    args: rest,
    dir,
    own: false,
  })
  switch (args[0]) {
    // `plugins/` is at the root.
    case 'init':
      return [own('.', ...args)]
    // apps/front has 3000.
    case 'dev':
      return [
        own(ADMIN, 'dev', '--internal-frontend-port', '3002', ...args.slice(1)),
      ]
    // The types of the CMS and of a plugin meet only in what the build puts together.
    case 'typecheck':
      return [
        own(ADMIN, 'prebuild'),
        other(SCREENS, 'bun', 'install'),
        other(SCREENS, 'bun', 'x', 'tsc', '--noEmit'),
      ]
    default:
      return [own(ADMIN, ...args)]
  }
}

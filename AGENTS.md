# AGENTS.md

Conventions for agents working in a repository created from `service-template`.
Read this before writing code. The rules here are the ones that have actually
been broken, not a general style guide.

## What this project is

| Part | Stack |
|------|-------|
| `apps/front` | **Next.js App Router**, run by [vinext](https://vinext.dev/) on Vite. What customers see |
| `apps/admin` | **[Yeollin CMS](https://github.com/dev-five-git/yeollin-cms)** (열린 CMS), a Rust program that brings its own screens. See section 8 |
| `plugins/*` | The features of the admin, one plugin each |
| `apis/api` | Rust / Axum ([vespera](https://github.com/dev-five-git/vespera)), schemas in `vespertide.json`. Owns the data of the service |
| `crates/service-api` | How plugins call `apis/api` |
| `apps/app` | Only if there is a mobile or desktop app: **Tauri**. See section 9 |
| Styling | `@devup-ui/react`, `@devup-ui/components`, `@devup-ui/reset-css` |
| API client | `@devup-api/fetch`, `@devup-api/react-query` (generated from `openapi.json`) |
| Package manager | **bun** workspaces (`apps/*`, `plugins/*`) and one Cargo workspace |
| Lint | `oxlint` with the config from `eslint-plugin-devup`, React Compiler rules included |
| React Compiler | `vinext({ react: { compiler: true } })` + `oxc-transform-react` |
| TypeScript | `apps/front`: TS 7 (`@typescript/native`). Root `typescript`: TS 6 alias for lint tooling |
| Rust | The version in `rust-toolchain.toml`, on your machine, in CI, and in the images |
| Agent tooling | [devup-mcp](https://github.com/dev-five-git/devup-mcp), see section 7 |

## 1. `apps/front` is a Next App Router project. `vite.config.ts` does not say otherwise.

**`vinext` is a drop-in replacement for the `next` CLI that runs Next.js on
Vite.** So a perfectly normal App Router app here has a `vite.config.ts`, no
`next.config.ts`, and uses `@devup-ui/vite-plugin`. None of that makes it a
Vite SPA.

The evidence is in `apps/front/package.json`:

```jsonc
"scripts": { "dev": "vinext dev", "build": "vinext build", "start": "vinext start" },
"dependencies": { "vinext": "...", "react": "^19" }
```

and in `apps/front/src/app/layout.tsx`, which imports `from 'next'`.

**Therefore:**

- Routing is **file routing** under `src/app/`. One directory per route.
- There is **no `main.tsx` and no `index.html`**. If you are creating one, you
  have misread the project.
- Do not switch screens with local state. This is the single most common way
  this template gets misimplemented:

```tsx
// WRONG - hand-rolled SPA routing
const [screen, setScreen] = useState<Screen>('home')
return screen === 'home' ? <Home /> : <Settings />
```

```tsx
// CORRECT - one route per screen, the framework owns navigation
// src/app/page.tsx, src/app/settings/page.tsx
import Link from 'next/link'
```

## 2. Never author a CSS file

There is no `.css` or `.scss` file in this template and none should be added.
devup-ui extracts styling at build time; a hand-written stylesheet is invisible
to it and competes silently with the generated classes.

| Need | Use |
|------|-----|
| Reset | `resetCss()`, already called in `apps/front/src/app/layout.tsx` |
| Document-level rules (`body`, `*`, `@font-face`) | `globalCss({ ... })` |
| Component styling | Style props on `Box`/`Flex`/`Text`, or `css({ ... })` |
| A runtime value | A style prop: devup-ui emits a CSS variable |

The only acceptable CSS import is a stylesheet **shipped by an installed
package you do not author**, such as an offline webfont package.

Do not invent class names for styling either. `className` is for a `css()`
result, not for a hand-written selector.

## 3. File placement in `apps/front`

```
apps/front/src/
├── app/          # ONLY the files Next.js reads: layout.tsx, page.tsx, not-found.tsx, robots.ts, favicon.ico, ...
├── components/
│   ├── common/   # shared across pages
│   ├── layout/   # Header, Footer, ...
│   └── pages/    # page-specific: pages/<route>/Component.tsx
├── contexts/  hooks/  stores/  utils/
└── api.ts
```

- One component per file. `export default` **only** in the files of `app/`.
- Page components get a descriptive name ending in `Page` (`HomePage`, not
  `Page`): see the existing `apps/front/src/app/page.tsx`.
- Every `page.tsx` has a title and a description of its own (`metadata` or
  `generateMetadata`). `__tests__/app-files.test.ts` checks this and the
  files in `app/`.
- Server Components are the default. Add `'use client'` only when the file
  itself needs `useState`/`useEffect`/`useRouter`, defines an event handler
  internally, or uses `framer-motion`.
- Single-colour SVG icons go to `public/icons/*.svg` and are used with
  `<Image src="/icons/x.svg" />`, not written as React components.

## 4. Components and theme tokens

**Look in `@devup-ui/components` first.** Buttons, inputs, selects, checkboxes,
date pickers and dialogs exist there. Adapt them with props and theme tokens. Make
your own only for what it does not have, and say in the PR why. In a plugin of the
admin, the components of the CMS (`@/components/...`) come before both.

`apps/front` has no `devup.json` yet. When you add one, the `$token` names in
code must come from that file. Read them with `devup_project_context` (scope
`theme`) instead of guessing. The tokens of the admin are those of the CMS, in
`apps/admin/.yeollin/app/devup.json` after a build.

- `$token` only resolves in a **JSX prop**. In an external object use `var(--token)`.
- It has to be a literal in the prop. `bg={color}` with `color = '$primary'` stays
  transparent; write `bg={{ on: '$primary', off: '$border' }[state]}`.
- Colors and lengths take a `$` prefix (`bg="$primary"`), typography takes the bare
  name (`typography="bodyS"`).

If there is a design, export it with devup-mcp and keep its values. Do not read
sizes, spacing or colors off a screenshot.

## 5. Verify before you claim it works

```bash
bun run lint        # clippy and rustfmt, then oxlint. Warnings fail
bun run build       # the front, and the admin with its plugins
bun run typecheck   # both. The admin needs the build above
bun test            # demands 100% coverage of the files that tests import
cargo test --workspace
scripts/check-image.sh   # builds the images, starts them, and asks for pages
```

- Look at the **exit code**, not at the number of tests that passed. Missing
  coverage fails a run in which every test passes, and a pipe such as
  `bun test | tail` hides it.
- `bun run test` also runs `cargo tarpaulin` afterwards, which does not work on
  Windows. There, run `bun test` and `cargo test`.
- After changing a Dockerfile, a Rust dependency, `nginx.conf` or the admin, run
  `scripts/check-image.sh`. The `check` job does not build the images. The `Image`
  workflow does, for pull requests that touch them.
- `.husky/pre-push` runs lint, types and tests. Do not skip it with `--no-verify`.

Run the dev server from inside the app (`cd apps/front && bun dev`), not with
`bun -F front dev`, which leaves zombie processes. Do not work around reload
problems with `server.watch.ignored` for `df/devup-ui`: it hides `globalCss`
changes until the dev server restarts.

## 6. Setup that looks wrong but is intentional

- **Two TypeScripts.** `apps/front` runs TS 7 (`"@typescript/native": "npm:typescript@^7.0.2"`,
  so `bun tsc` inside the app is TS 7). The root `typescript` is an alias to
  `@typescript/typescript6`, because typescript-eslint, which
  `eslint-plugin-devup` loads into oxlint, cannot run on TS 7. Keep both when
  upgrading dependencies.
- **React Compiler through vinext.** vinext does not read `reactCompiler: true`
  from a Next config, and `@vitejs/plugin-react` 6 no longer uses Babel. The
  compiler is on through `vinext({ react: { compiler: true } })` with
  `oxc-transform-react` installed. Do not add `babel-plugin-react-compiler`.
- **Write code for the compiler.** It memoizes for you, so new code does not
  need `useMemo`, `useCallback` or `memo` for performance. Avoid `useEffect`:
  derive values during render, do DOM work in a ref callback that returns its
  cleanup, and handle user actions in event handlers. If an effect has to
  stay, say why in the PR.
- **`bun yeollin` instead of an installed command.** The command of the CMS brings its
  screens along, so it has to be of the commit in `Cargo.lock`.
  `scripts/yeollin.ts` builds that one and keeps it in `target/yeollin`.
- **`apps/admin/yeollin.lock`** holds the versions of the JavaScript packages of the admin, as
  `bun.lock` does for `apps/front`. `bun run build` installs exactly these. `bun dev` in `apps/admin`
  updates the file when the CMS or a plugin needs another package. Commit it.
- **`touch` in `Dockerfile.build`.** Without it Cargo can take the empty programs of
  the layer before for ours, and the image starts and ends without a word.
- **Two kinds of runners.** The company's runners do not take jobs of public
  repositories. A private one, like every product, runs on them.

### Upgrading

Keep everything at its latest version:

```bash
bunx @dependency-check-updates/cli@latest -d -u && bun install
cargo update
rm apps/admin/yeollin.lock && bun yeollin build --skip-backend   # writes it with the latest versions
```

`cargo update` leaves the CMS alone, as it is installed by `tag`. To upgrade it, read
[its changelog](https://github.com/dev-five-git/yeollin-cms/blob/main/CHANGELOG.md),
*Upgrading*, change the `tag` in both `Cargo.toml` and `apps/admin/Cargo.toml`, and run
`cargo update -p yeollin-app`. With one of them left behind, Cargo builds the CMS twice and
the types do not match. If something breaks, adapt the code. Do not stay on the old version.

## 7. Develop with devup-mcp

Use [devup-mcp](https://github.com/dev-five-git/devup-mcp) for anything that
touches design, theme tokens, the API or the DB. It reads the real
`devup.json`, `openapi.json`, vespertide models and Figma file, so nothing has
to be guessed.

| Task | Tool |
|------|------|
| Before writing UI | `devup_project_context` scope `theme` (and `ui` for components to reuse) |
| Calling the API or touching the DB | `devup_project_context` scope `api` or `db` |
| Implementing a Figma screen | `devup_figma_auth` `status`, then `devup_figma_export`. Read `devup://guide/usage` first. Its `tsx` is the deliverable: do not rewrite it from a screenshot, and never guess a color, spacing or font value |
| After writing devup-ui TSX | `devup_ui_validate` with `projectRoot` |
| After changing routes, models or `openapi.json` | `devup_stack_diff` |
| One feature across screen, API and DB | `devup_feature_trace` from an explicit anchor (route, operationId, table) |
| Comparing a rendered screenshot with the design | `devup_visual_compare` |
| Metadata of a new or changed page | `devup_site_check` with `url` and `projectRoot`, on a production build |

If devup-mcp is not connected or a call fails, say so. Do not fall back to
guessing.

### Skills

The full conventions live in agent skills, not in this file. `devup_skills`
reports which ones are missing and installs the ones devup-mcp carries:

```
devup_skills { "action": "status" }
devup_skills { "action": "install" }
```

| Skill | Covers |
|-------|--------|
| `devfive-frontend` | Structure, Server Components, the rules above in detail |
| `devup-ui` | Style props, responsive arrays, `$token`, what extracts statically |
| `vespera` / `vespertide` | The Rust API and its DB schemas |
| `changepacks` | Versioning; `.changepacks/config.json` decides which files need a changepack log |

`status` also lists repository obligations such as changepacks. Create a log
with `bunx @changepacks/cli --yes --update-type <major|minor|patch> --message "..."`;
without these flags the CLI opens an interactive prompt.

**`dev-five-git/service-template` itself stays at version 0.1.0.** Do not add a changepack log
there: every project made from it would start with it. Projects made from it do add them.

## 8. The admin: every feature is a plugin

**Do not write an admin app, and do not add screens to `apps/admin`.** It is a list of
plugins and nothing else. Accounts, roles, two-step verification, the activity log, the
menu and the settings come from Yeollin CMS.

The template has `dashboard`, `site`, `audit-log`, `auth`, `trash` and `backup`. **Keep `backup`**: an upgrade
begins with a backup, and without one there is no way back. It has the database and the files of the
admin, not the database of the service.

**First look whether the CMS has it.** These are one command away:

| Plugin | For |
|--------|-----|
| `boards`, `faq`, `content` | Notices and other posts, questions and answers, pages |
| `banners`, `popups` | What the site shows in its places |
| `forms` | Applications and surveys, with an inbox |
| `inquiries` | Questions of visitors, answered by mail |
| `members` | Visitors who join and sign in |
| `disposal` | How long personal data stays. Add it with `forms`, `inquiries` or `members` |
| `policies` | Terms and privacy policy by version |
| `media`, `search` | Images and files, search in content |
| `mail`, `webhooks`, `redirects` | Mails, messages to other systems, old addresses |

```bash
bun yeollin plugin add boards     # one of the CMS, of the commit that is in Cargo.lock
bun yeollin plugin catalog --lang ko   # what the plugins do and need, and what to set up first
```

`apps/front` reads their content from the public API of the admin. See the
[documents of the CMS](https://github.com/dev-five-git/yeollin-cms/tree/main/docs).

**Otherwise write a plugin**, one for each feature:

```bash
bun yeollin init orders           # creates plugins/orders
bun yeollin plugin add orders     # adds it to Cargo.toml and src/main.rs of apps/admin
bun yeollin plugin doctor
cd apps/admin && bun dev          # http://localhost:3001, /setup asks for the key in the log
```

`plugins/example` shows the parts. Delete it with the first real plugin.

```
plugins/orders/
├── src/lib.rs            # yeollin_plugin! { name, title, title_ko, description, ... }
├── src/routes/mod.rs     # /api/orders
├── app/(orders)/         # page.tsx and route.meta.json (label, labelKo, group, order)
└── ui/                   # everything the pages are made of: screens, words, requests
```

- **Data of the service stays in `apis/api`.** A plugin does not open its database and
  does not repeat its rules. Add a route below `apis/api/src/routes/admin` that takes
  `AdminApp`, and call it with `service_api()` from `crates/service-api`. Only what
  the admin alone needs goes into tables of the plugin (`vespertide.json` with a
  `prefix`), which are in the SQLite file of the admin.
- **Every handler asks for a role**: `current.require_staff()?` for the daily work,
  `current.require_role("admin")?` for settings and accounts. Being signed in is not
  enough, and `apis/api` cannot tell who is asking.
- **Changes are recorded.** Emit an event with `AUDIT` for what people change, and with
  `AuditKind::Personal` when they read or take out personal data.
- Screens, words and requests of a plugin stay in its `ui/`. Never import from another
  plugin. Words are there in Korean and English.
- Use the parts of the CMS: `PageBody`, `Card`, `InfoTable`, `Badge`,
  `components/list`, `components/common`. They are in `apps/admin/.yeollin/app/src` after a
  build. Never edit that directory, as every build writes it again.
- What the CMS has already (`react`, `@devup-ui/react`, ...) goes into
  `devDependencies` of a plugin, for the editor. In `dependencies` a different version
  stops the build. Packages that only the plugin needs go there.
- Restart `bun dev` after a change in Rust or in `route.meta.json`. Screens update by
  themselves.
- If the CMS lacks something, or has a bug, fix it there. Do not copy its code here.

How plugins work in detail:
[Plugin authoring](https://github.com/dev-five-git/yeollin-cms/blob/main/docs/plugin-authoring.md).

## 9. Mobile and desktop apps: Tauri

**Apps are always made with [Tauri](https://tauri.app/) 2.** Do not start or propose Expo,
React Native, Flutter or Capacitor. When a native feature (payment, push, ads, social
sign-in) has no good Tauri plugin, write or fix a Tauri plugin instead.

- The app lives in `apps/app`, with `apps/app/src-tauri` as a **Cargo workspace of its
  own** (the root excludes it). The checks above do not build it, so give it a job.
- The app shows `apps/front` from the server. Do not write its screens a second time and do
  not bundle a static export. Only what has to work without a connection, such as the splash
  and the notice that there is none, comes with the app.
- What only the app can do is a Tauri plugin that `apps/front` calls when it runs inside the
  app. Its capability names our web address in `remote.urls` and nothing but the commands
  that the web calls. Other addresses open in the browser.
- Use the latest stable `tauri`, `@tauri-apps/cli` and `@tauri-apps/api`, all of the same
  minor version.
- Look at `dev-five-git/luvterview` (`apps/app`) and `dev-five-git/fun-deposit` (`src-tauri`)
  for signing, push, ads and the start of the app.
- The application ID cannot change after the first release.

## 10. Before a new project opens

- [ ] Names: root `package.json`, `README.md`, the titles in `apps/front/src/app`
- [ ] A server: the secrets `SSH_HOSTNAME`, `SSH_USERNAME`, `SSH_PASSWORD`, `SSH_PORT` and `PORT`,
      then the repository variable `DEPLOY_READY` = `true`. Until then `deploy.yml` skips the deployment
- [ ] An icon of the product as `apps/front/src/app/favicon.ico` and `apple-icon.png`. The
      template has none on purpose. The icon of the admin is set in its *Site* menu
- [ ] Title, description, Open Graph and canonical address of every page, `noindex` for pages
      behind a sign-in, `sitemap.ts` for the others, checked with `devup_site_check`
- [ ] **Google Analytics (GA4) and Naver Analytics**, both, with IDs of this project, and only
      on its production address. Send no personal data. Leave them out only for throwaway demos,
      and say so in the PR
- [ ] Text does not move when a web font arrives late: stand-in fonts with `size-adjust` and
      `ascent-override`, and `preload` for the first screen. Measure with an empty cache on a slow
      connection
- [ ] Widths of 360, 600, 768, 1024, 1280 and 1440 pixels without anything cut off
- [ ] CORS origins in `apis/api/src/main.rs`, and `NEXT_PUBLIC_API_URL`
- [ ] Secrets: `ADMIN_API_KEY` (the same for both), and `JWT_SECRET` of the admin with 32
      characters or more. Changing `JWT_SECRET` later disconnects authenticator apps
- [ ] Backups: of the database of the service, which nothing here does by itself, and of the admin on
      another disk (`YEOLLIN_BACKUP_DIR`). A restore of both that someone has tried

This file is the minimum that has to be true even when no skill is loaded. When
someone points out a mistake, add the rule here so that it does not happen again.

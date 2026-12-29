# service-template

데브파이브 서비스 프로젝트 템플릿입니다. 고객 화면(`apps/front`), 관리자(`apps/admin`), Rust API(`apis/api`)가 한 저장소에 있습니다.

| 영역 | 스택 |
|---|---|
| `apps/front` | Next.js App Router를 Vite에서 실행하는 [vinext](https://github.com/cloudflare/vinext), React 19 + React Compiler |
| `apps/admin` | [열린 CMS](https://github.com/dev-five-git/yeollin-cms). 계정, 권한, 활동 기록, 메뉴가 들어 있습니다 |
| `plugins/*` | 관리자 기능. 기능 하나가 플러그인 하나입니다 |
| `apis/api` | Rust / Axum ([vespera](https://github.com/dev-five-git/vespera)), DB 스키마는 [vespertide](https://github.com/dev-five-git/vespertide) |
| `crates/service-api` | 관리자 플러그인이 `apis/api`를 부르는 통로 |
| 스타일 | [devup-ui](https://github.com/dev-five-git/devup-ui) |
| API 클라이언트 | [devup-api](https://github.com/dev-five-git/devup-api) (`openapi.json`에서 생성) |
| 앱(필요할 때) | [Tauri](https://tauri.app/) 2. `apps/app`에 둡니다 |
| 도구 | bun workspaces, oxlint + eslint-plugin-devup, TypeScript 7 |

코드를 쓰기 전에 [AGENTS.md](AGENTS.md)를 읽으세요. 실제로 자주 틀리는 규칙과, 새 프로젝트를 열기 전에 확인할 목록이 있습니다.

## 개발

Bun과 rustup이 필요합니다. Rust 버전은 `rust-toolchain.toml`에 적혀 있어 알아서 맞춰집니다.

```bash
bun install
bun run api                # Rust API → http://localhost:8000 (DATABASE_URL이 없으면 SQLite test.db)
cd apps/front && bun dev   # → http://localhost:3000
cd apps/admin && bun dev   # → http://localhost:3001
```

서버는 각각 다른 터미널에서 띄웁니다. dev 서버는 앱 폴더 안에서 실행하세요. `bun -F front dev`는 좀비 프로세스를 남깁니다.

관리자를 처음 켜면 로그에 나오는 키를 `http://localhost:3001/setup`에 넣어 첫 관리자를 만듭니다. `JWT_SECRET`을 정하지 않으면 켤 때마다 새로 만들어져 다시 로그인해야 합니다.

## 관리자 기능 추가

화면을 `apps/admin`에 직접 만들지 않고 플러그인을 붙입니다. 공지, FAQ, 배너, 팝업, 문의, 약관, 메일은 열린 CMS에 이미 있습니다.

```bash
bun yeollin plugin add boards     # 열린 CMS에 있는 플러그인 붙이기

bun yeollin init orders           # 새 플러그인 만들기 → plugins/orders
bun yeollin plugin add orders     # 관리자에 붙이기
```

`plugins/example`은 메뉴, 화면, 서비스 API 호출까지 들어 있는 예제입니다. 첫 플러그인을 만들면 지우세요. 자세한 규칙은 [AGENTS.md](AGENTS.md)의 8절에 있습니다.

서비스 데이터는 `apis/api`에만 둡니다. 관리자는 자기 SQLite 파일에 계정과 CMS 내용을 저장하고, 서비스 데이터가 필요하면 `apis/api`의 `/admin` 아래 주소를 `ADMIN_API_KEY`와 함께 부릅니다. 이 주소는 nginx에서 막혀 있어 밖에서는 부를 수 없습니다.

## 검증

```bash
bun run lint             # clippy / rustfmt + oxlint (경고도 실패)
bun run build            # 고객 화면과 관리자
bun run typecheck        # 관리자는 위의 빌드가 먼저 있어야 합니다
bun test
cargo test --workspace
scripts/check-image.sh   # 배포 이미지를 만들고 켜서 화면을 요청해 봅니다
```

`bun run test`는 뒤이어 `cargo tarpaulin`까지 실행하는데, Windows에서는 동작하지 않습니다. Windows에서는 위처럼 `bun test`와 `cargo test`를 따로 실행하세요.

## 라이브러리 올리기

```bash
bunx @dependency-check-updates/cli@latest -d -u && bun install
cargo update
rm apps/admin/yeollin.lock && bun yeollin build --skip-backend   # 관리자 화면의 라이브러리를 최신으로 다시 적습니다
```

열린 CMS는 정해진 버전(`tag`)으로 설치되어 있어 `cargo update`로는 올라가지 않습니다.

### 열린 CMS 올리기

1. [열린 CMS의 변경 기록](https://github.com/dev-five-git/yeollin-cms/blob/main/CHANGELOG.md)에서 지금 버전 뒤의 Upgrading 절을 읽습니다.
2. `Cargo.toml`과 `apps/admin/Cargo.toml`에서 열린 CMS의 `tag`를 모두 새 버전으로 바꿉니다.
3. **두 곳을 모두 바꿨는지 확인하고** 올립니다. 하나라도 옛 버전으로 남으면 두 버전이 함께 들어가 빌드되지 않습니다.

   ```bash
   grep -n yeollin-cms Cargo.toml apps/admin/Cargo.toml   # tag가 모두 새 버전이어야 합니다
   cargo update -p yeollin-app
   rm apps/admin/yeollin.lock && bun yeollin build --skip-backend
   ```

4. **배포하기 직전에 관리자의 백업·복원에서 [지금 백업]을 누릅니다.** 새 버전으로 한 번 켠 DB는 앞의 버전으로 되돌릴 수 없어서, 되돌리려면 그 백업이 있어야 합니다.

## devup-mcp로 개발하기

이 템플릿은 [devup-mcp](https://github.com/dev-five-git/devup-mcp)로 개발하는 것을 전제로 합니다. devup-mcp는 프로젝트의 실제 `devup.json`, `openapi.json`, vespertide 모델과 Figma 파일을 읽어 주는 MCP 서버입니다. 그래서 토큰 이름이나 API 모양을 에이전트가 추측하지 않아도 됩니다.

1. [Releases](https://github.com/dev-five-git/devup-mcp/releases)에서 받습니다. `.mcpb`를 지원하는 앱(예: Claude 데스크톱)은 `devup-mcp-<version>.mcpb`를 열면 설치되고, 그 밖에는 OS별 바이너리를 받습니다.
2. 사용하는 에이전트에 stdio MCP 서버로 등록합니다. 아래는 `mcpServers` 형식의 예이고, 설정 형식은 에이전트마다 다릅니다. devup-mcp는 `--allow-write-root`로 지정한 폴더 안에만 파일을 씁니다.

   ```json
   {
     "mcpServers": {
       "devup-mcp": {
         "command": "devup-mcp",
         "args": ["--allow-write-root", "/absolute/path/to/this/repo"]
       }
     }
   }
   ```

3. 에이전트에서 `devup_skills`의 `status`를 실행하고, 빠진 스킬은 `install`로 설치합니다(devfive-frontend, devup-ui, vespera, vespertide, changepacks).

주로 쓰는 도구는 다음과 같습니다. 전체 규칙은 [AGENTS.md](AGENTS.md)의 7절에 있습니다.

| 작업 | 도구 |
|---|---|
| UI 작성 전 테마 토큰·재사용할 컴포넌트 확인 | `devup_project_context` (`theme`, `ui`) |
| API·DB 스키마 확인 | `devup_project_context` (`api`, `db`) |
| Figma 화면 구현 | `devup_figma_auth` → `devup_figma_export` |
| 작성한 devup-ui 코드 검증 | `devup_ui_validate` |
| 모델·라우트·openapi 불일치 확인 | `devup_stack_diff` |

## 배포

`.github/workflows/deploy.yml`이 PR과 `main` push마다 lint, test, build, 타입 검사를 실행하고, `main`에 push되면 배포까지 합니다. 새 저장소는 서버가 정해질 때까지 배포 단계를 건너뜁니다. `SSH_HOSTNAME`, `SSH_USERNAME`, `SSH_PASSWORD`, `SSH_PORT`, `PORT` secrets를 넣고 저장소 변수 `DEPLOY_READY`를 `true`로 두면 배포가 시작됩니다. 배포 환경(DEV/PROD)은 워크플로가 changepacks 결과와 실행 방식에 따라 고릅니다. 이미지에 영향을 주는 PR은 `image.yml`이 실제로 만들고 켜 봅니다.

- `Dockerfile.build`가 고객 화면의 standalone 빌드, API와 관리자의 릴리스 바이너리를 만듭니다.
- 서버에서는 `docker compose`가 nginx, node(pm2로 front 3000), admin(3001), api(8000) 컨테이너를 띄웁니다. 밖에서는 nginx로만 들어올 수 있습니다.
- 도메인별 라우팅은 `nginx.conf`에 있습니다. `admin.*`은 관리자, `api.*`는 API, 나머지는 고객 화면입니다.
- 관리자의 DB와 올린 파일은 `admin` 볼륨에 있고, 매일 새벽 4시에 백업합니다. **서비스 DB는 들어 있지 않으니 따로 백업하세요.** 백업도 처음에는 같은 `admin` 볼륨에 있어 볼륨을 잃으면 함께 사라집니다. 다른 디스크가 있으면 `YEOLLIN_BACKUP_DIR`로 정하세요. [방법](#관리자의-백업을-다른-디스크에-두기)은 아래에 있습니다.

GitHub secrets에 앞말을 붙여 넣으면 배포할 때 각 컨테이너의 환경 변수가 됩니다.

| secret | 쓰는 곳 |
|---|---|
| `API_ENV_DATABASE_URL` | API의 DB |
| `API_ENV_ADMIN_API_KEY`, `ADMIN_ENV_ADMIN_API_KEY` | 같은 값. 관리자가 API를 부를 때 씁니다 |
| `ADMIN_ENV_JWT_SECRET` | 관리자 로그인. 32자 이상. 나중에 바꾸면 인증 앱과 메일 비밀번호를 다시 등록해야 합니다 |
| `ADMIN_ENV_YEOLLIN_BACKUP_DIR` | 다른 디스크가 있을 때만. 관리자의 백업을 두는 폴더 |

### 관리자의 백업을 다른 디스크에 두기

디스크가 `/mnt/backup`에 있을 때의 순서입니다.

1. 서버에서 폴더를 만들고, 컨테이너의 `admin` 사용자(번호 999)에게 줍니다. **빠뜨리면 백업이 되지 않고, 백업·복원 화면에 권한을 바꾸라는 안내가 나옵니다.**

   ```bash
   sudo install -d -m 700 -o 999 -g 999 /mnt/backup/admin
   ```

2. `docker-compose.yml`의 `admin`에서 `volumes`에 `- /mnt/backup/admin:/backup`을 더합니다.
3. secret `ADMIN_ENV_YEOLLIN_BACKUP_DIR`에 `/backup`을 넣고 배포합니다.
4. 관리자의 백업·복원에서 [지금 백업]을 눌러, 목록에 나오는지 봅니다. 전에 만든 백업은 `admin` 볼륨에 남아 있고 저절로 지워지지 않으니, 필요 없으면 지웁니다.

## 버전 관리

버전은 changepacks로 관리합니다. `.changepacks/config.json`이 추적하는 파일(현재 루트 `package.json`)의 변경을 릴리스하려면 changepack 로그를 추가합니다.

```bash
bunx @changepacks/cli --yes --update-type patch --message "변경 이유"
```

플래그 없이 실행하면 대화형 선택 화면이 열립니다.

이 템플릿 저장소의 버전은 0.1.0으로 둡니다. 새 프로젝트가 0.1.0에서 시작하도록, 템플릿을 고칠 때는 changepack 로그를 추가하지 않습니다. 워크플로도 이 저장소에서는 버전 PR을 만들지 않습니다.

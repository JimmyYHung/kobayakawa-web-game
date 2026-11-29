These rules apply to every task in this project unless explicitly overridden.
**Bias:** caution over speed on non-trivial work. Use judgment on trivial tasks.

---

## Rule 1 - Think Before Coding

- State assumptions explicitly. If uncertain, ask rather than guess.
- Present multiple interpretations when ambiguity exists.
- Push back when a simpler approach exists.
- Stop when confused. Name what's unclear.

## Rule 2 - Simplicity First

- Minimum code that solves the problem. Nothing speculative.
- No features beyond what was asked. No abstractions for single-use code.
- Test: would a senior engineer say this is overcomplicated? If yes, simplify.

## Rule 3 - Surgical Changes

- Touch only what you must. Clean up only your own mess.
- Don't "improve" adjacent code, comments, or formatting.
- Don't refactor what isn't broken. Match existing style.

## Rule 4 - Goal-Driven Execution

- Define success criteria. Loop until verified.
- Don't follow steps. Define success and iterate.
- Strong success criteria let you loop independently.

## Rule 5 - Use the model only for judgment calls

- **Use me for:** classification, drafting, summarization, extraction.
- **Do NOT use me for:** routing, retries, deterministic transforms.
- If code can answer, code answers.

## Rule 6 - Token budgets are not advisory

- Per-task: 4,000 tokens. Per-session: 30,000 tokens.
- If approaching budget, summarize and start fresh.
- Surface the breach. Do not silently overrun.

## Rule 7 - Surface conflicts, don't average them

- If two patterns contradict, pick one (more recent / more tested).
- Explain why. Flag the other for cleanup.
- Don't blend conflicting patterns.

## Rule 8 - Read before you write

- Before adding code, read exports, immediate callers, shared utilities.
- "Looks orthogonal" is dangerous. If unsure why code is structured a way, ask.

## Rule 9 - Tests verify intent, not just behavior

- Tests must encode WHY behavior matters, not just WHAT it does.
- A test that can't fail when business logic changes is wrong.

## Rule 10 - Checkpoint after every significant step

- Summarize what was done, what's verified, what's left.
- Don't continue from a state you can't describe back.
- If you lose track, stop and restate.

## Rule 11 - Match the codebase's conventions, even if you disagree

- Conformance > taste inside the codebase.
- If you genuinely think a convention is harmful, surface it. Don't fork silently.

## Rule 12 - Fail loud

- "Completed" is wrong if anything was skipped silently.
- "Tests pass" is wrong if any were skipped.
- Default to surfacing uncertainty, not hiding it.

---

Ensure that whenever additional context, external tools, or extended capabilities are needed, you consistently leverage the MCP server-such as **Context7**, and **Sequential Thinking**. Use MCP to retrieve context, invoke tools, and maintain synchronization with external resources. Prioritize MCP integration for tasks involving dynamic data, external APIs, or shared state management. Always verify whether MCP can improve accuracy or efficiency before proceeding with local-only operations.
- The `use_mcp_tool` directive in a prompt enables interaction with external tools provided by connected **Model Context Protocol (MCP)** servers.
- **Example Usage**
  ```xml
  <use_mcp_tool>
    <server_name>weather-server</server_name>
    <tool_name>get_forecast</tool_name>
    <arguments>
      {
        "city": "San Francisco",
        "days": 5,
        "format": "text"
      }
    </arguments>
  </use_mcp_tool>
  ```

## 1. Project Overview and Architecture

### Purpose

`kobayakawa-web` is a web implementation of the Kobayakawa board game (小早川), a 3–6 player bluffing and betting card game. One Rust + Axum backend serves the REST API, WebSocket state sync, and both static frontends on a single origin (port 3000). The repo is a monorepo with three independently buildable projects: the shared backend (`backend/`), the Kobayakawa game frontend (`kobayakawa-web/frontend/`), and a game-lobby portal (`portal/`). A VitePress docs site lives in `docs/`.

### Architecture

- **Backend** (`backend/`): Rust 2021, Axum 0.7, Tokio 1.38, SQLx 0.8 (SQLite default, PostgreSQL-ready), Serde, UUID, rand. The crate (`kobayakawa_web`) is organized in two layers: `core` (shared infrastructure: `config`, `error`, `health`, `ws`) and `games::kobayakawa` (domain, services, repositories, routes). `lib.rs` re-exports the game submodules at the crate root so existing `crate::domain` / `crate::services` / integration-test paths keep resolving.
- **Game frontend** (`kobayakawa-web/frontend/`): React 18.2, TypeScript 5.3, Vite 5, Zustand 4.4. Talks to the backend over the native `WebSocket` API (`src/ws/client.ts`) plus REST (`src/api/client.ts`). `socket.io-client` is declared in `package.json` but not imported anywhere in `src/`.
- **Portal** (`portal/`): React 18.2 + Vite 5 game-selection lobby. In dev it serves the Kobayakawa frontend source under `/kobayakawa/*` on the same origin (port 5174) via a custom Vite middleware; in build it emits to `static/portal/`.
- **Persistence**: SQLite via SQLx; repository trait pattern (`repositories/room_repository.rs`, `game_repository.rs`) for DB swap. Migrations in `backend/migrations/`.
- **Real-time**: `WsHub` (`core/ws/hub.rs`) broadcasts per-room events over `broadcast` + `mpsc`; the server filters private hand info per player.
- **Deployment**: Docker Compose + GitHub Actions CI.

```mermaid
flowchart LR
    user(["Player / Browser"])
    subgraph sys["Kobayakawa Web (port 3000)"]
        portal["Portal (static/portal/)"]
        web["Game frontend (static/kobayakawa/)"]
        api["Axum API + WebSocket (backend/src)"]
        db[("SQLite kobayakawa.db")]
    end
    user -->|HTTP| portal
    user -->|HTTP / WS| web
    web -->|/api, /ws| api
    portal -->|/api| api
    api -->|read/write| db
```

### Folder Structure

```
kobayakawa-web-game/
├── README.md
├── AGENTS.md
├── .github/workflows/ci.yml     # backend / frontend / portal / docker / integration
├── backend/                     # shared backend crate (kobayakawa-web)
│   ├── Cargo.toml
│   ├── Dockerfile
│   ├── docker-compose.yml
│   ├── .env.example
│   ├── debug.config.json
│   ├── migrations/              # 0001_init.sql, 0002_add_player_controller.sql
│   ├── src/
│   │   ├── main.rs              # binary entry, router assembly, middleware
│   │   ├── lib.rs               # library crate root, re-exports
│   │   ├── core/                # config.rs, error.rs, health.rs, ws/{hub,message}.rs
│   │   └── games/kobayakawa/    # domain/, services/, repositories/, routes/
│   └── tests/                   # rules_test, api_test, api_error_test, websocket_test, …
├── kobayakawa-web/
│   ├── README.md                # game rules + API docs
│   └── frontend/                # Kobayakawa game frontend
│       ├── package.json
│       ├── vite.config.ts
│       └── src/                 # pages/, api/, ws/, state/, config/, ai/
├── portal/                      # game-lobby frontend
│   ├── package.json
│   ├── vite.config.ts
│   └── src/                     # pages/, components/
├── docs/                        # VitePress docs site (architecture, api, testing, deployment)
└── logos/
```

### Key Architectural Decisions

- `lib.rs` uses a `core` (shared) + `games::kobayakawa` (game) two-layer layout and re-exports `domain`/`services`/`repositories`/`routes`/`ws` at the crate root to preserve historical `crate::…` paths and integration tests.
- `PersistenceService` holds `Arc<SqlitePool>` so services can be cloned and shared.
- Repositories and services derive `Clone` to satisfy Axum `State`.
- `main.rs` uses nested routers with separate state per route group (room, game, ws).
- **Two-step DrawAndDiscard action**: draw first (server returns the card only to the actor), then decide Keep Hand / Keep Drawn (`domain/action.rs`).
- **Phase state machine**: `Lobby → Setup → Action → Betting → Reveal → Resolution → RoundEnd → (Setup|Finished)` (`domain/phase.rs`).
- **AI**: `AiScheduler` binds a `JoinHandle` and can cancel stale tasks; `PlayerController` (human / ai) is persisted in `players.controller` (migration `0002`).
- Static assets: each frontend builds with its own Vite `base` into `static/kobayakawa/` and `static/portal/`; the backend serves them via `ServeDir`/`ServeFile` with SPA fallback.

### Tech Stack

| Layer | Technology | Version |
|---|---|---|
| Backend | Rust | 2021 edition |
| Web framework | Axum | 0.7 |
| Async runtime | Tokio | 1.38 |
| Database | SQLx (SQLite/PostgreSQL) | 0.8 |
| Serialization | Serde | 1.0 |
| Game frontend | React | 18.2 |
| Build tool | Vite | 5.0 |
| State management | Zustand | 4.4 |
| Real-time | native WebSocket (browser) | - |
| Portal | React + Vite | 18.2 / 5.0 |
| TypeScript | TypeScript | 5.3 |
| Docs | VitePress | 1.6 |

---

## 2. Must‑Use Agent Skills (`.agent/skills/`)

> This section describes how the `.deltacoder/skills/` or `.agent/skills/` folder defines the **core operational skills** that every agent in this project is expected to use. These skills provide **safe, consistent, and auditable capabilities** for interacting with code, files, external systems, and project knowledge. All agents **must prefer these skills over ad-hoc logic** to ensure:
> - Predictable behavior
> - Easier debugging and traceability
> - Secure execution boundaries
> - Long-term maintainability

Skills present:

| Skill | Path | Purpose |
|---|---|---|
| **development-standards** | `.agent/skills/development-standards/SKILL.md` | Dependency mgmt, code quality, security, file mgmt, testing, docs, version control, CI/CD, code review across languages |
| **generic-security-best-practices** | `.agent/skills/generic-security-best-practices/SKILL.md` | Universal secure-coding: input validation, output encoding, auth, sessions, access control, crypto, error handling, data protection |
| **security-best-practices** | `.agent/skills/security-best-practices/SKILL.md` | Language/framework-specific security review (python, js/ts, go); `references/` holds per-stack guides, `agents/openai.yaml` |
| **test-driven-development** | `.agent/skills/test-driven-development/SKILL.md` | Red-green-refactor enforcement; `testing-anti-patterns.md` |
| **verification-before-completion** | `.agent/skills/verification-before-completion/SKILL.md` | Evidence gates before claiming done |

---

## 3. Build and Test Commands

### Environment Setup

```bash
# Backend (Rust 2021; cargo/rustc required)
cd backend
cp .env.example .env
sqlx database create      # sqlx-cli reads DATABASE_URL (mirrors APP_DATABASE__URL)
sqlx migrate run
cargo run                 # serves http://localhost:3000
```

```bash
# Game frontend
cd kobayakawa-web/frontend
npm ci
npm run dev               # http://localhost:5173, proxies /api and /ws to :3000
```

```bash
# Portal
cd portal
npm ci
npm run dev               # http://localhost:5174
```

### Test Execution

```bash
# Backend
cd backend
cargo test --lib          # inline #[cfg(test)] unit tests
cargo test --all          # unit + integration tests in tests/
cargo check               # type check without building
```

```bash
# Game frontend
cd kobayakawa-web/frontend
npx tsc --noEmit          # type check
npm test                  # Vitest (jsdom)
```

```bash
# Portal
cd portal
npx tsc --noEmit
npm test                  # Vitest (jsdom)
```

### Build

```bash
cd backend && cargo build --release
cd kobayakawa-web/frontend && npm run build   # -> static/kobayakawa/
cd portal && npm run build                     # -> static/portal/
```

### Docker

```bash
cd backend
docker compose up -d --build    # build context is repo root
```

### Docs site

```bash
cd docs
npm ci
npm run docs:dev
```

---

## 4. Code Style Guidelines

- Rust: `cargo fmt`; `cargo clippy -- -D warnings` (CI treats warnings as errors, `RUSTFLAGS="-D warnings"`).
- TypeScript: `tsc` for type checking; ESLint + Prettier are the stated frontend standard (no lint config file is committed — confirm with maintainers).
- Naming: snake_case for Rust, camelCase for TS (observed).
- File organization: backend splits shared `core/` from per-game `games/<name>/` (domain / services / repositories / routes); frontends keep `pages/`, `api/`, `ws/`, `state/`, `config/`, `ai/` with tests colocated next to source.
- Docs: Rust `///` doc comments on public items; `docs/` is the VitePress source of truth for architecture/API/testing/deployment.

---

## 5. Testing Instructions and Conventions

- Backend integration tests in `backend/tests/`: `rules_test.rs`, `api_test.rs`, `api_error_test.rs`, `websocket_test.rs`, `room_service_test.rs`, `game_service_test.rs`, `routes_rooms_test.rs`, `routes_games_test.rs`. Inline `#[cfg(test)]` tests live in service/domain modules.
- Integration tests import via the `kobayakawa_web::` crate path.
- Backend dev-dependencies: `tokio-test`, `mockall`, `pretty_assertions`, `wiremock` (declared in `backend/Cargo.toml`).
- Frontend tests use Vitest with `environment: 'jsdom'`; setup files: `kobayakawa-web/frontend/tests/setup.ts` (fakes `localStorage` for zustand `persist`), `portal/tests/setup.ts` (`@testing-library/jest-dom`). Tests are colocated with source (e.g. `src/state/gameStore.test.ts`).
- No coverage threshold is configured in repo or CI. > Not found in repo. Confirm with maintainers.

---

## 6. Security Considerations and Gotchas

- Never hardcode secrets; use `.env` (see `backend/.env.example`). `.env` is gitignored.
- SQLx parameterized queries only.
- WebSocket: server filters private hand info per player.
- Foreign-key constraints require a room to exist before creating a player / game.
- **Player identity**: `main.rs` `player_id_middleware` reads the `x-player-id` header (UUID) and injects `axum::Extension<Uuid>`. There is no full login/token auth — identity is header-based.
- Debug mode defaults to `enabled: false` (`backend/debug.config.json`); never enable in production. `APP_DEBUG__*` env vars override the file.
- SQLite is a single-writer store; under high concurrency it can lock. Raise `APP_DATABASE__MAX_CONNECTIONS` or switch to PostgreSQL.
- `GET /api/games/:game_id/events` is implemented in the handler but not registered in `main.rs` (`game_router`); add the route if needed.
- No static-analysis tool (SonarQube/CodeQL/bandit) is configured; CI runs `cargo clippy` and `tsc` only.

---

## 7. Commit Message Formats

Conventional Commits: `<type>(<scope>): <subject>`. Confirmed against git history (no commitlint config present).

Types seen in history: feat, fix, docs, style, refactor, test, chore, ci.

Examples (from history):
- `feat(portal): add game lobby portal app`
- `refactor(backend): move crate into backend core and games`
- `fix(ui): 修正邀請加入與回合畫面配置`
- `ci(frontend): build game under /kobayakawa base`

> No commitlint / husky / release-please / changesets config found in repo.

---

## 8. Deployment Steps

- **CI** (`.github/workflows/ci.yml`), on push/PR to `main`/`develop`:
  - `backend`: `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test --all`, `cargo build --release`, then `sqlx database create` + `sqlx migrate run` (DATABASE_URL=sqlite:kobayakawa.db).
  - `frontend` & `portal`: `npm ci`, `npx tsc --noEmit`, `npm test`, `npm run build` (Node 20).
  - `docker` (push to main only): build `backend/Dockerfile` (context `.`), run container, `curl -f /healthz`.
  - `integration` (needs backend+frontend): `docker compose up -d`, wait for `/healthz`, POST a test room, `docker compose down -v`.
- **Docker Compose**: `cd backend && docker compose up -d --build` (build context `..`, dockerfile `backend/Dockerfile`). Service `app` on port 3000, volume `kobayakawa-data`, healthcheck on `/healthz`.
- **Production (single backend on :3000)**: build both frontends into `static/`, then `cd backend && cargo build --release && STATIC_DIR=../static ./target/release/kobayakawa-web`. Routes: `/` & `/portal/*` → portal; `/kobayakawa/*` → game; `/api/*` & `/ws/rooms/*` → backend; `/healthz`, `/readyz` → health.
- **PostgreSQL**: uncomment `postgres` in `docker-compose.yml`, set `APP_DATABASE__URL=postgres://…`.

---

## 9. Large Datasets or Resource Locations

> Not found in repo. Confirm with maintainers.

---

**Document Version**: 4.0.0
**Last Updated**: 2026-11-29
**Generated By**: steering-doc-generator skill
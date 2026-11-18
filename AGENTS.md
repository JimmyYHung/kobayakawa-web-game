# AGENTS.md - Steering Document for AI Coding Agents

> **Ensure that whenever additional context, external tools, or extended capabilities are needed, you consistently leverage the MCP server—such as **Context7**, and **Sequential Thinking**. Use MCP to retrieve context, invoke tools, and maintain synchronization with external resources. Prioritize MCP integration for tasks involving dynamic data, external APIs, or shared state management. Always verify whether MCP can improve accuracy or efficiency before proceeding with local-only operations.**
>
> The `use_mcp_tool` directive in a prompt enables interaction with external tools provided by connected **Model Context Protocol (MCP)** servers.
> **Example Usage**
> ```xml
> <use_mcp_tool>
>   <server_name>weather-server</server_name>
>   <tool_name>get_forecast</tool_name>
>   <arguments>
>     {
>       "city": "San Francisco",
>       "days": 5,
>       "format": "text"
>     }
>   </arguments>
> </use_mcp_tool>
> ```

---

## 1. Project Overview and Architecture

### Purpose

`kobayakawa-web` is a web implementation of the Kobayakawa board game (小早川), a 3–6 player bluffing and betting card game. It features a Rust + Axum backend with real-time WebSocket state sync and a React + TypeScript + Vite frontend.

### Architecture

- **Backend**: Rust 2021, Axum 0.7, Tokio, SQLx (SQLite default, PostgreSQL-ready), Serde, UUID, rand.
- **Frontend**: React 18, TypeScript, Vite, Zustand.
- **Persistence**: SQLite via SQLx; repository trait pattern for DB swap.
- **Real-time**: WebSocket hub broadcasts game events; server filters private hand info.
- **Deployment**: Docker Compose, GitHub Actions CI.

### Folder Structure

```
kobayakawa-web/
├── Cargo.toml
├── Dockerfile
├── docker-compose.yml
├── README.md
├── .env.example
├── .github/workflows/ci.yml
├── migrations/0001_init.sql
├── src/
│   ├── main.rs          # Binary entry, router assembly
│   ├── lib.rs           # Library crate root
│   ├── config.rs        # AppConfig
│   ├── routes/          # health, rooms, games, ws
│   ├── domain/          # card, player, room, game, phase, action, event, rules
│   ├── services/        # room_service, game_service, persistence
│   ├── repositories/    # room_repository, game_repository
│   └── ws/              # hub, message
├── tests/               # rules_test, api_test, websocket_test
└── frontend/
    ├── package.json
    ├── vite.config.ts
    └── src/
```

### Key Architectural Decisions

- **PersistenceService uses `Arc<SqlitePool>`** for Clone support across services.
- **Repositories and Services derive Clone** to work with Axum's State.
- **Nested routers in main.rs** for separate state per route group (room, game, ws).
- **Two-step DrawAndDiscard action**: draw first (server returns card only to actor), then keep decision.
- **Phase state machine**: Lobby → Setup → Action → Betting → Reveal → Resolution → RoundEnd → (Setup|Finished).

### Tech Stack

| Layer | Technology | Version |
|---|---|---|
| Backend | Rust | 2021 edition |
| Web framework | Axum | 0.7 |
| Async runtime | Tokio | 1.38 |
| Database | SQLx (SQLite/PostgreSQL) | 0.8 |
| Serialization | Serde | 1.0 |
| Frontend | React | 18.2 |
| Build tool | Vite | 5.0 |
| State management | Zustand | 4.4 |
| Real-time | socket.io-client | 4.7 |
| TypeScript | 5.3 | - |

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
| **development-standards** | `.agent/skills/development-standards/SKILL.md` | Dependency mgmt, code quality, testing, CI/CD |
| **generic-security-best-practices** | `.agent/skills/generic-security-best-practices/SKILL.md` | Universal: secrets, validation, SQLi, XSS, crypto |
| **security-best-practices** | `.agent/skills/security-best-practices/SKILL.md` | Framework-specific vuln detection |
| **test-driven-development** | `.agent/skills/test-driven-development/SKILL.md` | Red-green-refactor enforcement |
| **verification-before-completion** | `.agent/skills/verification-before-completion/SKILL.md` | Evidence gates before claiming done |
| **generate-steering-doc** | `.agent/skills/generate-steering-doc/SKILL.md` | Creates/updates this AGENTS.md |

---

## 3. Build and Test Commands

### Environment Setup

```bash
cd kobayakawa-web
# Rust 2021 edition; ensure cargo/rustc installed
cargo build
```

### Test Execution

```bash
cargo test          # all unit + integration + websocket tests
cargo check         # type check without building
```

### Frontend

```bash
cd frontend
npm ci
npm run build
```

### Docker

```bash
docker compose up -d --build
```

---

## 4. Code Style Guidelines

- Rust: `cargo fmt`, `cargo clippy`.
- TypeScript: ESLint + Prettier (frontend).
- Naming: snake_case for Rust, camelCase for TS.

---

## 5. Testing Instructions and Conventions

- Tests in `tests/` directory: `rules_test.rs`, `api_test.rs`, `websocket_test.rs`.
- Inline tests in service modules.
- Use `kobayakawa_web::` crate path for integration tests.

---

## 6. Security Considerations and Gotchas

- Never hardcode secrets; use `.env` (see `.env.example`).
- SQLx parameterized queries only.
- WebSocket: server filters private hand info per player.
- Foreign key constraints require room to exist before player/game.

---

## 7. Commit Message Formats

Conventional Commits: `<type>(<scope>): <subject>`.

Types: feat, fix, docs, style, refactor, test, chore, security.

---

## 8. Deployment Steps

- Docker Compose: `docker compose up -d --build`.
- CI: `.github/workflows/ci.yml`.

---

## 9. Large Datasets or Resource Locations

> Not found in repo. Confirm with maintainers.

---

**Document Version**: 2.0.0
**Last Updated**: 2026-11-18
**Generated By**: generate-steering-doc skill
**Source**: `.agent/skills/generate-steering-doc/SKILL.md`
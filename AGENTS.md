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

### Folder Structure Breakdown

```
Rust-Project/
├── .agent/
│   └── skills/                          # Core skill definitions (MUST-USE)
│       ├── development-standards/       # Cross-language coding standards
│       │   └── SKILL.md                 # Dependency mgmt, code quality, testing, CI/CD
│       ├── generic-security-best-practices/
│       │   └── SKILL.md                 # Universal security patterns (all languages)
│       ├── security-best-practices/     # Framework-specific security guidance
│       │   ├── SKILL.md                 # Security review workflow
│       │   ├── agents/                  # Agent configurations
│       │   │   └── openai.yaml          # OpenAI agent interface config
│       │   └── references/              # Framework-specific security docs
│       │       ├── golang-general-backend-security.md
│       │       ├── javascript-express-web-server-security.md
│       │       ├── javascript-general-web-frontend-security.md
│       │       ├── javascript-jquery-web-frontend-security.md
│       │       ├── javascript-typescript-nextjs-web-server-security.md
│       │       ├── javascript-typescript-react-web-frontend-security.md
│       │       ├── javascript-typescript-vue-web-frontend-security.md
│       │       ├── python-django-web-server-security.md
│       │       ├── python-fastapi-web-server-security.md
│       │       └── python-flask-web-server-security.md
│       ├── test-driven-development/     # TDD workflow enforcement
│       │   ├── SKILL.md                 # Red-green-refactor, rules, anti-patterns
│       │   └── testing-anti-patterns.md # Common testing pitfalls
│       ├── verification-before-completion/
│       │   └── SKILL.md                 # Evidence-before-claims protocol
│       └── generate-steering-doc/       # This document's generator
│           └── SKILL.md                 # AGENTS.md creation instructions
├── AGENTS.md                            # This steering document
└── .DS_Store                            # macOS metadata (ignored)
```

### Folder Responsibilities

| Folder | Purpose | Maintainability Contribution |
|--------|---------|------------------------------|
| `.agent/skills/` | **Single source of truth** for agent behavior | Centralizes standards; easy to update/version |
| `development-standards/` | Language-agnostic + specific conventions | Prevents style drift; enables automated formatting |
| `security-best-practices/` | Framework-specific threat models | Reduces vulnerability surface; auditable |
| `generic-security-best-practices/` | Universal security primitives | Baseline protection regardless of stack |
| `test-driven-development/` | Enforces test-first discipline | Prevents regression; documents behavior |
| `verification-before-completion/` | Gates completion on evidence | Eliminates false "done" claims |
| `generate-steering-doc/` | Self-documenting onboarding | New agents bootstrap from this file |



---

## 2. Must‑Use Agent Skills (`.agent/skills/`)

Every AI agent operating in this project **MUST** use the skills defined in `.agent/skills/` as their primary operational capabilities. These skills provide safe, consistent, and auditable interaction patterns.

### Skill Catalog

| Skill | Trigger | Core Capability |
|-------|---------|-----------------|
| **development-standards** | Any code change | Dependency mgmt, code quality, testing, CI/CD, code review |
| **security-best-practices** | Security review, new code | Framework-specific vuln detection, secure defaults |
| **generic-security-best-practices** | Any input handling | Universal: secrets, validation, SQLi, XSS, crypto |
| **test-driven-development** | New feature, bug fix, refactor | Red-green-refactor enforcement, test-first discipline |
| **verification-before-completion** | Before claiming "done" | Evidence gates: tests, builds, linters, requirements |
| **generate-steering-doc** | Onboarding, doc updates | Creates/updates this AGENTS.md |

### Mandatory Skill Usage Rules

1. **Prefer skills over ad-hoc logic** — If a skill covers the task, use it
2. **Read the full SKILL.md before acting** — Don't assume behavior
3. **Load reference files** — Security skills require reading relevant `references/*.md`
4. **Chain skills** — A task may need development-standards + TDD + verification
5. **Document skill application** — Note which skills guided decisions in commit messages

---

## 3. Build and Test Commands

### Environment Setup

```bash
# No installation required — skills are Markdown/YAML
# Required tools for agents:
# - git (version control)
# - MCP servers: Context7, Sequential Thinking (configured in OMP)
# - Optional: markdownlint for skill file linting
```

### Validation Commands

| Check | Command | Purpose |
|-------|---------|---------|
| **Skill syntax** | `markdownlint .agent/skills/**/*.md` | Lint skill files |
| **YAML validity** | `yamllint .agent/skills/**/*.yaml` | Validate agent configs |
| **Link check** | `markdown-link-check .agent/skills/**/*.md` | Verify internal/external links |
| **Structure check** | `tree .agent/skills` | Verify folder hierarchy |


---

## 4. Code Style Guidelines



---

## 5. Testing Instructions and Conventions


---

## 6. Security Considerations and Gotchas

### Universal Secure Coding Practices (from `generic-security-best-practices`)

1. **Never hardcode secrets** — Use environment variables, secret managers
2. **Validate all inputs** — Allow-lists, not block-lists; validate at boundaries
3. **Parameterized queries only** — Never concatenate SQL/NoSQL
4. **Output encoding** — Context-aware (HTML, JS, SQL, URL, CSS)
5. **Least privilege** — Minimal permissions for agents, services, DB users
6. **Secrets rotation** — Automated, regular, environment-specific

---

## 7. Commit Message Formats

### Convention: Conventional Commits

```
<type>(<scope>): <subject>

<body>

<footer>
```

### Types

| Type | Purpose | Example |
|------|---------|---------|
| `feat` | New feature | `feat(skill): add Go security references` |
| `fix` | Bug fix | `fix(tdd): enforce red-green verification` |
| `docs` | Documentation | `docs(steering): update MCP server list` |
| `style` | Formatting only | `style(md): fix heading hierarchy` |
| `refactor` | Code restructuring | `refactor(security): unify validation patterns` |
| `test` | Test changes | `test(tdd): add regression for mock anti-pattern` |
| `chore` | Maintenance | `chore(deps): update Context7 MCP version` |
| `security` | Security fix | `security(generic): add secret rotation guidance` |

### Scope Guidelines

- Use **skill name** as scope: `development-standards`, `security-best-practices`, `test-driven-development`, `verification-before-completion`, `generate-steering-doc`, `generic-security-best-practices`
- Use **component** for cross-cutting: `mcp`, `agent-config`, `references`, `ci`

### Good Commit Examples

```bash
feat(generate-steering-doc): add MCP server integration instructions
# Adds Context7 and Sequential Thinking usage directive to AGENTS.md header

fix(test-driven-development): clarify red-green-refactor verification steps
# Updates SKILL.md with explicit verify-red/verify-green commands

docs(security-best-practices): add python-fastapi security reference
# Creates references/python-fastapi-web-server-security.md

refactor(development-standards): extract language-specific structures to tables
# Improves readability of directory structure section

security(generic-security-best-practices): strengthen SQL injection examples
# Updates parameterized query examples for all languages
```

---

## 8. Deployment Steps

---

## 9. Large Datasets or Resource Locations


---

## Appendix: Quick Reference Card

### Skill Selection Guide

| Task | Primary Skill | Supporting Skills |
|------|---------------|-------------------|
| Write new code | `test-driven-development` | `development-standards`, `security-best-practices` |
| Fix bug | `test-driven-development` | `verification-before-completion` |
| Security review | `security-best-practices` | `generic-security-best-practices` |
| Refactor | `development-standards` | `test-driven-development` |
| Update docs | `generate-steering-doc` | `development-standards` |
| CI/CD setup | `development-standards` | `verification-before-completion` |

---

**Document Version**: 1.0.0  
**Last Updated**: 2026-11-16  
**Generated By**: generate-steering-doc skill  
**Source**: `.agent/skills/generate-steering-doc/SKILL.md`
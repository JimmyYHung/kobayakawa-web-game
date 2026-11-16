---
name: generate-steering-doc
description: Analyze a codebase and generate a comprehensive AGENTS.md steering document for AI coding agents, covering architecture, folder structure, tech stack, must-use agent skills (.deltacoder/skills/), build and test commands, code style, testing conventions, security gotchas, commit message formats, deployment steps, and datasets/resources. Make sure to use this skill whenever the user asks to generate, create, write, or update an AGENTS.md, a steering document, agent guidelines, or project onboarding docs for AI agents, even if they don't name the file exactly.
---

### 🧠 **Generate `AGENTS.md` Steering Document**

**Objective:**  
Analyze the provided codebase and generate a comprehensive `AGENTS.md` file that serves as a steering document for AI coding agents. This document should help future AI agents understand, contribute to, and maintain the project effectively.

**Instructions:**  
Review the entire codebase and extract relevant information to populate the following sections in the `AGENTS.md` file:

### 📘 `AGENTS.md` Structure

***

#### **1. Project Overview and Architecture**

*   Provide a **clear and concise summary** of the project's purpose, core functionality, and target use cases.
*   Describe the **high-level architecture**:
    *   Major components, modules, and their responsibilities.
    *   How these components interact (include diagrams or flowcharts if helpful).
*   Deliver a **detailed folder structure breakdown**:
    *   Include folder names, hierarchy, and purpose.
    *   Explain typical contents with **examples** (e.g., `src/agents/` contains agent logic, `tests/` includes unit tests).
    *   Highlight how each folder contributes to maintainability and scalability.
*   Use **visual aids** like architecture diagrams or pseudocode snippets for clarity.
*   Document architectural decisions and patterns.
*   Provide a detailed description of tech stack. Include primary technologies and frameworks. For example: TypeScript, React, Node.js.

***

#### **2. Must‑Use Agent Skills (`.deltacoder/skills/`)**

This section describes how this folder (`.deltacoder/skills/`) defines the **core operational skills** that every agent in this project is expected to use.  
These skills provide **safe, consistent, and auditable capabilities** for interacting with code, files, external systems, and project knowledge.
All agents **must prefer these skills over ad‑hoc logic** to ensure:
*   Predictable behavior
*   Easier debugging and traceability
*   Secure execution boundaries
*   Long‑term maintainability

***

#### **3. Build and Test Commands**

*   List **all commands** required to build the project (e.g., `npm install`, `mvn package`).
*   Include **environment setup steps**:
    *   Dependencies (libraries, frameworks).
    *   Environment variables and configuration files.
*   Provide **test execution instructions**:
    *   Unit, integration, and end-to-end tests.
    *   Include scripts or CLI commands for running tests and generating coverage reports.

***

#### **4. Code Style Guidelines**

*   Define **formatting standards** (e.g., PEP8 for Python, Prettier/ESLint for JavaScript/TypeScript).
*   Mention **linting tools** and formatters used.
*   Include:
    *   Naming conventions for classes, methods, and variables.
    *   File structure and organization principles.
    *   Documentation standards (e.g., JSDoc, docstrings).

***

#### **5. Testing Instructions and Conventions**

*   Explain **test organization**:
    *   Folder structure for tests.
    *   Naming conventions for test files and functions.
*   Describe **mocking/stubbing strategies** and tools (e.g., Jest mocks, Mockito).
*   State **test coverage expectations** and how to measure coverage.

***

#### **6. Security Considerations and Gotchas**

*   Highlight **security-sensitive areas** (e.g., authentication, API keys).
*   List **common pitfalls** or tricky parts of the codebase.
*   Mention **secure coding practices**:
    *   Static analysis tools (e.g., SonarQube).
    *   Secrets management (e.g., Vault, environment variables).

***

#### **7. Commit Message Formats**

*   Define the **expected commit message format** (e.g., Conventional Commits).
*   Provide **examples of good commit messages**:
    *   `feat(agent): add new NLP processing module`
    *   `fix(test): resolve flaky integration test`
*   Mention tools for **commit linting** and **changelog generation**.

***

#### **8. Deployment Steps**

*   Outline the **deployment process**:
    *   Manual steps or automated pipelines.
*   Include **CI/CD pipeline details**:
    *   Tools used (e.g., GitHub Actions, Jenkins).
*   Describe **environment-specific deployments**:
    *   Development, staging, production.
    *   How to promote builds across environments.

***

#### **9. Large Datasets or Resource Locations**

*   List **datasets, models, or external resources** used.
*   Provide **access instructions or links**.
*   Mention **storage locations**:
    *   S3 buckets, external APIs, databases.
*   Include any **data versioning or caching strategies**.

***

**Output Format:**  
  - A well-structured Markdown file named `AGENTS.md`, with clear headings, bullet points, and code blocks where appropriate in English.
  - The output should be **rich in context**, include **examples**, and use **clear formatting** for readability.
  - Add the following instruction at the top of the notes to ensure frequent use of MCP servers:

    ````
    Ensure that whenever additional context, external tools, or extended capabilities are needed, you consistently leverage the MCP server—such as **Context7**, and **Sequential Thinking**. Use MCP to retrieve context, invoke tools, and maintain synchronization with external resources. Prioritize MCP integration for tasks involving dynamic data, external APIs, or shared state management. Always verify whether MCP can improve accuracy or efficiency before proceeding with local-only operations.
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
    ````

**Tone:**  
      Professional, concise, and informative. Assume the reader is a technical AI agent or developer with general software engineering knowledge.

# KoreOS

> Universal Work Operating System

One workspace. Your knowledge. Your workflows. Your agents.

## Overview

KoreOS is a modular, extensible, local-first Universal Work Operating System. It provides a unified workspace for organizing work, managing knowledge, coordinating projects, executing workflows, integrating external tools, and collaborating with AI agents.

## Features

- **Workspaces & Projects** - Organize work in hierarchical workspaces with projects, tasks, and milestones
- **Task Management** - Kanban boards, lists, calendars with dependencies, checklists, and time tracking
- **Knowledge Base** - Markdown-based wiki with collections, backlinks, full-text search, and version history
- **Documents** - Structured documents with metadata, templates, and export capabilities
- **AI Agents** - Configure and run local/remote agents with tool access and human-in-the-loop approvals
- **Workflows** - Visual workflow editor with triggers, actions, approvals, and execution history
- **Integrations** - Connect to GitHub, GitLab, Slack, databases, and custom APIs
- **Local-First** - Works offline with automatic synchronization when online
- **Extensible** - Plugin architecture with WebAssembly sandboxing

## Architecture

```
┌─────────────────────────────────────────────┐
│                KOREOS DESKTOP               │
│                                             │
│   React / TypeScript / UI Components       │
│                  │                          │
│          Tauri IPC Boundary                │
│                  │                          │
│        Rust Application Core               │
│                  │                          │
│   ┌──────────────┼────────────────────┐     │
│   │              │                    │     │
│ Domain       Services             Runtime   │
│   │              │                    │     │
│   └──────────────┼────────────────────┘     │
│                  │                          │
│       Local SQLite / Event Outbox           │
└──────────────────┬──────────────────────────┘
                   │
             Sync Protocol
                   │
┌──────────────────┴──────────────────────────┐
│                 KOREOS SERVER               │
│                                             │
│       Rust API / Authentication             │
│       PostgreSQL / Job Processing           │
│       Remote Agents / Integrations          │
│       Workflow Execution / Sync             │
└─────────────────────────────────────────────┘
```

## Tech Stack

### Desktop Application
- **Tauri 2** - Native desktop framework
- **React 18** - UI framework
- **TypeScript** - Type safety
- **Vite** - Build tool
- **Tailwind CSS** - Styling
- **Radix UI** - Accessible components
- **TanStack Query** - Server state
- **Zustand** - Client state

### Core (Rust)
- **Rust 2024** - Systems programming
- **Cargo Workspace** - Monorepo management
- **SQLx** - Database access
- **Tokio** - Async runtime
- **Tracing** - Observability
- **Axum** - Web framework (server)

### Database
- **SQLite** - Local embedded database
- **PostgreSQL** - Remote server database
- **WAL Mode** - Concurrent access
- **Migrations** - Versioned schema

## Getting Started

### Prerequisites

- **Rust** 1.75+ (install via [rustup](https://rustup.rs/))
- **Node.js** 20+ (install via [nvm](https://github.com/nvm-sh/nvm))
- **pnpm** 9+ (install via `npm install -g pnpm`)
- **Tauri CLI** (install via `cargo install tauri-cli`)

### Installation

```bash
# Clone the repository
git clone https://github.com/koreos/koreos.git
cd koreos

# Install frontend dependencies
pnpm install

# Build Rust workspace (optional, Tauri does this automatically)
cargo build --workspace

# Start development server
pnpm dev
```

### Development

```bash
# Start frontend only (for UI development)
pnpm dev:frontend

# Start Tauri development (with hot reload)
pnpm dev:tauri

# Run Rust tests
cargo test --workspace

# Run frontend tests
pnpm test

# Type checking
pnpm typecheck

# Linting
pnpm lint

# Format code
pnpm format
```

## Project Structure

```
koreos/
├── apps/
│   ├── desktop/           # Tauri desktop application
│   │   ├── src/           # React frontend
│   │   └── src-tauri/     # Rust Tauri backend
│   └── server/            # Backend server (future)
├── crates/
│   ├── koreos-common/         # Shared utilities
│   ├── koreos-domain/         # Domain entities
│   ├── koreos-application/    # Application services
│   ├── koreos-infrastructure/ # Infrastructure (DB, cache, messaging)
│   ├── koreos-storage/        # Repositories & data access
│   ├── koreos-events/         # Event system
│   ├── koreos-agent-runtime/  # Agent execution (future)
│   ├── koreos-workflow/       # Workflow engine (future)
│   ├── koreos-plugin-api/     # Plugin system (future)
│   ├── koreos-security/       # Security utilities (future)
│   └── koreos-sync/           # Synchronization (future)
├── packages/
│   ├── ui/                # Shared UI components
│   ├── frontend-types/    # TypeScript types
│   └── frontend-utils/    # Frontend utilities
├── docs/                  # Documentation
├── scripts/               # Build & dev scripts
└── tests/                 # Integration tests
```

## Documentation

- [Architecture](docs/architecture/README.md)
- [API Reference](docs/api/README.md)
- [Development Guide](docs/development/README.md)
- [Product Specification](docs/product/README.md)
- [Decisions (ADRs)](docs/decisions/)

## Contributing

Please read [CONTRIBUTING.md](CONTRIBUTING.md) for details on our code of conduct and the process for submitting pull requests.

## Security

Please read [SECURITY.md](SECURITY.md) for our security policy and how to report vulnerabilities.

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Roadmap

See [ROADMAP.md](ROADMAP.md) for the development roadmap and milestones.

## Community

- **Discord**: [Join our community](https://discord.gg/koreos)
- **GitHub Discussions**: [Ask questions](https://github.com/koreos/koreos/discussions)
- **Twitter**: [Follow us](https://twitter.com/koreos)

## Acknowledgments

- [Tauri](https://tauri.app/) - For the amazing desktop framework
- [Radix UI](https://www.radix-ui.com/) - For accessible components
- [Tailwind CSS](https://tailwindcss.com/) - For utility-first styling
- [SQLx](https://github.com/launchbadge/sqlx) - For type-safe database access
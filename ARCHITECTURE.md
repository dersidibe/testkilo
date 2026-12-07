# KoreOS Architecture

## Overview

This document describes the high-level architecture of KoreOS, including system boundaries, data flow, and key design decisions.

## System Context

KoreOS is a desktop-first application with optional server synchronization. The desktop application must function fully offline, with the server providing multi-device sync, collaboration, and remote execution capabilities.

```
┌─────────────────────────────────────────────────────────────────┐
│                        USER DEVICES                             │
│  ┌─────────────┐  ┌─────────────┐  ┌─────────────┐             │
│  │  Desktop    │  │  Desktop    │  │  Mobile     │             │
│  │  (Primary)  │  │  (Secondary)│  │  (Future)   │             │
│  └──────┬──────┘  └──────┬──────┘  └──────┬──────┘             │
└─────────┼────────────────┼────────────────┼─────────────────────┘
          │                │                │
          │    Sync Protocol (WebSocket/HTTP)        │
          │                │                │
          ▼                ▼                ▼
┌─────────────────────────────────────────────────────────────────┐
│                      KOREOS SERVER                              │
│                                                                 │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────────┐  │
│  │   API Gateway │  │  Auth Service │  │  Sync Service        │  │
│  └──────────────┘  └──────────────┘  └──────────────────────┘  │
│                                                                 │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────────────┐  │
│  │  Workspace    │  │  Agent        │  │  Workflow            │  │
│  │  Service      │  │  Runtime      │  │  Engine              │  │
│  └──────────────┘  └──────────────┘  └──────────────────────┘  │
│                                                                 │
│  ┌──────────────────────────────────────────────────────────┐  │
│  │              PostgreSQL + Redis                           │  │
│  └──────────────────────────────────────────────────────────┘  │
└─────────────────────────────────────────────────────────────────┘
```

## Desktop Application Architecture

### Layered Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                    PRESENTATION LAYER                           │
│  React Components │ Pages │ Hooks │ Stores │ Theme              │
├─────────────────────────────────────────────────────────────────┤
│                    IPC BOUNDARY (TAURI)                         │
│  Commands │ Events │ Permissions │ Window Management            │
├─────────────────────────────────────────────────────────────────┤
│                   APPLICATION LAYER                             │
│  Services │ DTOs │ Use Cases │ Validation │ Event Publishing   │
├─────────────────────────────────────────────────────────────────┤
│                      DOMAIN LAYER                               │
│  Entities │ Value Objects │ Domain Events │ Domain Services    │
├─────────────────────────────────────────────────────────────────┤
│                   INFRASTRUCTURE LAYER                          │
│  Database │ Cache │ Messaging │ File System │ External APIs    │
├─────────────────────────────────────────────────────────────────┤
│                    PLATFORM ADAPTER LAYER                       │
│  Tauri │ SQLite │ OS APIs │ Native Dialogs │ Notifications     │
└─────────────────────────────────────────────────────────────────┘
```

### Dependency Direction

```
Presentation → Application → Domain ← Infrastructure
                    ↓
              Platform Adapter
```

**Rules:**
- Domain layer has **zero dependencies** on outer layers
- Application layer depends **only** on Domain
- Infrastructure implements Domain interfaces
- Platform adapters are injected at startup

## Domain Model

### Core Entities

```
Workspace (Aggregate Root)
├── WorkspaceSettings
├── WorkspaceMember (Entity)
│   └── WorkspaceRole (Value Object)
├── Project (Entity)
│   ├── ProjectStatus (Value Object)
│   ├── ProjectPriority (Value Object)
│   └── Task (Entity)
│       ├── TaskStatus (Value Object)
│       ├── TaskPriority (Value Object)
│       ├── TaskDependency (Entity)
│       ├── TaskChecklist (Entity)
│       │   └── TaskChecklistItem (Entity)
│       ├── TaskLabel (Entity)
│       ├── TaskComment (Entity)
│       └── TaskAttachment (Entity)
├── KnowledgeCollection (Entity)
│   ├── KnowledgeCollectionSettings (Value Object)
│   └── KnowledgeItem (Entity)
│       ├── KnowledgeItemStatus (Value Object)
│       ├── KnowledgeTag (Entity)
│       ├── KnowledgeRelation (Entity)
│       └── KnowledgeItemVersion (Entity)
├── Document (Entity)
│   ├── DocumentStatus (Value Object)
│   ├── DocumentType (Value Object)
│   ├── DocumentMetadata (Value Object)
│   ├── DocumentSettings (Value Object)
│   └── DocumentVersion (Entity)
├── Agent (Entity)
│   ├── AgentRole (Value Object)
│   ├── AgentExecutionMode (Value Object)
│   ├── AgentModelConfig (Value Object)
│   ├── AgentPermissions (Value Object)
│   ├── AgentResourceLimits (Value Object)
│   ├── AgentRetryPolicy (Value Object)
│   ├── AgentExecution (Entity)
│   │   ├── ExecutionTrigger (Value Object)
│   │   ├── AgentToolInvocation (Entity)
│   │   ├── AgentApprovalRequest (Entity)
│   │   └── TokenUsage (Value Object)
│   └── AgentExecutionMode (Value Object)
├── Workflow (Entity)
│   ├── WorkflowTrigger (Value Object)
│   ├── WorkflowNode (Entity)
│   ├── WorkflowEdge (Entity)
│   ├── WorkflowVariable (Value Object)
│   ├── WorkflowConfiguration (Value Object)
│   ├── WorkflowPermissions (Value Object)
│   ├── WorkflowExecution (Entity)
│   │   ├── WorkflowNodeExecution (Entity)
│   │   └── WorkflowApproval (Entity)
│   └── WorkflowExecutionStatus (Value Object)
├── Integration (Entity)
│   ├── IntegrationType (Value Object)
│   ├── IntegrationConfig (Value Object)
│   ├── IntegrationAuth (Value Object)
│   ├── IntegrationCapability (Value Object)
│   └── IntegrationStatus (Value Object)
├── Plugin (Entity)
│   ├── PluginManifest (Value Object)
│   ├── PluginPermission (Value Object)
│   ├── PluginCapability (Value Object)
│   └── PluginStatus (Value Object)
├── User (Entity)
│   ├── UserProfile (Value Object)
│   ├── UserPreferences (Value Object)
│   └── UserRole (Value Object)
├── Tag (Entity)
│   └── TagCategory (Value Object)
├── Comment (Entity)
│   └── CommentThread (Entity)
├── Attachment (Entity)
│   └── AttachmentType (Value Object)
└── Events
    ├── ActivityEvent (Domain Event)
    ├── AuditEvent (Domain Event)
    └── DomainEvent (Domain Event)
```

### Identity Strategy

- **EntityId** - UUID v7 (time-ordered) for all entities
- **Typed IDs** - Newtype wrappers (WorkspaceId, ProjectId, TaskId, etc.)
- **ULID** - For human-readable IDs where needed
- **No composite keys** - All entities have single UUID primary keys

### Common Fields

All entities include:
- `id: EntityId` - Unique identifier
- `created_at: DateTime<Utc>` - Creation timestamp
- `updated_at: DateTime<Utc>` - Last modification timestamp
- `deleted_at: Option<DateTime<Utc>>` - Soft delete timestamp
- `version: u64` - Optimistic locking version

## Application Layer

### Service Structure

```
Application Services (Use Cases)
├── WorkspaceService
│   ├── create_workspace
│   ├── get_workspace
│   ├── list_workspaces
│   ├── update_workspace
│   ├── delete_workspace
│   ├── switch_workspace
│   └── manage_members
├── ProjectService
│   ├── create_project
│   ├── get_project
│   ├── list_projects
│   ├── update_project
│   ├── delete_project
│   └── get_project_stats
├── TaskService
│   ├── create_task
│   ├── get_task
│   ├── list_tasks
│   ├── update_task
│   ├── delete_task
│   ├── bulk_update_tasks
│   ├── add_dependency
│   ├── add_checklist
│   ├── add_comment
│   └── get_task_stats
├── KnowledgeService
│   ├── create_collection
│   ├── get_collection
│   ├── list_collections
│   ├── update_collection
│   ├── delete_collection
│   ├── create_item
│   ├── get_item
│   ├── list_items
│   ├── update_item
│   ├── delete_item
│   ├── search_items
│   └── manage_links
├── DocumentService
│   ├── create_document
│   ├── get_document
│   ├── list_documents
│   ├── update_document
│   ├── delete_document
│   ├── search_documents
│   └── manage_versions
├── AgentService
│   ├── create_agent
│   ├── get_agent
│   ├── list_agents
│   ├── update_agent
│   ├── delete_agent
│   ├── execute_agent
│   ├── get_execution_history
│   └── manage_tools
├── WorkflowService
│   ├── create_workflow
│   ├── get_workflow
│   ├── list_workflows
│   ├── update_workflow
│   ├── delete_workflow
│   ├── validate_workflow
│   ├── execute_workflow
│   ├── get_execution_history
│   └── manage_approvals
├── SearchService
│   ├── global_search
│   ├── search_suggestions
│   └── index_entity
├── SettingsService
│   ├── get_user_settings
│   ├── update_user_settings
│   ├── get_workspace_settings
│   ├── update_workspace_settings
│   ├── export_data
│   └── import_data
└── SyncService
    ├── push_changes
    ├── pull_changes
    ├── resolve_conflicts
    └── get_sync_status
```

### DTOs (Data Transfer Objects)

- **Request DTOs** - Input validation, serialization
- **Response DTOs** - Output serialization, API contracts
- **Internal DTOs** - Inter-service communication
- **All DTOs** use `serde` for serialization, `validator` for validation

### Event Publishing

Application services publish domain events after successful operations:

```rust
// Example: Task creation
async fn create_task(&self, dto: CreateTaskDto, reporter_id: EntityId) -> Result<TaskDto> {
    let task = Task::new(...);
    self.task_repository.create(&task).await?;
    
    // Publish domain event
    self.event_publisher.publish_domain(DomainEvent {
        event_type: "TaskCreated".to_string(),
        aggregate_id: task.id,
        aggregate_type: "Task".to_string(),
        payload: serde_json::to_value(&task)?,
        // ...
    }).await?;
    
    // Publish activity event
    self.event_publisher.publish_activity(ActivityEvent {
        action: ActivityAction::Created,
        entity_type: "Task".to_string(),
        entity_id: task.id,
        actor_id: reporter_id,
        // ...
    }).await?;
    
    Ok(task.into())
}
```

## Infrastructure Layer

### Database

#### SQLite (Desktop)
- **Embedded** - No separate process
- **WAL Mode** - Concurrent readers, single writer
- **Foreign Keys** - Enforced referential integrity
- **Migrations** - SQLx offline migrations
- **Connection Pool** - Sized for desktop (5-10 connections)

#### PostgreSQL (Server)
- **Connection Pooling** - PgBouncer or deadpool
- **Read Replicas** - For scaling reads
- **Partitioning** - For large tables (audit_events, activity_events)
- **Indexes** - Optimized for query patterns

### Schema Design Principles

1. **One table per aggregate root**
2. **JSONB for flexible fields** (custom_fields, metadata, settings)
3. **Separate tables for entities** (not EAV)
4. **Foreign keys** for all relationships
5. **Indexes** on query predicates
6. **Soft deletes** with `deleted_at` timestamp
7. **Version column** for optimistic locking

### Caching

#### Memory Cache (Desktop)
- **In-memory LRU** - For frequently accessed data
- **TTL-based expiration** - Configurable per entity type
- **Write-through** - Cache updated on write

#### Redis Cache (Server)
- **Distributed** - Shared across instances
- **Pub/Sub** - Cache invalidation
- **Cluster mode** - For scaling

### Messaging

#### In-Memory (Desktop)
- **Tokio broadcast channels** - For event distribution
- **Request-reply** - For Tauri command responses
- **No persistence** - Events lost on restart

#### Redis (Server)
- **Streams** - Event sourcing
- **Pub/Sub** - Real-time notifications
- **Consumer Groups** - Work distribution

### File Storage

#### Desktop
- **Local filesystem** - `~/.local/share/koreos/`
- **Content-addressable** - SHA-256 for deduplication
- **Organized by workspace** - `{workspace_id}/attachments/`

#### Server
- **S3-compatible** - MinIO, AWS S3, GCS, Azure
- **Presigned URLs** - Direct client upload/download
- **CDN** - For public assets

## Platform Adapter Layer (Tauri)

### Command Registration

```rust
// Commands are thin adapters
#[tauri::command]
async fn create_task(
    state: State<'_, AppState>,
    dto: CreateTaskDto,
) -> Result<TaskDto, TauriError> {
    let app = state.application();
    app.task_service.create_task(dto, get_current_user_id()?).await
        .map_err(TauriError::from)
}
```

### Event System

```rust
// Frontend listens to backend events
#[tauri::command]
async fn listen_events(
    app: tauri::AppHandle,
    event: String,
) -> Result<(), TauriError> {
    // Emit to frontend
    app.emit_all(&event, payload)?;
    Ok(())
}
```

### Permissions

- **Capability-based** - Defined in `tauri.conf.json`
- **Least privilege** - Only required permissions
- **User consent** - For sensitive operations

### Window Management

- **Single main window** - With sidebar, header, content
- **Modal dialogs** - For confirmations, forms
- **System tray** - Background operation
- **Global shortcuts** - `Cmd+K` for search

## Synchronization Architecture

### Offline-First Design

```
Local Mutation → Local DB + Outbox → Background Sync → Server Ack → Mark Synced
```

### Outbox Pattern

```sql
CREATE TABLE sync_outbox (
    id UUID PRIMARY KEY,
    workspace_id UUID NOT NULL,
    entity_type TEXT NOT NULL,
    entity_id UUID NOT NULL,
    operation TEXT NOT NULL, -- create, update, delete
    payload JSONB NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending',
    retry_count INTEGER DEFAULT 0,
    last_error TEXT,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW(),
    acknowledged_at TIMESTAMPTZ
);
```

### Sync Protocol

1. **Client** → Polls server for changes (or WebSocket push)
2. **Server** → Returns inbox operations since last sync
3. **Client** → Applies operations transactionally
4. **Client** → Sends pending outbox operations
5. **Server** → Validates, applies, acknowledges
6. **Client** → Marks acknowledged operations complete

### Conflict Resolution

| Entity Type | Strategy |
|-------------|----------|
| Metadata    | Last-write-wins (server timestamp) |
| Task Status | Operational Transform / User prompt |
| Document    | Git-like merge / User prompt |
| Knowledge   | Operational Transform / User prompt |
| Settings    | Server wins |
| Permissions | Server wins |

### Sync State

```rust
struct SyncState {
    last_successful_sync: Option<DateTime<Utc>>,
    pending_outbox_count: usize,
    failed_outbox_count: usize,
    inbox_pending_count: usize,
    conflicts_requiring_resolution: usize,
    connection_status: ConnectionStatus,
}
```

## Security Architecture

### Authentication

- **Desktop** - Local authentication (biometric, password)
- **Server** - JWT tokens with refresh rotation
- **API Keys** - For integrations and server-to-server

### Authorization

- **RBAC** - Workspace roles (Owner, Admin, Member, Viewer)
- **Permission-based** - Fine-grained permissions
- **Resource-level** - Per-entity permissions

### Data Protection

- **At-rest encryption** - SQLite encryption (SQLCipher) / PostgreSQL TDE
- **In-transit** - TLS 1.3 for all network communication
- **Secrets** - OS keychain / Vault for API keys, tokens
- **PII** - Minimal collection, local-first

### Agent Security

- **Tool permissions** - Explicit allowlist per agent
- **Approval gates** - Human-in-the-loop for sensitive operations
- **Resource limits** - Token, time, memory, CPU limits
- **Sandboxing** - WASM for untrusted code execution

## Observability

### Logging

- **Structured logging** - JSON format with tracing
- **Levels** - ERROR, WARN, INFO, DEBUG, TRACE
- **Correlation IDs** - For distributed tracing
- **Sampling** - For high-volume events

### Metrics

- **Application** - Latency, throughput, error rates
- **Database** - Query latency, connection pool, cache hit rate
- **Sync** - Latency, conflicts, throughput
- **Agents** - Execution time, token usage, cost

### Tracing

- **OpenTelemetry** - Standard instrumentation
- **Spans** - For IPC, database, HTTP, sync operations
- **Context propagation** - Across IPC boundary

## Deployment

### Desktop

- **Tauri Bundler** - Creates platform-specific installers
- **Auto-update** - Tauri updater with signature verification
- **Code signing** - Platform certificates
- **Distribution** - GitHub Releases, website, package managers

### Server

- **Container** - Docker image with distroless base
- **Orchestration** - Kubernetes (Helm charts) or Docker Compose
- **Database** - Managed PostgreSQL (Cloud SQL, RDS, etc.)
- **Redis** - Managed Redis (Cloud Memorystore, ElastiCache, etc.)
- **TLS** - Automated via cert-manager / Let's Encrypt

## ADRs (Architecture Decision Records)

See [docs/decisions/](docs/decisions/) for detailed ADRs:

1. [ADR-001: Tauri for Desktop](docs/decisions/001-tauri-for-desktop.md)
2. [ADR-002: Rust for Core](docs/decisions/002-rust-for-core.md)
3. [ADR-003: SQLite for Local Storage](docs/decisions/003-sqlite-for-local-storage.md)
4. [ADR-004: PostgreSQL for Server](docs/decisions/004-postgresql-for-server.md)
5. [ADR-005: Event-Driven Architecture](docs/decisions/005-event-driven-architecture.md)
6. [ADR-006: Offline-First Sync](docs/decisions/006-offline-first-sync.md)
7. [ADR-007: Agent Sandboxing](docs/decisions/007-agent-sandboxing.md)
8. [ADR-008: Plugin Architecture](docs/decisions/008-plugin-architecture.md)
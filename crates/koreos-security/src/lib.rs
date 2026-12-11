//! KoreOS Security - RBAC, encryption, audit logging
//!
//! This crate provides the security infrastructure for KoreOS,
//! including authentication, authorization, encryption, and audit logging.

pub mod audit;
pub mod auth;
pub mod crypto;
pub mod rbac;
pub mod session;

pub use audit::{AuditLogger, AuditEvent, AuditLevel};
pub use auth::{AuthService, AuthConfig, Credentials, TokenPair};
pub use crypto::{EncryptionService, HashService, KeyManager};
pub use rbac::{RbacService, Role, Permission, Policy};
pub use session::{SessionManager, Session, SessionConfig};

/// Re-export common types
pub use koreos_common::{KoreosError, KoreosResult};
pub use koreos_domain::*;
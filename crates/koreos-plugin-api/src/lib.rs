//! KoreOS Plugin API - Plugin system and WASM sandboxing
//!
//! This crate provides the plugin infrastructure for KoreOS,
//! including plugin manifests, capability system, and WASM runtime.

pub mod capability;
pub mod manifest;
pub mod registry;
pub mod runtime;
pub mod sandbox;

pub use capability::{Capability, CapabilitySet, Permission};
pub use manifest::{PluginManifest, PluginMetadata, PluginDependency};
pub use registry::{PluginRegistry, PluginEntry};
pub use runtime::{PluginRuntime, PluginInstance};
pub use sandbox::{PluginSandbox, SandboxConfig, SandboxLimits};

/// Re-export common types
pub use koreos_common::{KoreosError, KoreosResult};
pub use koreos_domain::*;
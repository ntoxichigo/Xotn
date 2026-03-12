//! Error types for Xotn Core

use thiserror::Error;

/// Core error types
#[derive(Error, Debug)]
pub enum CoreError {
    /// Actor-related errors
    #[error("Actor error: {0}")]
    ActorError(String),
    
    /// Resource management errors
    #[error("Resource error: {0}")]
    ResourceError(String),
    
    /// Capability errors
    #[error("Capability error: {0}")]
    CapabilityError(String),
    
    /// Runtime errors
    #[error("Runtime error: {0}")]
    RuntimeError(String),
    
    /// Configuration errors
    #[error("Configuration error: {0}")]
    ConfigError(String),
    
    /// IO errors
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
    
    /// Serialization errors
    #[error("Serialization error: {0}")]
    SerdeError(#[from] serde_json::Error),
    
    /// WASM errors
    #[error("WASM error: {0}")]
    WasmError(String),
    
    /// Generic errors
    #[error("Error: {0}")]
    Generic(#[from] anyhow::Error),
}

/// Result type for core operations
pub type CoreResult<T> = Result<T, CoreError>;

impl CoreError {
    /// Create an actor error
    pub fn actor(msg: impl Into<String>) -> Self {
        Self::ActorError(msg.into())
    }
    
    /// Create a resource error
    pub fn resource(msg: impl Into<String>) -> Self {
        Self::ResourceError(msg.into())
    }
    
    /// Create a capability error
    pub fn capability(msg: impl Into<String>) -> Self {
        Self::CapabilityError(msg.into())
    }
    
    /// Create a runtime error
    pub fn runtime(msg: impl Into<String>) -> Self {
        Self::RuntimeError(msg.into())
    }
    
    /// Create a WASM error
    pub fn wasm(msg: impl Into<String>) -> Self {
        Self::WasmError(msg.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_creation() {
        let err = CoreError::actor("test error");
        assert!(err.to_string().contains("Actor error"));
    }
}

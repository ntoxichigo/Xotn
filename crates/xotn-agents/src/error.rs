//! Error types for Xotn Agents

use thiserror::Error;

/// Agent error types
#[derive(Error, Debug)]
pub enum AgentError {
    /// Agent not found
    #[error("Agent not found: {0}")]
    NotFound(String),
    
    /// Agent already exists
    #[error("Agent already exists: {0}")]
    AlreadyExists(String),
    
    /// Agent is busy
    #[error("Agent is busy: {0}")]
    Busy(String),
    
    /// Agent processing error
    #[error("Processing error: {0}")]
    ProcessingError(String),
    
    /// LLM error
    #[error("LLM error: {0}")]
    LlmError(String),
    
    /// Swarm error
    #[error("Swarm error: {0}")]
    SwarmError(String),
    
    /// Collaboration error
    #[error("Collaboration error: {0}")]
    CollaborationError(String),
    
    /// Core error
    #[error("Core error: {0}")]
    CoreError(#[from] xotn_core::error::CoreError),
    
    /// Generic error
    #[error("Error: {0}")]
    Generic(#[from] anyhow::Error),
}

/// Result type for agent operations
pub type AgentResult<T> = Result<T, AgentError>;

impl AgentError {
    /// Create a not found error
    pub fn not_found(msg: impl Into<String>) -> Self {
        Self::NotFound(msg.into())
    }
    
    /// Create an already exists error
    pub fn already_exists(msg: impl Into<String>) -> Self {
        Self::AlreadyExists(msg.into())
    }
    
    /// Create a busy error
    pub fn busy(msg: impl Into<String>) -> Self {
        Self::Busy(msg.into())
    }
    
    /// Create a processing error
    pub fn processing(msg: impl Into<String>) -> Self {
        Self::ProcessingError(msg.into())
    }
    
    /// Create an LLM error
    pub fn llm(msg: impl Into<String>) -> Self {
        Self::LlmError(msg.into())
    }
    
    /// Create a swarm error
    pub fn swarm(msg: impl Into<String>) -> Self {
        Self::SwarmError(msg.into())
    }
    
    /// Create a collaboration error
    pub fn collaboration(msg: impl Into<String>) -> Self {
        Self::CollaborationError(msg.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_creation() {
        let err = AgentError::not_found("test agent");
        assert!(err.to_string().contains("Agent not found"));
    }
}

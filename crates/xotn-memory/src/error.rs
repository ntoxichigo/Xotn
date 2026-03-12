//! Error types for Xotn Memory

use thiserror::Error;

/// Memory error types
#[derive(Error, Debug)]
pub enum MemoryError {
    /// Vector store error
    #[error("Vector store error: {0}")]
    VectorStoreError(String),
    
    /// Graph store error
    #[error("Graph store error: {0}")]
    GraphStoreError(String),
    
    /// Embedding error
    #[error("Embedding error: {0}")]
    EmbeddingError(String),
    
    /// Memory plane error
    #[error("Memory plane error: {0}")]
    MemoryPlaneError(String),
    
    /// Not found
    #[error("Not found: {0}")]
    NotFound(String),
    
    /// Core error
    #[error("Core error: {0}")]
    CoreError(#[from] xotn_core::error::CoreError),
    
    /// Generic error
    #[error("Error: {0}")]
    Generic(#[from] anyhow::Error),
}

/// Result type for memory operations
pub type MemoryResult<T> = Result<T, MemoryError>;

impl MemoryError {
    /// Create a vector store error
    pub fn vector_store(msg: impl Into<String>) -> Self {
        Self::VectorStoreError(msg.into())
    }
    
    /// Create a graph store error
    pub fn graph_store(msg: impl Into<String>) -> Self {
        Self::GraphStoreError(msg.into())
    }
    
    /// Create an embedding error
    pub fn embedding(msg: impl Into<String>) -> Self {
        Self::EmbeddingError(msg.into())
    }
    
    /// Create a memory plane error
    pub fn memory_plane(msg: impl Into<String>) -> Self {
        Self::MemoryPlaneError(msg.into())
    }
    
    /// Create a not found error
    pub fn not_found(msg: impl Into<String>) -> Self {
        Self::NotFound(msg.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_creation() {
        let err = MemoryError::vector_store("test error");
        assert!(err.to_string().contains("Vector store error"));
    }
}

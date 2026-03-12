//! Xotn Memory Plane
//!
//! Unified vector/graph database for all knowledge and history,
//! with local embeddings and self-evolving capabilities.

pub mod error;
pub mod vector;
pub mod graph;
pub mod embeddings;
pub mod memory;

pub use error::{MemoryError, MemoryResult};
pub use vector::VectorStore;
pub use graph::GraphStore;
pub use embeddings::EmbeddingEngine;
pub use memory::MemoryPlane;

/// Initialize the memory plane
pub async fn init() -> MemoryResult<MemoryPlane> {
    tracing::info!("Initializing Xotn memory plane");
    MemoryPlane::new().await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_init() {
        let memory = init().await.unwrap();
        assert!(memory.is_initialized());
    }
}

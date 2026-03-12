//! Memory Plane
//!
//! Unified memory plane that combines vector and graph storage
//! for comprehensive knowledge management.

use std::sync::Arc;
use tokio::sync::RwLock;
use serde::{Deserialize, Serialize};
use crate::error::{MemoryError, MemoryResult};
use crate::vector::VectorStore;
use crate::graph::GraphStore;
use crate::embeddings::EmbeddingEngine;

/// Memory entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryEntry {
    /// Entry ID
    pub id: String,
    /// Content
    pub content: String,
    /// Entry type
    pub entry_type: MemoryType,
    /// Metadata
    pub metadata: serde_json::Value,
    /// Timestamp
    pub timestamp: chrono::DateTime<chrono::Utc>,
    /// Vector embedding
    pub embedding: Option<Vec<f32>>,
}

/// Memory type
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MemoryType {
    /// Conversation memory
    Conversation,
    /// Knowledge memory
    Knowledge,
    /// Task memory
    Task,
    /// Habit memory
    Habit,
    /// Custom memory
    Custom(String),
}

/// Memory plane configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryPlaneConfig {
    /// Vector store configuration
    pub vector_config: crate::vector::VectorStoreConfig,
    /// Graph store configuration
    pub graph_config: crate::graph::GraphStoreConfig,
    /// Embedding configuration
    pub embedding_config: crate::embeddings::EmbeddingConfig,
}

impl Default for MemoryPlaneConfig {
    fn default() -> Self {
        Self {
            vector_config: crate::vector::VectorStoreConfig::default(),
            graph_config: crate::graph::GraphStoreConfig::default(),
            embedding_config: crate::embeddings::EmbeddingConfig::default(),
        }
    }
}

/// Memory plane
pub struct MemoryPlane {
    config: MemoryPlaneConfig,
    vector_store: VectorStore,
    graph_store: GraphStore,
    embedding_engine: EmbeddingEngine,
    entries: Arc<RwLock<Vec<MemoryEntry>>>,
    initialized: Arc<RwLock<bool>>,
}

impl MemoryPlane {
    /// Create a new memory plane
    pub async fn new() -> MemoryResult<Self> {
        tracing::info!("Creating memory plane");
        
        let vector_store = VectorStore::new().await?;
        let graph_store = GraphStore::new().await?;
        let embedding_engine = EmbeddingEngine::new().await?;
        
        Ok(Self {
            config: MemoryPlaneConfig::default(),
            vector_store,
            graph_store,
            embedding_engine,
            entries: Arc::new(RwLock::new(Vec::new())),
            initialized: Arc::new(RwLock::new(true)),
        })
    }
    
    /// Create a memory plane with custom configuration
    pub async fn with_config(config: MemoryPlaneConfig) -> MemoryResult<Self> {
        tracing::info!("Creating memory plane with custom config");
        
        let vector_store = VectorStore::with_config(config.vector_config.clone()).await?;
        let graph_store = GraphStore::with_config(config.graph_config.clone()).await?;
        let embedding_engine = EmbeddingEngine::with_config(config.embedding_config.clone()).await?;
        
        Ok(Self {
            config,
            vector_store,
            graph_store,
            embedding_engine,
            entries: Arc::new(RwLock::new(Vec::new())),
            initialized: Arc::new(RwLock::new(true)),
        })
    }
    
    /// Store a memory entry
    pub async fn store(&self, entry: MemoryEntry) -> MemoryResult<String> {
        let id = entry.id.clone();
        
        // Generate embedding if not provided
        let embedding = if let Some(emb) = entry.embedding {
            emb
        } else {
            self.embedding_engine.embed(&entry.content).await?
        };
        
        // Store in vector store
        let vector_entry = crate::vector::VectorEntry {
            id: id.clone(),
            embedding,
            metadata: entry.metadata.clone(),
            timestamp: entry.timestamp,
        };
        self.vector_store.insert(vector_entry).await?;
        
        // Store in entries
        {
            let mut entries = self.entries.write().await;
            entries.push(entry);
        }
        
        Ok(id)
    }
    
    /// Search memories by semantic similarity
    pub async fn search(&self, query: &str, top_k: usize) -> MemoryResult<Vec<MemoryEntry>> {
        // Generate query embedding
        let query_embedding = self.embedding_engine.embed(query).await?;
        
        // Search vector store
        let vector_results = self.vector_store.search(query_embedding, top_k).await?;
        
        // Get full entries
        let entries = self.entries.read().await;
        let mut results = Vec::new();
        
        for vector_result in vector_results {
            if let Some(entry) = entries.iter().find(|e| e.id == vector_result.id) {
                results.push(entry.clone());
            }
        }
        
        Ok(results)
    }
    
    /// Get memory entry by ID
    pub async fn get(&self, id: &str) -> MemoryResult<Option<MemoryEntry>> {
        let entries = self.entries.read().await;
        Ok(entries.iter().find(|e| e.id == id).cloned())
    }
    
    /// Delete memory entry
    pub async fn delete(&self, id: &str) -> MemoryResult<bool> {
        // Delete from vector store
        self.vector_store.delete(id).await?;
        
        // Delete from entries
        let mut entries = self.entries.write().await;
        let len_before = entries.len();
        entries.retain(|e| e.id != id);
        Ok(entries.len() < len_before)
    }
    
    /// Get memory count
    pub async fn count(&self) -> usize {
        let entries = self.entries.read().await;
        entries.len()
    }
    
    /// Get memories by type
    pub async fn get_by_type(&self, memory_type: MemoryType) -> MemoryResult<Vec<MemoryEntry>> {
        let entries = self.entries.read().await;
        Ok(entries
            .iter()
            .filter(|e| std::mem::discriminant(&e.entry_type) == std::mem::discriminant(&memory_type))
            .cloned()
            .collect())
    }
    
    /// Check if initialized
    pub fn is_initialized(&self) -> bool {
        // For now, return true. In a real implementation, this would check the initialized state
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_memory_plane_creation() {
        let memory = MemoryPlane::new().await.unwrap();
        assert!(memory.is_initialized());
    }

    #[tokio::test]
    async fn test_memory_store_and_search() {
        let memory = MemoryPlane::new().await.unwrap();
        
        let entry = MemoryEntry {
            id: "test1".to_string(),
            content: "This is a test memory".to_string(),
            entry_type: MemoryType::Knowledge,
            metadata: serde_json::json!({"source": "test"}),
            timestamp: chrono::Utc::now(),
            embedding: None,
        };
        
        let id = memory.store(entry).await.unwrap();
        assert_eq!(id, "test1");
        
        let results = memory.search("test memory", 1).await.unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "test1");
    }
}

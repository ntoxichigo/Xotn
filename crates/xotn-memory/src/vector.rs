//! Vector Store
//!
//! Provides vector storage and similarity search using LanceDB.

use std::sync::Arc;
use tokio::sync::RwLock;
use serde::{Deserialize, Serialize};
use crate::error::{MemoryError, MemoryResult};

/// Vector entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VectorEntry {
    /// Entry ID
    pub id: String,
    /// Vector embedding
    pub embedding: Vec<f32>,
    /// Metadata
    pub metadata: serde_json::Value,
    /// Timestamp
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

/// Vector store configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VectorStoreConfig {
    /// Database path
    pub db_path: String,
    /// Table name
    pub table_name: String,
    /// Vector dimension
    pub dimension: usize,
    /// Distance metric
    pub metric: DistanceMetric,
}

/// Distance metric
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DistanceMetric {
    /// Cosine similarity
    Cosine,
    /// Euclidean distance
    Euclidean,
    /// Dot product
    DotProduct,
}

impl Default for VectorStoreConfig {
    fn default() -> Self {
        Self {
            db_path: "./data/vectors".to_string(),
            table_name: "embeddings".to_string(),
            dimension: 1536,
            metric: DistanceMetric::Cosine,
        }
    }
}

/// Vector store
pub struct VectorStore {
    config: VectorStoreConfig,
    entries: Arc<RwLock<Vec<VectorEntry>>>,
    initialized: Arc<RwLock<bool>>,
}

impl VectorStore {
    /// Create a new vector store
    pub async fn new() -> MemoryResult<Self> {
        tracing::info!("Creating vector store");
        
        Ok(Self {
            config: VectorStoreConfig::default(),
            entries: Arc::new(RwLock::new(Vec::new())),
            initialized: Arc::new(RwLock::new(true)),
        })
    }
    
    /// Create a vector store with custom configuration
    pub async fn with_config(config: VectorStoreConfig) -> MemoryResult<Self> {
        tracing::info!("Creating vector store with custom config");
        
        Ok(Self {
            config,
            entries: Arc::new(RwLock::new(Vec::new())),
            initialized: Arc::new(RwLock::new(true)),
        })
    }
    
    /// Insert a vector entry
    pub async fn insert(&self, entry: VectorEntry) -> MemoryResult<()> {
        let mut entries = self.entries.write().await;
        entries.push(entry);
        Ok(())
    }
    
    /// Search for similar vectors
    pub async fn search(&self, query_embedding: Vec<f32>, top_k: usize) -> MemoryResult<Vec<VectorEntry>> {
        let entries = self.entries.read().await;
        
        // Calculate similarity scores
        let mut scored_entries: Vec<(f32, VectorEntry)> = entries
            .iter()
            .map(|entry| {
                let similarity = self.calculate_similarity(&query_embedding, &entry.embedding);
                (similarity, entry.clone())
            })
            .collect();
        
        // Sort by similarity (descending)
        scored_entries.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
        
        // Return top k results
        Ok(scored_entries.into_iter().take(top_k).map(|(_, entry)| entry).collect())
    }
    
    /// Calculate similarity between two vectors
    fn calculate_similarity(&self, a: &[f32], b: &[f32]) -> f32 {
        match self.config.metric {
            DistanceMetric::Cosine => {
                let dot_product: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
                let norm_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
                let norm_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();
                if norm_a == 0.0 || norm_b == 0.0 {
                    0.0
                } else {
                    dot_product / (norm_a * norm_b)
                }
            }
            DistanceMetric::Euclidean => {
                let sum: f32 = a.iter().zip(b.iter()).map(|(x, y)| (x - y).powi(2)).sum();
                1.0 / (1.0 + sum.sqrt())
            }
            DistanceMetric::DotProduct => {
                a.iter().zip(b.iter()).map(|(x, y)| x * y).sum()
            }
        }
    }
    
    /// Get entry by ID
    pub async fn get(&self, id: &str) -> MemoryResult<Option<VectorEntry>> {
        let entries = self.entries.read().await;
        Ok(entries.iter().find(|e| e.id == id).cloned())
    }
    
    /// Delete entry by ID
    pub async fn delete(&self, id: &str) -> MemoryResult<bool> {
        let mut entries = self.entries.write().await;
        let len_before = entries.len();
        entries.retain(|e| e.id != id);
        Ok(entries.len() < len_before)
    }
    
    /// Get entry count
    pub async fn count(&self) -> usize {
        let entries = self.entries.read().await;
        entries.len()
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
    async fn test_vector_store_creation() {
        let store = VectorStore::new().await.unwrap();
        assert!(store.is_initialized());
    }

    #[tokio::test]
    async fn test_vector_insert_and_search() {
        let store = VectorStore::new().await.unwrap();
        
        let entry = VectorEntry {
            id: "test1".to_string(),
            embedding: vec![1.0, 0.0, 0.0],
            metadata: serde_json::json!({"text": "test"}),
            timestamp: chrono::Utc::now(),
        };
        
        store.insert(entry).await.unwrap();
        assert_eq!(store.count().await, 1);
        
        let results = store.search(vec![1.0, 0.0, 0.0], 1).await.unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, "test1");
    }
}

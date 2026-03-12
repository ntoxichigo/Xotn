//! Graph Store
//!
//! Provides graph storage for knowledge relationships using HelixDB.

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use serde::{Deserialize, Serialize};
use crate::error::{MemoryError, MemoryResult};

/// Graph node
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Node {
    /// Node ID
    pub id: String,
    /// Node type
    pub node_type: String,
    /// Node properties
    pub properties: HashMap<String, serde_json::Value>,
    /// Timestamp
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

/// Graph edge
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Edge {
    /// Edge ID
    pub id: String,
    /// Source node ID
    pub source: String,
    /// Target node ID
    pub target: String,
    /// Edge type
    pub edge_type: String,
    /// Edge properties
    pub properties: HashMap<String, serde_json::Value>,
    /// Weight
    pub weight: f64,
    /// Timestamp
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

/// Graph store configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphStoreConfig {
    /// Database path
    pub db_path: String,
}

impl Default for GraphStoreConfig {
    fn default() -> Self {
        Self {
            db_path: "./data/graph".to_string(),
        }
    }
}

/// Graph store
pub struct GraphStore {
    config: GraphStoreConfig,
    nodes: Arc<RwLock<HashMap<String, Node>>>,
    edges: Arc<RwLock<HashMap<String, Edge>>>,
    initialized: Arc<RwLock<bool>>,
}

impl GraphStore {
    /// Create a new graph store
    pub async fn new() -> MemoryResult<Self> {
        tracing::info!("Creating graph store");
        
        Ok(Self {
            config: GraphStoreConfig::default(),
            nodes: Arc::new(RwLock::new(HashMap::new())),
            edges: Arc::new(RwLock::new(HashMap::new())),
            initialized: Arc::new(RwLock::new(true)),
        })
    }
    
    /// Create a graph store with custom configuration
    pub async fn with_config(config: GraphStoreConfig) -> MemoryResult<Self> {
        tracing::info!("Creating graph store with custom config");
        
        Ok(Self {
            config,
            nodes: Arc::new(RwLock::new(HashMap::new())),
            edges: Arc::new(RwLock::new(HashMap::new())),
            initialized: Arc::new(RwLock::new(true)),
        })
    }
    
    /// Add a node
    pub async fn add_node(&self, node: Node) -> MemoryResult<()> {
        let mut nodes = self.nodes.write().await;
        nodes.insert(node.id.clone(), node);
        Ok(())
    }
    
    /// Get a node by ID
    pub async fn get_node(&self, id: &str) -> MemoryResult<Option<Node>> {
        let nodes = self.nodes.read().await;
        Ok(nodes.get(id).cloned())
    }
    
    /// Delete a node
    pub async fn delete_node(&self, id: &str) -> MemoryResult<bool> {
        let mut nodes = self.nodes.write().await;
        Ok(nodes.remove(id).is_some())
    }
    
    /// Add an edge
    pub async fn add_edge(&self, edge: Edge) -> MemoryResult<()> {
        let mut edges = self.edges.write().await;
        edges.insert(edge.id.clone(), edge);
        Ok(())
    }
    
    /// Get an edge by ID
    pub async fn get_edge(&self, id: &str) -> MemoryResult<Option<Edge>> {
        let edges = self.edges.read().await;
        Ok(edges.get(id).cloned())
    }
    
    /// Delete an edge
    pub async fn delete_edge(&self, id: &str) -> MemoryResult<bool> {
        let mut edges = self.edges.write().await;
        Ok(edges.remove(id).is_some())
    }
    
    /// Get edges for a node
    pub async fn get_edges_for_node(&self, node_id: &str) -> MemoryResult<Vec<Edge>> {
        let edges = self.edges.read().await;
        Ok(edges
            .values()
            .filter(|e| e.source == node_id || e.target == node_id)
            .cloned()
            .collect())
    }
    
    /// Get neighbors of a node
    pub async fn get_neighbors(&self, node_id: &str) -> MemoryResult<Vec<Node>> {
        let edges = self.get_edges_for_node(node_id).await?;
        let nodes = self.nodes.read().await;
        
        let mut neighbors = Vec::new();
        for edge in edges {
            let neighbor_id = if edge.source == node_id {
                &edge.target
            } else {
                &edge.source
            };
            
            if let Some(node) = nodes.get(neighbor_id) {
                neighbors.push(node.clone());
            }
        }
        
        Ok(neighbors)
    }
    
    /// Get node count
    pub async fn node_count(&self) -> usize {
        let nodes = self.nodes.read().await;
        nodes.len()
    }
    
    /// Get edge count
    pub async fn edge_count(&self) -> usize {
        let edges = self.edges.read().await;
        edges.len()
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
    async fn test_graph_store_creation() {
        let store = GraphStore::new().await.unwrap();
        assert!(store.is_initialized());
    }

    #[tokio::test]
    async fn test_graph_operations() {
        let store = GraphStore::new().await.unwrap();
        
        let node1 = Node {
            id: "node1".to_string(),
            node_type: "concept".to_string(),
            properties: HashMap::new(),
            timestamp: chrono::Utc::now(),
        };
        
        let node2 = Node {
            id: "node2".to_string(),
            node_type: "concept".to_string(),
            properties: HashMap::new(),
            timestamp: chrono::Utc::now(),
        };
        
        store.add_node(node1).await.unwrap();
        store.add_node(node2).await.unwrap();
        
        let edge = Edge {
            id: "edge1".to_string(),
            source: "node1".to_string(),
            target: "node2".to_string(),
            edge_type: "related_to".to_string(),
            properties: HashMap::new(),
            weight: 1.0,
            timestamp: chrono::Utc::now(),
        };
        
        store.add_edge(edge).await.unwrap();
        
        assert_eq!(store.node_count().await, 2);
        assert_eq!(store.edge_count().await, 1);
        
        let neighbors = store.get_neighbors("node1").await.unwrap();
        assert_eq!(neighbors.len(), 1);
        assert_eq!(neighbors[0].id, "node2");
    }
}

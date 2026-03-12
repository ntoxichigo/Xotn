//! Xotn Agents - Enhanced Agent Runtime
//!
//! Provides multi-agent swarm architecture with LLM scheduling,
//! proactive mode, and agent collaboration protocols.

pub mod agent;
pub mod error;
pub mod swarm;
pub mod scheduler;
pub mod collaboration;
pub mod proactive;

pub use agent::{Agent, AgentConfig, AgentState};
pub use error::{AgentError, AgentResult};
pub use swarm::{Swarm, SwarmConfig};
pub use scheduler::{Scheduler, SchedulerConfig};
pub use collaboration::{CollaborationProtocol, Message};
pub use proactive::{ProactiveMode, HabitLearner};

/// Initialize the agent system
pub async fn init() -> AgentResult<Swarm> {
    tracing::info!("Initializing Xotn agent system");
    Swarm::new().await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_init() {
        let swarm = init().await.unwrap();
        assert!(swarm.agent_count().await == 0);
    }
}

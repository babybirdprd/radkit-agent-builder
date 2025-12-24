use radkit::agent::Agent;
use radkit::agent::AgentDefinition;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BuilderAgentContext {}

pub fn create_builder_agent() -> AgentDefinition {
    Agent::builder()
        .with_name("Agent Builder")
        .with_description("I help you build and configure other agents.")
        .build()
}

pub fn build_agent_from_config(config: &crate::builder::AgentConfig) -> AgentDefinition {
    let builder = Agent::builder()
        .with_name(&config.name)
        .with_description(&config.description_or_default());

    // In a real implementation, we would attach skills here based on config.tools

    builder.build()
}

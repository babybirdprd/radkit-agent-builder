use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub enum ExtensionType {
    Tool,  // Stateless: Input -> Logic -> Output
    Skill, // Stateful: A2A SkillHandler logic
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Extension {
    pub id: String,
    pub ext_type: ExtensionType,
    pub description: String,
    pub rhai_code: String, // The generated script
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
pub struct AgentConfig {
    pub provider: String, // e.g., "OpenAI", "Anthropic"
    pub model: String,    // User-defined: e.g., "gpt-4o" or "claude-3-5-sonnet"
    pub api_key: String,
    pub system_prompt: String,
    pub extensions: Vec<Extension>,
}

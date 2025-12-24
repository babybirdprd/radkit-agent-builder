use serde::{Deserialize, Serialize};
use dioxus::prelude::*;
use std::sync::{Arc, Mutex};
use once_cell::sync::Lazy;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AgentConfig {
    pub name: String,
    pub model: String,
    pub instructions: String,
    pub tools: Vec<String>,
}

impl AgentConfig {
    pub fn description_or_default(&self) -> String {
        format!("An agent using model {}", self.model)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ToolConfig {
    pub name: String,
    pub description: String,
}

// Global state
static AGENTS: Lazy<Arc<Mutex<Vec<AgentConfig>>>> = Lazy::new(|| {
    Arc::new(Mutex::new(vec![]))
});

static AVAILABLE_TOOLS: Lazy<Vec<ToolConfig>> = Lazy::new(|| {
    vec![
        ToolConfig { name: "web_search".to_string(), description: "Search the web".to_string() },
        ToolConfig { name: "calculator".to_string(), description: "Perform math calculations".to_string() },
        ToolConfig { name: "file_system".to_string(), description: "Read and write files".to_string() },
        ToolConfig { name: "code_interpreter".to_string(), description: "Execute Python code".to_string() },
    ]
});

// --- Core Logic (Testable) ---

pub fn list_agents_logic() -> Vec<AgentConfig> {
    let agents = AGENTS.lock().unwrap();
    agents.clone()
}

pub fn create_agent_logic(name: String, model: String, instructions: String) {
    let mut agents = AGENTS.lock().unwrap();
    agents.push(AgentConfig {
        name,
        model,
        instructions,
        tools: vec![],
    });
}

pub fn update_agent_tools_logic(agent_name: String, tools: Vec<String>) {
    let mut agents = AGENTS.lock().unwrap();
    if let Some(agent) = agents.iter_mut().find(|a| a.name == agent_name) {
        agent.tools = tools;
    }
}

pub fn list_tools_logic() -> Vec<ToolConfig> {
    AVAILABLE_TOOLS.clone()
}

// --- Server Functions ---

#[server]
pub async fn get_agents() -> Result<Vec<AgentConfig>, ServerFnError> {
    Ok(list_agents_logic())
}

#[server]
pub async fn create_agent(name: String, model: String, instructions: String) -> Result<(), ServerFnError> {
    create_agent_logic(name, model, instructions);
    Ok(())
}

#[server]
pub async fn update_agent_tools(agent_name: String, tools: Vec<String>) -> Result<(), ServerFnError> {
    update_agent_tools_logic(agent_name, tools);
    Ok(())
}

#[server]
pub async fn get_available_tools() -> Result<Vec<ToolConfig>, ServerFnError> {
    Ok(list_tools_logic())
}

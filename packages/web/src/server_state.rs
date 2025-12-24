#[cfg(feature = "server")]
use std::sync::Mutex;
#[cfg(feature = "server")]
use api::model::AgentConfig;
#[cfg(feature = "server")]
use std::fs;

#[cfg(feature = "server")]
pub static AGENT_CONFIG: Mutex<AgentConfig> = Mutex::new(AgentConfig {
    provider: String::new(),
    model: String::new(),
    api_key: String::new(),
    system_prompt: String::new(),
    extensions: Vec::new(),
});

#[cfg(feature = "server")]
pub fn load_config() {
    if let Ok(data) = fs::read_to_string("config.json") {
        if let Ok(cfg) = serde_json::from_str::<AgentConfig>(&data) {
            if let Ok(mut lock) = AGENT_CONFIG.lock() {
                *lock = cfg;
            }
        }
    }
}

#[cfg(feature = "server")]
pub fn save_config() {
    if let Ok(lock) = AGENT_CONFIG.lock() {
        if let Ok(data) = serde_json::to_string_pretty(&*lock) {
            let _ = fs::write("config.json", data);
        }
    }
}

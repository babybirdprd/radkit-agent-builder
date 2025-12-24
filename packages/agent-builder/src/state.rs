use std::sync::RwLock;
use std::env;

use lazy_static::lazy_static;

#[derive(Debug, Clone)]
pub struct AppSettings {
    pub provider: String,
    pub model: String,
    pub api_key: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            provider: "OpenAI".to_string(),
            model: "gpt-4o".to_string(),
            api_key: env::var("OPENAI_API_KEY").unwrap_or_default(),
        }
    }
}

lazy_static! {
    pub static ref SETTINGS: RwLock<AppSettings> = RwLock::new(AppSettings::default());
}

pub fn get_settings() -> AppSettings {
    SETTINGS.read().unwrap().clone()
}

pub fn update_settings(provider: String, model: String, api_key: String) {
    let mut settings = SETTINGS.write().unwrap();
    settings.provider = provider;
    settings.model = model;
    settings.api_key = api_key;
}

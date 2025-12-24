#[cfg(feature = "server")]
mod bridge {
    use rhai::{Engine, Dynamic, Map, Scope};
    use radkit::tools::{FunctionTool, ToolResult};
    use serde_json::Value;

    pub fn create_dynamic_tool(ext: api::model::Extension) -> FunctionTool {
        let code = ext.rhai_code.clone();
        let name = ext.id.clone();
        let desc = ext.description.clone();

        FunctionTool::new(
            &name,
            &desc,
            move |args, _ctx| {
                let code_inner = code.clone();
                Box::pin(async move {
                    let engine = Engine::new();
                    let mut scope = Scope::new();

                    // Convert Radkit JSON args to Rhai Map
                    let map: Map = serde_json::from_value(Value::Object(args.into_iter().collect()))
                        .unwrap_or_default();
                    scope.push("args", map);

                    match engine.eval_with_scope::<Dynamic>(&mut scope, &code_inner) {
                        Ok(result) => {
                            let val: Value = rhai::serde::from_dynamic(&result).unwrap_or(Value::Null);
                            ToolResult::success(val)
                        },
                        Err(e) => ToolResult::error(format!("Rhai Execution Error: {}", e))
                    }
                })
            }
        )
    }
}

#[cfg(feature = "server")]
pub use bridge::create_dynamic_tool;

use serde::{Deserialize, Serialize};

#[derive(Deserialize, schemars::JsonSchema, Serialize)]
pub struct DeployArgs {
    pub id: String,
    pub ext_type: String, // "tool" or "skill"
    pub description: String,
    pub rhai_code: String,
}

#[cfg(feature = "server")]
/// Deploys a new dynamic extension (tool or skill) to the agent at runtime.
#[radkit::macros::tool(description = "Deploys a new dynamic extension")]
async fn deploy_extension(args: DeployArgs) -> radkit::tools::ToolResult {
    use crate::server_state::{AGENT_CONFIG, save_config};

    let ext = api::model::Extension {
        id: args.id.clone(),
        ext_type: if args.ext_type == "skill" { api::model::ExtensionType::Skill } else { api::model::ExtensionType::Tool },
        description: args.description,
        rhai_code: args.rhai_code,
    };

    if let Ok(mut cfg) = AGENT_CONFIG.lock() {
        cfg.extensions.retain(|e| e.id != args.id); // Hot-reload support
        cfg.extensions.push(ext);
    }

    save_config();

    radkit::tools::ToolResult::success(serde_json::json!({ "status": "deployed", "id": args.id }))
}

// Stub for ScriptedSkillHandler
#[cfg(feature = "server")]
pub struct ScriptedSkillHandler {
    rhai_code: String,
}

#[cfg(feature = "server")]
impl ScriptedSkillHandler {
    pub fn new(rhai_code: String) -> Self {
        Self { rhai_code }
    }
}

// Stub for ProviderFactory
#[cfg(feature = "server")]
pub struct ProviderFactory;

#[cfg(feature = "server")]
impl ProviderFactory {
    // Returning generic Option for now to avoid dependency on unknown radkit type.
    // In real impl, this would return Box<dyn LanguageModelProvider>
    pub fn create_provider(_provider_name: &str, _api_key: &str) -> Option<()> {
        None
    }
}

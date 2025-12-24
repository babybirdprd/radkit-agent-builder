use async_trait::async_trait;
use radkit::agent::{
    Agent, Artifact, OnInputResult, OnRequestResult, RegisteredSkill, SkillHandler, SkillMetadata,
    SkillSlot, LlmFunction,
};
use radkit::errors::AgentResult;
use radkit::models::{Content, Thread};
use radkit::models::providers::OpenAILlm;
use radkit::runtime::context::{ProgressSender, State};
use radkit::runtime::{AgentRuntime, Runtime};
use radkit::macros::LLMOutput;
use serde::{Deserialize, Serialize};
use schemars::JsonSchema;

mod dynamic_agent;
use dynamic_agent::DynamicSkill;

mod state;
use state::get_settings;

// --- Agent Builder Skill ---

struct AgentBuilderSkill;

#[derive(Serialize, Deserialize)]
enum BuilderSlot {
    WaitingForConfirmation,
}

#[derive(Serialize, Deserialize, JsonSchema, LLMOutput)]
struct AgentSpecs {
    name: String,
    description: String,
    instructions: String,
}

#[async_trait]
impl SkillHandler for AgentBuilderSkill {
    async fn on_request(
        &self,
        _state: &mut State,
        progress: &ProgressSender,
        _runtime: &dyn AgentRuntime,
        content: Content,
    ) -> AgentResult<OnRequestResult> {
        let user_text = content.joined_texts().unwrap_or_default();

        progress.send_update("Analyzing agent requirements...").await?;

        // Instantiate LLM using global settings
        let settings = get_settings();
        let llm = OpenAILlm::new(settings.model, settings.api_key);

        // Generate agent specs using LlmFunction
        let prompt = format!(
            "Analyze the following request and generate specifications for an AI agent: '{}'",
            user_text
        );

        let function = LlmFunction::new_with_system_instructions(llm, "You are an expert agent architect.");
        let specs: AgentSpecs = function.run(Thread::from_user(prompt)).await?;

        let artifact = Artifact::from_json("agent_specs.json", &specs)?;

        Ok(OnRequestResult::Completed {
            message: Some(Content::from_text(format!(
                "I've designed an agent named '{}'. Description: {}",
                specs.name, specs.description
            ))),
            artifacts: vec![artifact],
        })
    }
}

impl RegisteredSkill for AgentBuilderSkill {
    fn metadata() -> &'static SkillMetadata {
        &SkillMetadata {
            id: "agent_builder",
            name: "Agent Builder",
            description: "Creates other agents based on user descriptions.",
            tags: &["builder", "meta"],
            examples: &["Create a news summarizer agent", "Build a weather bot"],
            input_modes: &["text/plain"],
            output_modes: &["text/plain", "application/json"],
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // TODO: Make this configurable from UI (providers, models, api keys)
    let llm = OpenAILlm::from_env("gpt-4o")?;

    let agent_def = Agent::builder()
        .with_name("AgentBuilder")
        .with_description("I build other agents.")
        .with_skill(AgentBuilderSkill)
        .build();

    let runtime = Runtime::builder(agent_def, llm)
        .base_url("http://localhost:3001")
        .build();

    println!("Starting AgentBuilder on 0.0.0.0:3001");
    runtime.serve("0.0.0.0:3001").await?;

    Ok(())
}

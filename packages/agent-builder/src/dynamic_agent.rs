use async_trait::async_trait;
use radkit::agent::{
    OnInputResult, OnRequestResult, RegisteredSkill, SkillHandler, SkillMetadata,
    SkillSlot,
};
use radkit::errors::AgentResult;
use radkit::models::{BaseLlm, Content, Thread};
use radkit::models::providers::OpenAILlm;
use radkit::runtime::context::{ProgressSender, State};
use radkit::runtime::AgentRuntime;
use serde::{Deserialize, Serialize};

// A generic skill that can be configured at runtime
#[derive(Clone, Serialize, Deserialize)]
pub struct DynamicSkill {
    pub instructions: String,
    pub model: String,
}

impl DynamicSkill {
    pub fn new(instructions: impl Into<String>, model: impl Into<String>) -> Self {
        Self {
            instructions: instructions.into(),
            model: model.into(),
        }
    }
}

#[async_trait]
impl SkillHandler for DynamicSkill {
    async fn on_request(
        &self,
        _state: &mut State,
        progress: &ProgressSender,
        _runtime: &dyn AgentRuntime,
        content: Content,
    ) -> AgentResult<OnRequestResult> {
        let user_text = content.joined_texts().unwrap_or_default();

        progress.send_update("Processing with dynamic skill...").await?;

        // Instantiate the configured LLM
        // In a real system, we'd use a provider factory or registry
        let llm = OpenAILlm::from_env(&self.model)?;

        // Simple single-turn chat
        let thread = Thread::from_user(user_text)
            .with_system(&self.instructions);

        let response = llm.generate_content(thread, None).await?;

        Ok(OnRequestResult::Completed {
            message: Some(response.into_content()),
            artifacts: vec![],
        })
    }
}

// Since RegisteredSkill requires a static metadata ref, we can't fully register
// dynamic skills in the static registry the same way.
// However, `Agent::builder().with_skill(...)` takes `impl RegisteredSkill`.
// This is a limitation of the current `radkit` trait design for truly dynamic skills
// that are created at runtime with different metadata.
// For now, we will implement a placeholder metadata.

impl RegisteredSkill for DynamicSkill {
    fn metadata() -> &'static SkillMetadata {
        &SkillMetadata {
            id: "dynamic_skill",
            name: "Dynamic Skill",
            description: "A skill configured at runtime.",
            tags: &["dynamic"],
            examples: &[],
            input_modes: &["text/plain"],
            output_modes: &["text/plain"],
        }
    }
}

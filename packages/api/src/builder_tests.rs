#[cfg(test)]
mod tests {

    use crate::builder::{create_agent_logic, list_agents_logic, update_agent_tools_logic};

    #[test]
    fn test_create_and_get_agent() {
        // Create an agent
        create_agent_logic(
            "Test Agent".to_string(),
            "gpt-4".to_string(),
            "Be helpful".to_string()
        );

        // Fetch agents
        let agents = list_agents_logic();

        let found = agents.iter().any(|a| a.name == "Test Agent");
        assert!(found, "Agent should be created");
    }

    #[test]
    fn test_update_tools() {
        create_agent_logic("Tool Agent".to_string(), "gpt-4".to_string(), "sys".to_string());
        update_agent_tools_logic("Tool Agent".to_string(), vec!["web_search".to_string()]);

        let agents = list_agents_logic();
        let agent = agents.iter().find(|a| a.name == "Tool Agent").unwrap();
        assert_eq!(agent.tools, vec!["web_search".to_string()]);
    }
}

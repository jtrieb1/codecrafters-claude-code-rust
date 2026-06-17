use serde_json::{Value, json};
use crate::tools::ToolRegistry;

pub mod message;
pub mod tool_call;
pub mod tool_function;

use message::Message;

pub struct History {
    pub model: String,
    pub messages: Vec<Message>,
    pub tools: ToolRegistry
}

impl History {
    pub fn new() -> Self {
        History {
            model: "anthropic/claude-haiku-4.5".to_string(),
            messages: Vec::new(),
            tools: ToolRegistry::new(),
        }
    }

    pub fn last_message(&self) -> Option<&Message> {
        self.messages.last()
    }

    pub fn should_conclude(&self) -> bool {
        if let Some(last) = self.last_message() {
            if last.role != "assistant" {
                return false;
            }
            return last.tool_calls().is_none() || last.tool_calls().unwrap().is_empty();
        }
        false
    }

    pub fn to_request(&self) -> Value {
        json!({
            "model": self.model,
            "messages": self.messages.iter().map(|m| m.to_json()).collect::<Vec<_>>(),
            "tools": self.tools.json_spec(),
        })
    }

    pub fn add_user_message(&mut self, content: &str) {
        self.messages.push(Message{
            role: "user".to_string(),
            tool_call_id: None,
            content: Some(content.to_string()),
            reasoning: None,
            refusal: None,
            tool_calls: None,
            native_finish_reason: None,
        });
    }

    pub fn add_tool_message(&mut self, tool_call_id: &str, content: &str) {
        self.messages.push(Message{
            role: "tool".to_string(),
            tool_call_id: Some(tool_call_id.to_string()),
            content: Some(content.to_string()),
            reasoning: None,
            refusal: None,
            tool_calls: None,
            native_finish_reason: None,
        });
    }

    pub fn process_response(&mut self, response: Value) -> Result<(), Box<dyn std::error::Error>> {
        let message = Message::from_value(&response)?;
        self.messages.push(message.clone());

        if message.tool_calls().is_some() {
            for tool_call in message.tool_calls().unwrap() {
                let result = self.tools.execute(&tool_call.function.name, &tool_call.function.arguments_as_json()?)?;
                self.add_tool_message(&tool_call.id, &result);
            }
        }

        Ok(())
    }
}
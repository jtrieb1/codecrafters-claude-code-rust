use super::tool_function::ToolFunction;
use serde_json::{Value, json};

#[derive(Debug, Clone)]
pub struct ToolCall {
    pub id: String,
    pub r#type: String,
    pub function: ToolFunction,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolCallError {
    InvalidFunction(String)
}

impl std::fmt::Display for ToolCallError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ToolCallError::InvalidFunction(msg) => write!(f, "Invalid function: {}", msg),
        }
    }
}

impl std::error::Error for ToolCallError {}

impl ToolCall {
    pub fn from_value(value: &Value) -> Result<Self, Box<dyn std::error::Error>> {
        let id = value["id"].as_str().ok_or(ToolCallError::InvalidFunction("Missing id".to_string()))?.to_string();
        let ty = value["type"].as_str().ok_or(ToolCallError::InvalidFunction("Missing type".to_string()))?;
        if ty != "function" {
            return Err(ToolCallError::InvalidFunction(format!("Expected type 'function', got '{}'", ty)).into());
        }
        let function = ToolFunction::from_value(&value["function"])?;

        Ok(ToolCall {
            id,
            r#type: ty.to_string(),
            function
        })
    }

    pub fn to_json(&self) -> Value {
        json!({
            "id": self.id,
            "type": self.r#type,
            "function": self.function.to_json(),
        })
    }
}
use serde_json::{Value, json};

#[derive(Debug, Clone)]
pub struct ToolFunction {
    pub name: String,
    pub arguments: String
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ToolFunctionError {
    InvalidArguments(String),
    UnknownTool(String),
}

impl std::fmt::Display for ToolFunctionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ToolFunctionError::InvalidArguments(msg) => write!(f, "Invalid arguments: {}", msg),
            ToolFunctionError::UnknownTool(name) => write!(f, "Unknown tool: {}", name),
        }
    }
}

impl std::error::Error for ToolFunctionError {}

impl ToolFunction {
    pub fn from_value(value: &Value) -> Result<Self, Box<dyn std::error::Error>> {
        let name = value["name"].as_str().ok_or(ToolFunctionError::UnknownTool("name".to_string()))?.to_string();
        let arguments = value["arguments"].as_str().ok_or(ToolFunctionError::InvalidArguments("arguments".to_string()))?.to_string();

        Ok(ToolFunction {
            name,
            arguments
        })
    }

    pub fn arguments_as_json(&self) -> Result<Value, Box<dyn std::error::Error>> {
        let arguments_json = serde_json::from_str::<Value>(&self.arguments)?;
        Ok(arguments_json)
    }

    pub fn to_json(&self) -> Value {
        json!({
            "name": self.name,
            "arguments": self.arguments,
        })
    }
}
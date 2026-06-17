use serde_json::{Value, json};
use super::tool_call::ToolCall;

#[derive(Debug, Clone)]
pub struct Message {
    pub role: String,
    pub tool_call_id: Option<String>,
    pub content: Option<String>,
    pub reasoning: Option<String>,
    pub refusal: Option<String>,
    pub tool_calls: Option<Vec<ToolCall>>,
    pub native_finish_reason: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MessageError {
    MissingField(String),
}

impl std::fmt::Display for MessageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MessageError::MissingField(field) => write!(f, "Missing field: {}", field),
        }
    }
}

impl std::error::Error for MessageError {}

impl Message {
    pub fn from_value(value: &Value) -> Result<Self, Box<dyn std::error::Error>> {
        let role = value["role"].as_str().ok_or(MessageError::MissingField("role".to_string()))?.to_string();
        let tool_call_id = value["tool_call_id"].as_str().map(|s| s.to_string());
        let content = value["content"].as_str().map(|s| s.to_string());
        let reasoning = value["reasoning"].as_str().map(|s| s.to_string());
        let refusal = value["refusal"].as_str().map(|s| s.to_string());
        let tool_calls = value["tool_calls"].as_array().map(|arr| {
            arr.iter().map(|tc| ToolCall::from_value(tc)).collect()
        });
        let native_finish_reason = value["native_finish_reason"].as_str().map(|s| s.to_string());

        Ok(Message {
            role,
            tool_call_id,
            content,
            reasoning,
            refusal,
            tool_calls: tool_calls.transpose()?,
            native_finish_reason,
        })
    }

    pub fn to_json(&self) -> Value {
        let mut message_json = json!({
            "role": self.role,
            "content": self.content,
            "reasoning": self.reasoning,
            "refusal": self.refusal,
            "native_finish_reason": self.native_finish_reason,
        });
        if let Some(tool_call_id) = &self.tool_call_id {
            message_json["tool_call_id"] = json!(tool_call_id);
        }
        if let Some(tool_calls) = &self.tool_calls {
            message_json["tool_calls"] = json!(tool_calls.iter().map(|tc| tc.to_json()).collect::<Vec<_>>());
        }
        message_json
    }

    pub fn tool_calls(&self) -> Option<&[ToolCall]> {
        self.tool_calls.as_deref()
    }
}
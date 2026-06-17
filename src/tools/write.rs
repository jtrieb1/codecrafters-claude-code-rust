use crate::tools::Tool;
use serde_json::{Value, json};

pub struct WriteTool;

impl Tool for WriteTool {
    fn name(&self) -> &str {
        "write"
    }

    fn description(&self) -> &str {
        "Writes content to a file. Arguments should be a JSON object with 'file_path' and 'content' fields."
    }

    fn json_spec(&self) -> Value {
        json!({
            "type": "function",
            "function": {
                "name": self.name(),
                "description": self.description(),
                "parameters": {
                    "type": "object",
                    "properties": {
                        "file_path": {
                            "type": "string",
                            "description": "The path to the file to write to."
                        },
                        "content": {
                            "type": "string",
                            "description": "The content to write to the file."
                        }
                    },
                    "required": ["file_path", "content"]
                }
            }
        })
    }

    fn execute(&self, arguments: &Value) -> Result<String, Box<dyn std::error::Error>> {
        let path = arguments["file_path"].as_str().ok_or("Missing 'file_path' argument")?;
        let content = arguments["content"].as_str().ok_or("Missing 'content' argument")?;
        std::fs::write(path, content)?;
        Ok(format!("Successfully wrote to {}", path))
    }
}
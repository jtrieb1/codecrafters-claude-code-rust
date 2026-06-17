use super::Tool;
use serde_json::{Value, json};

pub struct ReadTool;

impl Tool for ReadTool {
    fn name(&self) -> &str {
        "read"
    }

    fn description(&self) -> &str {
        "Reads the contents of a file. Arguments should be a JSON object with a 'file_path' field specifying the file path."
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
                            "description": "The path to the file to read."
                        }
                    },
                    "required": ["file_path"]
                }
            }
        })
    }

    fn execute(&self, arguments: &Value) -> Result<String, Box<dyn std::error::Error>> {
        let path = arguments["file_path"].as_str().ok_or("Missing 'file_path' argument")?;
        let contents = std::fs::read_to_string(path)?;
        Ok(contents)
    }
}
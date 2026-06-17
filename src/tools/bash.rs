use crate::tools::Tool;
use serde_json::{Value, json};

pub struct BashTool;

impl Tool for BashTool {
    fn name(&self) -> &str {
        "bash"
    }

    fn description(&self) -> &str {
        "Executes a bash command. Arguments should be a JSON object with a 'command' field specifying the command to execute. Some examples of valid commands include: 'ls -la', 'echo \"Hello, World!\"', 'cat /etc/passwd', etc."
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
                        "command": {
                            "type": "string",
                            "description": "The bash command to execute."
                        }
                    },
                    "required": ["command"]
                }
            }
        })
    }

    fn execute(&self, arguments: &Value) -> Result<String, Box<dyn std::error::Error>> {
        let command = arguments["command"].as_str().ok_or("Missing 'command' argument")?;
        let output = std::process::Command::new("bash")
            .arg("-c")
            .arg(command)
            .output()?;

        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).to_string())
        } else {
            Err(format!("Command failed: {}", String::from_utf8_lossy(&output.stderr)).into())
        }
    }
}
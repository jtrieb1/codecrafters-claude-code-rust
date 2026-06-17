use serde_json::Value;

pub mod bash;
pub mod read;
pub mod write;

pub trait Tool {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn json_spec(&self) -> Value;
    fn execute(&self, arguments: &Value) -> Result<String, Box<dyn std::error::Error>>;
}

pub struct ToolRegistry {
    tools: Vec<Box<dyn Tool>>,
}

impl ToolRegistry {
    pub fn new() -> Self {
        ToolRegistry {
            tools: vec![
                Box::new(read::ReadTool),
                Box::new(write::WriteTool),
                Box::new(bash::BashTool),
            ],
        }
    }

    pub fn json_spec(&self) -> Value {
        Value::Array(self.tools.iter().map(|tool| tool.json_spec()).collect())
    }

    pub fn execute(&self, tool_name: &str, arguments: &Value) -> Result<String, Box<dyn std::error::Error>> {
        for tool in &self.tools {
            if tool.name() == tool_name {
                return tool.execute(arguments);
            }
        }
        Err(format!("Unknown tool: {}", tool_name).into())
    }
}
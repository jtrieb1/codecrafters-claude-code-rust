use async_openai::{Client, config::OpenAIConfig};
use clap::Parser;
use serde_json::{Value, json};
use std::{env, process};

#[derive(Parser)]
#[command(author, version, about)]
struct Args {
    #[arg(short = 'p', long)]
    prompt: String,
}

fn read_file(file_path: &str) -> std::io::Result<String> {
    std::fs::read_to_string(file_path)
}

fn use_tool(name: &str, arguments: &Value) -> Option<String> {
    match name {
        "Read" => {
            // Parse the argument into a JSON object and extract the file_path
            let argument_object = serde_json::from_str::<Value>(arguments.as_str().unwrap_or("{}")).ok()?;
            if let Some(file_path) = argument_object.get("file_path").and_then(|v| v.as_str()) {
                match read_file(file_path) {
                    Ok(content) => Some(content),
                    Err(e) => Some(format!("Error reading file: {}", e)),
                }
            } else {
                Some("Invalid arguments for Read tool".to_string())
            }
        },
        _ => Some(format!("Unknown tool: {}", name)),
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let base_url = env::var("OPENROUTER_BASE_URL")
        .unwrap_or_else(|_| "https://openrouter.ai/api/v1".to_string());

    let api_key = env::var("OPENROUTER_API_KEY").unwrap_or_else(|_| {
        eprintln!("OPENROUTER_API_KEY is not set");
        process::exit(1);
    });

    let config = OpenAIConfig::new()
        .with_api_base(base_url)
        .with_api_key(api_key);

    let client = Client::with_config(config);

    #[allow(unused_variables)]
    let response: Value = client
        .chat()
        .create_byot(json!({
            "messages": [
                {
                    "role": "user",
                    "content": args.prompt
                }
            ],
            "model": "anthropic/claude-haiku-4.5",
            "tools": [
                {
                    "type": "function",
                    "function": {
                        "name": "Read",
                        "description": "Read the content of a file",
                        "parameters": {
                            "type": "object",
                            "properties": {
                                "file_path": {
                                    "type": "string",
                                    "description": "The path to the file to read"
                                }
                            },
                            "required": ["file_path"]
                        }
                    }
                }
            ]
        }))
        .await?;

    if let Some(tool_call) = response["choices"][0]["message"]["tool_calls"].as_array().and_then(|calls| calls.get(0)) {
        let tool_name = tool_call["function"]["name"].as_str().unwrap_or("unknown");
        let arguments = &tool_call["function"]["arguments"];
        if let Some(result) = use_tool(tool_name, arguments) {
            println!("{}", result);
        } else {
            println!("Failed to execute tool [{}] with arguments: {}", tool_name, arguments);
        }
        return Ok(());
    }
    
    if let Some(content) = response["choices"][0]["message"]["content"].as_str() {
        println!("{}", content);

        return Ok(());
    }

    Ok(())
}

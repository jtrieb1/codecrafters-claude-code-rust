use async_openai::{Client, config::OpenAIConfig};
use clap::Parser;
use serde_json::Value;
use std::{env, process};

mod history;
mod tools;

use history::History;

#[derive(Parser)]
#[command(author, version, about)]
struct Args {
    #[arg(short = 'p', long)]
    prompt: String,
}

async fn call_api(history: &History) -> Result<Value, Box<dyn std::error::Error>> {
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

    let request = history.to_request();
    eprintln!("API Request: {}\n", request);

    let response: Value = client
        .chat()
        .create_byot(request)
        .await?;

    Ok(response)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    let mut history = History::new();
    history.add_user_message(&args.prompt);

    loop {
        let response = call_api(&history).await?;
        eprintln!("API Response: {}\n", response);
        history.process_response(response["choices"][0]["message"].clone())?;

        if history.should_conclude() {
            println!("{}", history.last_message().unwrap().content.as_deref().unwrap_or(""));
            break;
        }
    }

    Ok(())
}

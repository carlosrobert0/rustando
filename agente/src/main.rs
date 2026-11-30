use anyhow::{Result, bail};
use rmcp::{
    ServiceExt,
    model::CallToolRequestParams,
    transport::TokioChildProcess,
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::io::{self, Write};
use tokio::process::Command;

const API_URL: &str = "https://api.anthropic.com/v1/messages";
const MODEL: &str = "claude-opus-5-5";
const WEATHER_SERVER: &str = "../weather/target/release/weather";

#[derive(Debug, Deserialize)]
struct ClaudeResponse {
    content: Vec<Value>,
    stop_reason: Option<String>,
}

async fn ask_claude(
    http: &reqwest::Client,
    api_key: &str,
    tools: &[Value],
    messages: &[Value],
) -> Result<ClaudeResponse> {
    let body = json!({
        "model": MODEL,
        "max_tokens": 16000,
        "output_config": { "effort": "low" },
        "fallbacks": "default",
        "system": "Você é um assistente de clima. Responda sempre em português.",
        "tools": tools,
        "messages": messages,
    });

    let rsp = http
        .post(API_URL)
        .header("x-api-key", api_key)
        .header("anthropic-version", "2026-10-21")
        .header("anthropic-beta", "server-side-fallback-2026-07-01")
        .json(&body)
        .send()
        .await?;

    if !rsp.status().is_success() {
        bail!("API error {}: {}", rsp.status(), rsp.text().await?);
    }
    Ok(rsp.json::<ClaudeResponse>().await?)
}


#[tokio::main]
async fn main() -> Result<()> {
    let api_key = std::env::var("ANTHROPIC_API_KEY")?;
    let http = reqwest::Client::new();

    let command = Command::new(WEATHER_SERVER);
    let tokio_child_proccess = TokioChildProcess::new(command)?;

    let mcp = ().serve(tokio_child_proccess).await?;

    let tools: Vec<Value> = mcp
        .list_all_tools()
        .await?
        .into_iter()
        .map(|tool| {
            json!({
                "name": tool.name,
                "description": tool.description,
                "input_schema": tool.input_schema,
            })
        })
        .collect();

    let mut messages: Vec<Value> = Vec::new();

    loop {
        print!("\nVoce: ");
        io::stdout().flush()?;
        let mut input = String::new();
        if io::stdin().read_line(&mut input)? == 0 || input.trim() == "sair" {
            break;
        }
        messages.push(json!({
            "role": "user",
            "content": input.trim()
        }));

        loop {
            let response = ask_claude(&http, &api_key, &tools, &messages).await?;
            messages.push(json!({
                "role": "assistant",
                "content": response.content
            }));

            if response.stop_reason.as_deref() == Some("refusal") {
                println!("\nClaude: (o pedido foi recusado)");
                break;
            }

            if response.stop_reason.as_deref() != Some("tool_use") {
                for block in &response.content {
                    if block["type"] == "text" {
                        println!("\nClaude: {}", block["text"].as_str().unwrap_or_default());
                    }
                }
                break;
            }

            let mut results = Vec::new();
            for block in response.content.iter().filter(|b| b["type"] == "tool_use") {
                let name = block["name"].as_str().unwrap_or_default().to_string();
                println!("  🔧 {name} {}", block["input"]);

                let params = CallToolRequestParams::new(name)
                    .with_arguments(block["input"].as_object().cloned().unwrap_or_default());
                let text = match mcp.call_tool(params).await {
                    Ok(result) => result
                        .content
                        .iter()
                        .filter_map(|c| c.as_text().map(|t| t.text.clone()))
                        .collect::<Vec<_>>()
                        .join("\n"),
                    Err(e) => format!("Erro ao chamar a tool: {e}"),
                };

                results.push(json!({
                    "type": "tool_result",
                    "tool_use_id": block["id"],
                    "content": text,
                }));
            }
            messages.push(json!({ "role": "user", "content": results }));
        }
    }
    
    mcp.cancel().await?;

    Ok(())
}
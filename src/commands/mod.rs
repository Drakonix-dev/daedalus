use std::io::{self, Write};

use serde::{Deserialize, Serialize};

use crate::cli::{RunArgs, ServeArgs};

const URL: &'static str = "http://localhost:8080/v1/chat/completions";

#[derive(Deserialize, Serialize)]
struct Prompt {
    messages: Vec<Message>,
    model: &'static str,
    stream: bool,
}

#[derive(Deserialize, Serialize)]
struct Message {
    content: String,
    role: Role,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum Role {
    User,
}

#[derive(Deserialize)]
struct Chunk {
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    #[serde(default)]
    delta: Delta,
    finish_reason: Option<String>,
}

#[derive(Default, Deserialize)]
struct Delta {
    content: Option<String>,
}

pub(crate) async fn run(args: RunArgs) {
    let prompt = Prompt {
        messages: vec![Message {
            content: args.prompt,
            role: Role::User,
        }],
        model: "local",
        stream: true,
    };

    let client = reqwest::Client::new();
    let result = client.post(URL).json(&prompt).send().await;
    let Ok(mut res) = result else {
        println!("err: {:?}", result.err());
        return;
    };

    if !res.status().is_success() {
        let status = res.status();
        let body = res.text().await.unwrap_or_default();
        eprintln!("{status}: {body}");
        return;
    }

    let mut buf: Vec<u8> = Vec::new();
    'stream: loop {
        let bytes = match res.chunk().await {
            Ok(Some(bytes)) => bytes,
            Ok(None) => break,
            Err(err) => {
                eprintln!("\nstream failed: {err}");
                break;
            }
        };
        buf.extend_from_slice(&bytes);

        while let Some(end) = buf.iter().position(|byte| *byte == b'\n') {
            let line = buf.drain(..=end).collect::<Vec<u8>>();
            let line = String::from_utf8_lossy(&line);

            let Some(data) = line.trim().strip_prefix("data:") else {
                continue;
            };
            let data = data.trim();
            if data == "[DONE]" {
                break 'stream;
            }

            let Ok(chunk) = serde_json::from_str::<Chunk>(data) else {
                eprintln!("\nbad frame: {data}");
                continue;
            };
            let Some(choice) = chunk.choices.first() else {
                continue;
            };

            if let Some(content) = &choice.delta.content {
                print!("{content}");
                let _ = io::stdout().flush();
            }
            if choice.finish_reason.is_some() {
                break 'stream;
            }
        }
    }

    println!();
}

pub(crate) fn serve(args: ServeArgs) {
    println!("args: {:?}", args)
}

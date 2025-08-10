use std::io::{self, Write};

mod ai_chat;

use ai_chat::AIClient;
use ai_chat::Message;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("AI Chat Client");
    println!("=======================");
    let api_key = std::env::var("API_KEY").unwrap_or_else(|_| {
        print!("Enter your api key:");
        io::stdout().flush().unwrap();
        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        input.trim().to_string()
    });
    let model = std::env::var("MODEL").unwrap_or_else(|_| "gemini-1.5-flash".to_string());
    let client = AIClient::new(api_key, model);
    let mut conversation: Vec<Message> = Vec::new();

    loop {
        print!("> ");
        io::stdout().flush()?;
        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        let input = input.trim();

        if input.eq_ignore_ascii_case("quit") || input.eq_ignore_ascii_case("exit") {
            println!("goodbye!");
            break;
        }
        if input.eq_ignore_ascii_case("clear") {
            conversation.clear();
            println!("Conversation history cleared");
            continue;
        }

        if input.is_empty() {
            continue;
        }

        conversation.push(Message {
            role: "user".to_string(),
            content: input.to_string(),
        });

        print!("AI:");
        io::stdout().flush();

        match client.send_message(&conversation).await {
            Ok(response) => {
                println!("{}", response);

                conversation.push(Message {
                    content: response,
                    role: "model".to_string(),
                });
            }
            Err(e) => {
                println!("Error: {}", e);
                conversation.pop();
            }
        }
    }

    Ok(())
}

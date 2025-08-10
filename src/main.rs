use std::io::{self, Write};

mod ai_chat;
use ai_chat::{AIClient, ChatResponse, Message};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("AI Chat Client");
    println!("=======================");
}

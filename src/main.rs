use std::io::{self, Write};

mod ai_chat;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("AI Chat Client");
    println!("=======================");
    Ok(())
}

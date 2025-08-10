use reqwest;
use serde::{Deserialize, Serialize};

#[derive(Serialize)]
pub struct GenerateContentRequest {
    pub contents: Vec<Content>,
    // #[serde(rename = "systemInstruction")]
    // pub system_instruction: Content,
    #[serde(rename = "generationConfig")]
    pub generation_config: GenerationConfig,
}

#[derive(Serialize, Deserialize)]
pub struct Content {
    parts: Vec<Part>,
    role: String,
}

#[derive(Serialize, Deserialize)]
pub struct Part {
    pub text: String,
}

#[derive(Deserialize)]
pub struct GenerateContentResponse {
    pub candidates: Vec<Candidate>,
}

#[derive(Deserialize)]
pub struct Candidate {
    pub content: Content,
    #[serde(rename = "finishReason")]
    pub finish_reason: Option<FinishReason>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FinishReason {
    FinishReasonUnspecified,
    Stop,
    MaxTokens,
    Safety,
    Recitations,
    Language,
    Other,
    Blocklist,
    ProhibitedContent,
    Spii,
    MalformedFunctionCall,
    ImageSafety,
    UnexpectedToolCall,
}

pub struct Message {
    pub role: String,
    pub content: String,
}

#[derive(Serialize)]
pub struct GenerationConfig {
    #[serde(rename = "maxOutputTokens")]
    max_output_tokens: u32,
    temperature: f32,
    #[serde(rename = "topP")]
    top_p: f32,
    #[serde(rename = "topK")]
    top_k: u32,
}
pub struct AIClient {
    client: reqwest::Client,
    api_key: String,
    model: String,
}

pub struct ApiError {}
impl AIClient {
    pub fn new(api_key: String, model: String) -> Self {
        let client = reqwest::Client::new();

        Self {
            client,
            api_key,
            model,
        }
    }

    fn convert_to_contents(&self, messages: &[Message]) -> Vec<Content> {
        messages
            .iter()
            .map(|msg| Content {
                parts: vec![Part {
                    text: msg.content.clone(),
                }],
                role: msg.role.clone(),
            })
            .collect()
    }

    pub async fn send_message(
        &self,
        messages: &[Message],
    ) -> Result<String, Box<dyn std::error::Error>> {
        let contents = self.convert_to_contents(messages);

        let request_body = GenerateContentRequest {
            contents,
            generation_config: GenerationConfig {
                max_output_tokens: 10000,
                temperature: 0.7,
                top_p: 0.95,
                top_k: 40,
            },
        };

        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent",
            self.model
        );

        let response = self
            .client
            .post(&url)
            .header("Content-Type", "application/json")
            .header("x-goog-api-key", &self.api_key)
            .json(&request_body)
            .send()
            .await?;

        if response.status().is_success() {
            let generate_content_response: GenerateContentResponse = response.json().await?;
            if let Some(candidate) = generate_content_response.candidates.first() {
                let response_vec: Vec<String> = candidate
                    .content
                    .parts
                    .iter()
                    .map(|part| part.text.clone())
                    .collect();
                Ok(response_vec.join("\n").to_owned())
            } else {
                Err("Ai failed to respond".into())
            }
        } else {
            let error_text = response.text().await?;

            //try deserializing the error to ApiError
            //todo

            // if let Ok(api_error) = unimplemented!() {
            //     unimplemented!();
            // } else {
            Err(format!("Api Error: {}", error_text).into())
            // }
        }
    }
}

use sherpa_onnx::{OfflineTts, OfflineTtsConfig, GenerationConfig};
use std::sync::Arc;

fn load_voice() -> OfflineTts {
    let mut config = OfflineTtsConfig::default();

    config.model.vits.model = Some("../models/vits-piper-en_GB-alba-medium/en_GB-alba-medium.onnx".to_string());
    config.model.vits.tokens = Some("../models/vits-piper-en_GB-alba-medium/tokens.txt".to_string());
    config.model.vits.data_dir = Some("../models/vits-piper-en_GB-alba-medium/espeak-ng-data".to_string());

    return OfflineTts::create(&config).expect("could not loade voice");
}

async fn web_search(query: &str) -> Result<String, String> {
    println!("{}", query);

    let api_key = std::env::var("TAVILY_API").map_err(|e| e.to_string())?;

    let body = serde_json::json!({
        "query": query,
        "max_results": 3,
    });

    let response = reqwest::Client::new()
        .post("https://api.tavily.com/search")
        .bearer_auth(api_key)
        .json(&body)
        .send()
        .await
        .map_err(|e| e.to_string())?;

    let data: serde_json::Value = response.json().await.map_err(|e| e.to_string())?;

    println!("{:#?}", data);

    let results = data["results"].as_array().cloned().unwrap_or_default();

    let mut text = String::new();

    for item in results {
        let title = item["title"].as_str().unwrap_or("");
        let url = item["url"].as_str().unwrap_or("");
        let content = item["content"].as_str().unwrap_or("");

        text.push_str(&format!("Title: {}\nURL: {}\nContent: {}\n", title, url, content));
    }

    Ok(text)
    // return "it is 1000 degrees in poperinge and it is pouring apple juice".to_string();
}

async fn call_model(messages: &Vec<serde_json::Value>) -> Result<serde_json::Value, String> {
    let interaction = serde_json::json!({
        "model": "malis-4b",
        "messages": messages,
        "stream": false,
        "think": false,
        "tools": [{
            "type": "function",
            "function": {
                "name": "web_search",
                "description": "Search the internet for current information, such as news, weather or prices. Use this whenever the answer could have changed recently.",
                "parameters": {
                    "type": "object",
                    "required": ["query"],
                    "properties": {
                        "query": {
                            "type": "string",
                            "description": "search term",
                        },
                    },
                },
            }
        }],
    });

    let response = reqwest::Client::new()
        .post("http://localhost:11434/api/chat")
        .json(&interaction)
        .send()
        .await
        .map_err(|e| e.to_string())?;

    let data: serde_json::Value = response.json().await.map_err(|e| e.to_string())?;

    println!("{:#?}", data);

    return Ok(data);
}

#[tauri::command]
async fn ask_malis(message: String, tts: tauri::State<'_, Arc<OfflineTts>>) -> Result<String, String> {
    println!("processing");

    let mut messages = vec![
        serde_json::json!({"role": "user", "content": message})
    ];

    let mut return_message = String::from("No answer");

    for _ in 0..5 {
        let data = call_model(&messages).await?;

        let reply = data["message"].clone();

        let calls = reply["tool_calls"].as_array().cloned().unwrap_or_default();

        if calls.is_empty() {
            return_message = reply["content"].as_str().unwrap_or("No answer").to_string();
            break;
        } else {
            messages.push(reply);

            for call in calls {
                let call_name = call["function"]["name"].as_str().unwrap_or("");
                let call_query = call["function"]["arguments"]["query"].as_str().unwrap_or("");

                let result = match call_name {
                    "web_search" => web_search(call_query).await.unwrap_or_else(|e| format!("Search failed: {}", e)),
                    _ => "Unknown tool".to_string(),
                };

                messages.push(serde_json::json!({
                    "role": "tool",
                    "tool_name": call_name,
                    "content": result,
                }));
            }
        }
    }

    let return_message_copy = return_message.clone();
    let tts_copy = tts.inner().clone();

    speak_text(return_message_copy, tts_copy);

    Ok(return_message)
}

fn speak_text (text: String, tts: Arc<OfflineTts>) {
    let audio = tts.generate_with_config(&text, &GenerationConfig::default(), None::<fn(&[f32], f32) -> bool>).expect("could not make audio");

    println!("saved: {}", audio.save("../test.wav"));

    let speaker = rodio::DeviceSinkBuilder::open_default_sink().expect("there is no speaker");
    let file = std::io::BufReader::new(std::fs::File::open("../test.wav").expect("no audio file found"));

    let player = rodio::play(speaker.mixer(), file).expect("didnt say a word");

    player.sleep_until_end();
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    dotenvy::dotenv().ok();
    let tts = Arc::new(load_voice());
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(tts)
        .invoke_handler(tauri::generate_handler![ask_malis])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

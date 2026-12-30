// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[tauri::command]
async fn ask_malis(message: String) -> Result<String, String> {
    println!("i was invoked");

    let interaction = serde_json::json!({
        "model": "qwen3.5:4b",
        "messages": [{"role": "user", "content": message}],
        "stream": false,
        "think": false
    });

    let response = reqwest::Client::new()
        .post("http://localhost:11434/api/chat")
        .json(&interaction)
        .send()
        .await
        .map_err(|e| e.to_string())?;

    let data: serde_json::Value = response.json().await.map_err(|e| e.to_string())?;

    println!("{:#?}", data);

    let return_message = data["message"]["content"].as_str().unwrap_or("No answer").to_string();

    Ok(return_message)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet, ask_malis])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

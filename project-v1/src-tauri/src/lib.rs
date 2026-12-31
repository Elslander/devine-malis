use sherpa_onnx::{OfflineTts, OfflineTtsConfig, GenerationConfig};
use std::sync::Arc;

fn load_voice() -> OfflineTts {
    let mut config = OfflineTtsConfig::default();

    config.model.vits.model = Some("../models/vits-piper-en_GB-alba-medium/en_GB-alba-medium.onnx".to_string());
    config.model.vits.tokens = Some("../models/vits-piper-en_GB-alba-medium/tokens.txt".to_string());
    config.model.vits.data_dir = Some("../models/vits-piper-en_GB-alba-medium/espeak-ng-data".to_string());

    return OfflineTts::create(&config).expect("could not loade voice");
}

#[tauri::command]
async fn ask_malis(message: String, tts: tauri::State<'_, Arc<OfflineTts>>) -> Result<String, String> {
    println!("i was invoked");

    let interaction = serde_json::json!({
        "model": "malis-9b",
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
    let tts = Arc::new(load_voice());
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(tts)
        .invoke_handler(tauri::generate_handler![ask_malis])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

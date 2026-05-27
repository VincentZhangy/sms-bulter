mod db;

use db::{Db, SmsMessage as DbMessage};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::Manager;

struct AppState {
    db: Mutex<Db>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessedMessage {
    pub sender: String,
    pub body: String,
    pub category: Option<String>,
    pub extracted_code: Option<String>,
}

#[tauri::command]
fn process_sms(
    state: tauri::State<'_, AppState>,
    sender: String,
    body: String,
) -> Result<ProcessedMessage, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let rules = db.get_enabled_rules().map_err(|e| e.to_string())?;

    let mut category = None;
    let mut extracted_code = None;

    for rule in &rules {
        if db::matches_rule(&sender, &body, rule) {
            category = Some(rule.category.clone());
            if let Some(regex_str) = &rule.extract_regex {
                let re = regex::Regex::new(regex_str).map_err(|e| e.to_string())?;
                if let Some(caps) = re.captures(&body) {
                    extracted_code = caps.get(0).map(|m| m.as_str().to_string());
                }
            }
            break;
        }
    }

    // Default category if no rule matched
    if category.is_none() {
        category = Some("其他".to_string());
    }

    let msg = DbMessage {
        id: None,
        sender: sender.clone(),
        body: body.clone(),
        category: category.clone(),
        extracted_code: extracted_code.clone(),
        received_at: chrono::Utc::now().timestamp(),
        is_read: false,
    };

    db.save_message(&msg).map_err(|e| e.to_string())?;

    Ok(ProcessedMessage {
        sender,
        body,
        category,
        extracted_code,
    })
}

#[tauri::command]
fn get_messages(state: tauri::State<'_, AppState>, limit: usize) -> Result<Vec<DbMessage>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_messages(limit).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_rules(state: tauri::State<'_, AppState>) -> Result<Vec<db::Rule>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_rules().map_err(|e| e.to_string())
}

#[tauri::command]
fn save_rule(state: tauri::State<'_, AppState>, rule: db::Rule) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.save_rule(&rule).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_rule(state: tauri::State<'_, AppState>, id: i64) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_rule(id).map_err(|e| e.to_string())
}

#[tauri::command]
fn open_notification_listener_settings(app: tauri::AppHandle) -> Result<(), String> {
    #[cfg(target_os = "android")]
    {
        use tauri::android::TauriActivity;
        // Open Android notification listener settings
        // This would be implemented in the Android plugin
        log::info!("Opening notification listener settings");
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = app;
        log::info!("Notification listener settings only available on Android");
    }
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }

            let db_path = app
                .path()
                .app_data_dir()
                .expect("failed to get app data dir")
                .join("sms-butler.db");

            std::fs::create_dir_all(db_path.parent().unwrap()).ok();

            let db = Db::new(db_path.to_str().unwrap()).expect("failed to open database");
            app.manage(AppState {
                db: Mutex::new(db),
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            process_sms,
            get_messages,
            get_rules,
            save_rule,
            delete_rule,
            open_notification_listener_settings,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

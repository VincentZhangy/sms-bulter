mod db;

use db::{Db, Message as DbMessage};
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::{Emitter, Manager};

struct AppState {
    db: Mutex<Db>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProcessedMessage {
    pub sender: String,
    pub body: String,
    pub message_type: Option<String>,
    pub extracted_code: Option<String>,
}

#[tauri::command]
fn process_message(
    state: tauri::State<'_, AppState>,
    sender: String,
    body: String,
    source: Option<String>,
    app_package: Option<String>,
    app_name: Option<String>,
) -> Result<ProcessedMessage, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let rules = db.get_enabled_rules().map_err(|e| e.to_string())?;

    let mut message_type: Option<String> = None;
    let mut extracted_code = None;

    for rule in &rules {
        if db::matches_rule(&sender, &body, rule) {
            message_type = Some(rule.name.clone());
            break;
        }
    }

    if message_type.is_none() {
        message_type = Some("其他".to_string());
    }

    let msg = DbMessage {
        id: None,
        sender: sender.clone(),
        body: body.clone(),
        message_type,
        source: source.unwrap_or_else(|| "sms".to_string()),
        app_package,
        app_name,
        extracted_code,
        received_at: chrono::Utc::now().timestamp(),
        is_read: false,
    };

    db.save_message(&msg).map_err(|e| e.to_string())?;

    Ok(ProcessedMessage {
        sender,
        body,
        message_type: msg.message_type,
        extracted_code: msg.extracted_code,
    })
}

#[tauri::command]
fn get_messages(state: tauri::State<'_, AppState>, limit: usize) -> Result<Vec<DbMessage>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_messages(limit).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_messages_by_type(
    state: tauri::State<'_, AppState>,
    message_type: String,
    limit: usize,
) -> Result<Vec<DbMessage>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_messages_by_type(&message_type, limit).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_message_type_counts_today(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<(String, i64)>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_message_type_counts_today().map_err(|e| e.to_string())
}

#[tauri::command]
fn get_all_message_types(
    state: tauri::State<'_, AppState>,
) -> Result<Vec<String>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_all_message_types().map_err(|e| e.to_string())
}

#[tauri::command]
fn get_rules(state: tauri::State<'_, AppState>) -> Result<Vec<db::Rule>, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.get_rules().map_err(|e| e.to_string())
}

#[tauri::command]
fn save_rule(state: tauri::State<'_, AppState>, rule: db::Rule) -> Result<i64, String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.save_rule(&rule).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_rule(state: tauri::State<'_, AppState>, id: i64) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    db.delete_rule(id).map_err(|e| e.to_string())
}

#[tauri::command]
fn init_default_rules(state: tauri::State<'_, AppState>) -> Result<(), String> {
    let db = state.db.lock().map_err(|e| e.to_string())?;
    let count = db.get_rule_count().map_err(|e| e.to_string())?;
    if count == 0 {
        db.insert_default_rules().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn open_notification_listener_settings(app: tauri::AppHandle) -> Result<(), String> {
    #[cfg(target_os = "android")]
    {
        use tauri::android::TauriActivity;
        log::info!("Opening notification listener settings");
    }
    #[cfg(not(target_os = "android"))]
    {
        let _ = app;
        log::info!("Notification listener settings only available on Android");
    }
    Ok(())
}

/// Test command: simulate a notification on desktop for testing
#[tauri::command]
fn test_notification(
    app: tauri::AppHandle,
    sender: String,
    body: String,
) -> Result<ProcessedMessage, String> {
    // Emit the same event that Android notification listener would emit
    app.emit("new-message-notification", &serde_json::json!({
        "sender": sender,
        "body": body,
        "source": "test",
    }))
    .map_err(|e| e.to_string())?;

    // Also process and save it
    let state = app.state::<AppState>();
    process_message(state, sender, body, Some("test".to_string()), None, None)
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

            // Initialize default rules if none exist
            let count = db.get_rule_count().unwrap_or(0);
            if count == 0 {
                if let Err(e) = db.insert_default_rules() {
                    log::warn!("Failed to insert default rules: {}", e);
                }
            }

            app.manage(AppState {
                db: Mutex::new(db),
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            process_message,
            get_messages,
            get_messages_by_type,
            get_message_type_counts_today,
            get_all_message_types,
            get_rules,
            save_rule,
            delete_rule,
            init_default_rules,
            open_notification_listener_settings,
            test_notification,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

mod database;

use tauri::Manager;

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            // Initialize the database when the app starts
            let app_handle = app.handle().clone();
            
            tauri::async_runtime::spawn(async move {
                match database::init_database(&app_handle).await {
                    Ok(pool) => {
                        // Store the database pool in the app state
                        app_handle.manage(pool);
                        println!("Database setup completed successfully!");
                    }
                    Err(e) => {
                        eprintln!("Failed to initialize database: {}", e);
                    }
                }
            });
            
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            greet,
            database::get_db_info,
            database::get_inventory_items,
            database::add_inventory_item,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

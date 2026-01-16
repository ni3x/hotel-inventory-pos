use sqlx::{sqlite::SqlitePool, Row};
use std::path::PathBuf;
use tauri::{AppHandle, Manager};


/// Get the path to the database file in the AppData directory
pub fn get_db_path(app_handle: &AppHandle) -> Result<PathBuf, String> {
    let app_data_dir = app_handle
        .path()
        .app_data_dir()
        .map_err(|e| format!("Failed to get app data directory: {}", e))?;
    
    // Create the directory if it doesn't exist
    std::fs::create_dir_all(&app_data_dir)
        .map_err(|e| format!("Failed to create app data directory: {}", e))?;
    
    let db_path = app_data_dir.join("inventory.db");
    Ok(db_path)
}

/// Initialize the database and create tables if they don't exist
pub async fn init_database(app_handle: &AppHandle) -> Result<SqlitePool, String> {
    let db_path = get_db_path(app_handle)?;
    // Add ?mode=rwc to create the database file if it doesn't exist
    let db_url = format!("sqlite:{}?mode=rwc", db_path.to_string_lossy());
    
    println!("Initializing database at: {}", db_path.display());
    
    // Create the database connection pool
    let pool = SqlitePool::connect(&db_url)
        .await
        .map_err(|e| format!("Failed to connect to database: {}", e))?;
    
    // Create tables
    create_tables(&pool).await?;
    
    println!("Database initialized successfully!");
    
    Ok(pool)
}

/// Create all necessary tables
async fn create_tables(pool: &SqlitePool) -> Result<(), String> {
    // Example: Create an inventory table
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS inventory (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            description TEXT,
            quantity INTEGER NOT NULL DEFAULT 0,
            price REAL NOT NULL DEFAULT 0.0,
            category TEXT,
            created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
            updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
        )
        "#,
    )
    .execute(pool)
    .await
    .map_err(|e| format!("Failed to create inventory table: {}", e))?;
    
    // Example: Create a categories table
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS categories (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL UNIQUE,
            description TEXT,
            created_at DATETIME DEFAULT CURRENT_TIMESTAMP
        )
        "#,
    )
    .execute(pool)
    .await
    .map_err(|e| format!("Failed to create categories table: {}", e))?;
    
    // Example: Create a transactions table
    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS transactions (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            inventory_id INTEGER NOT NULL,
            quantity INTEGER NOT NULL,
            transaction_type TEXT NOT NULL,
            notes TEXT,
            created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
            FOREIGN KEY (inventory_id) REFERENCES inventory(id)
        )
        "#,
    )
    .execute(pool)
    .await
    .map_err(|e| format!("Failed to create transactions table: {}", e))?;
    
    println!("All tables created successfully!");
    
    Ok(())
}

/// Tauri command to check database status
#[tauri::command]
pub async fn get_db_info(app_handle: AppHandle) -> Result<String, String> {
    let db_path = get_db_path(&app_handle)?;
    let metadata = std::fs::metadata(&db_path)
        .map_err(|e| format!("Failed to get database metadata: {}", e))?;
    
    Ok(format!(
        "Database location: {}\nSize: {} bytes",
        db_path.display(),
        metadata.len()
    ))
}

/// Tauri command to get all inventory items
#[tauri::command]
pub async fn get_inventory_items(
    pool: tauri::State<'_, SqlitePool>,
) -> Result<Vec<serde_json::Value>, String> {
    let rows = sqlx::query("SELECT * FROM inventory ORDER BY name")
        .fetch_all(pool.inner())
        .await
        .map_err(|e| format!("Failed to fetch inventory: {}", e))?;
    
    let items: Vec<serde_json::Value> = rows
        .iter()
        .map(|row| {
            serde_json::json!({
                "id": row.get::<i64, _>("id"),
                "name": row.get::<String, _>("name"),
                "description": row.get::<Option<String>, _>("description"),
                "quantity": row.get::<i64, _>("quantity"),
                "price": row.get::<f64, _>("price"),
                "category": row.get::<Option<String>, _>("category"),
                "created_at": row.get::<String, _>("created_at"),
                "updated_at": row.get::<String, _>("updated_at"),
            })
        })
        .collect();
    
    Ok(items)
}

/// Tauri command to add an inventory item
#[tauri::command]
pub async fn add_inventory_item(
    pool: tauri::State<'_, SqlitePool>,
    name: String,
    description: Option<String>,
    quantity: i64,
    price: f64,
    category: Option<String>,
) -> Result<i64, String> {
    let result = sqlx::query(
        r#"
        INSERT INTO inventory (name, description, quantity, price, category)
        VALUES (?, ?, ?, ?, ?)
        "#,
    )
    .bind(&name)
    .bind(&description)
    .bind(quantity)
    .bind(price)
    .bind(&category)
    .execute(pool.inner())
    .await
    .map_err(|e| format!("Failed to add inventory item: {}", e))?;
    
    Ok(result.last_insert_rowid())
}

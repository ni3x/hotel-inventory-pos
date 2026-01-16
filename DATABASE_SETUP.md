# SQLite Database Setup - Hotel Inventory POS

## Overview
Your Tauri application now has a fully functional SQLite database that initializes automatically when the app launches.

## Database Location
The database file `inventory.db` is stored in the AppData directory:
- **Windows**: `C:\Users\{username}\AppData\Roaming\ni3x.hotel.pos\inventory.db`

## Database Schema

### 1. Inventory Table
Stores all inventory items for the hotel.

```sql
CREATE TABLE inventory (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    description TEXT,
    quantity INTEGER NOT NULL DEFAULT 0,
    price REAL NOT NULL DEFAULT 0.0,
    category TEXT,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
)
```

### 2. Categories Table
Stores product categories.

```sql
CREATE TABLE categories (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL UNIQUE,
    description TEXT,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP
)
```

### 3. Transactions Table
Tracks inventory transactions (additions, removals, transfers).

```sql
CREATE TABLE transactions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    inventory_id INTEGER NOT NULL,
    quantity INTEGER NOT NULL,
    transaction_type TEXT NOT NULL,
    notes TEXT,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (inventory_id) REFERENCES inventory(id)
)
```

## Rust API (Backend)

### Files Created
- `src-tauri/src/database.rs` - Database module with all database operations
- `src-tauri/src/lib.rs` - Updated to initialize database on app launch

### Available Rust Commands

#### 1. `get_db_info()`
Returns database location and size information.

```rust
#[tauri::command]
pub async fn get_db_info(app_handle: AppHandle) -> Result<String, String>
```

#### 2. `get_inventory_items()`
Fetches all inventory items from the database.

```rust
#[tauri::command]
pub async fn get_inventory_items(
    pool: tauri::State<'_, SqlitePool>,
) -> Result<Vec<serde_json::Value>, String>
```

#### 3. `add_inventory_item()`
Adds a new inventory item to the database.

```rust
#[tauri::command]
pub async fn add_inventory_item(
    pool: tauri::State<'_, SqlitePool>,
    name: String,
    description: Option<String>,
    quantity: i64,
    price: f64,
    category: Option<String>,
) -> Result<i64, String>
```

## TypeScript API (Frontend)

### Files Created
- `src/lib/database.ts` - TypeScript wrappers for Rust commands
- `src/components/DatabaseTest.tsx` - React component to test database

### Usage in React Components

```typescript
import { getInventoryItems, addInventoryItem } from "@/lib/database";

// Get all items
const items = await getInventoryItems();

// Add a new item
const newItemId = await addInventoryItem({
  name: "Towel",
  description: "White bath towel",
  quantity: 50,
  price: 15.99,
  category: "Linens"
});
```

### Type Definitions

```typescript
interface InventoryItem {
  id: number;
  name: string;
  description: string | null;
  quantity: number;
  price: number;
  category: string | null;
  created_at: string;
  updated_at: string;
}

interface NewInventoryItem {
  name: string;
  description?: string;
  quantity: number;
  price: number;
  category?: string;
}
```

## Testing the Database

1. **Run the development server:**
   ```bash
   npm run tauri dev
   ```

2. **The app will automatically:**
   - Create the AppData directory if it doesn't exist
   - Create the `inventory.db` file
   - Initialize all tables
   - Display the database test interface

3. **Use the test interface to:**
   - View database location and size
   - Add sample inventory items
   - View all items in a table

## Adding More Database Operations

To add more database functionality, follow these steps:

### 1. Add Rust Command (in `database.rs`)

```rust
#[tauri::command]
pub async fn update_inventory_item(
    pool: tauri::State<'_, SqlitePool>,
    id: i64,
    quantity: i64,
) -> Result<(), String> {
    sqlx::query("UPDATE inventory SET quantity = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ?")
        .bind(quantity)
        .bind(id)
        .execute(pool.inner())
        .await
        .map_err(|e| format!("Failed to update item: {}", e))?;
    
    Ok(())
}
```

### 2. Register Command (in `lib.rs`)

```rust
.invoke_handler(tauri::generate_handler![
    greet,
    database::get_db_info,
    database::get_inventory_items,
    database::add_inventory_item,
    database::update_inventory_item,  // Add here
])
```

### 3. Add TypeScript Wrapper (in `database.ts`)

```typescript
export async function updateInventoryItem(
  id: number,
  quantity: number
): Promise<void> {
  await invoke("update_inventory_item", { id, quantity });
}
```

### 4. Use in React Component

```typescript
import { updateInventoryItem } from "@/lib/database";

await updateInventoryItem(1, 100);
```

## Database Migrations

For schema changes in production:
1. Add version tracking table
2. Implement migration scripts
3. Run migrations on app startup

Example migration tracking:
```sql
CREATE TABLE IF NOT EXISTS schema_version (
    version INTEGER PRIMARY KEY,
    applied_at DATETIME DEFAULT CURRENT_TIMESTAMP
)
```

## Best Practices

1. **Always use parameterized queries** to prevent SQL injection
2. **Handle errors gracefully** with proper error messages
3. **Use transactions** for multi-step database operations
4. **Add indexes** on frequently queried columns
5. **Backup database** before major migrations

## Troubleshooting

### Database file not found
- Check that the app has write permissions to AppData
- Verify the path using the `get_db_info()` command

### Connection errors
- Ensure SQLx features include `sqlite`
- Check that `mode=rwc` is in the connection string

### Query errors
- Verify table names and column names match schema
- Check data types are compatible
- Review SQL syntax

## Next Steps

1. Add more CRUD operations (Update, Delete)
2. Implement data validation on the frontend
3. Add search and filtering capabilities
4. Implement pagination for large datasets
5. Add database backup/restore functionality
6. Create proper data models and validation
7. Add user authentication and authorization

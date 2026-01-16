import { invoke } from "@tauri-apps/api/core";

export interface InventoryItem {
    id: number;
    name: string;
    description: string | null;
    quantity: number;
    price: number;
    category: string | null;
    created_at: string;
    updated_at: string;
}

export interface NewInventoryItem {
    name: string;
    description?: string;
    quantity: number;
    price: number;
    category?: string;
}

/**
 * Get database information (location and size)
 */
export async function getDbInfo(): Promise<string> {
    return await invoke<string>("get_db_info");
}

/**
 * Get all inventory items from the database
 */
export async function getInventoryItems(): Promise<InventoryItem[]> {
    return await invoke<InventoryItem[]>("get_inventory_items");
}

/**
 * Add a new inventory item to the database
 * @returns The ID of the newly created item
 */
export async function addInventoryItem(item: NewInventoryItem): Promise<number> {
    return await invoke<number>("add_inventory_item", {
        name: item.name,
        description: item.description || null,
        quantity: item.quantity,
        price: item.price,
        category: item.category || null,
    });
}

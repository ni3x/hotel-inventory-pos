import { useEffect, useState } from "react";
import { getDbInfo, getInventoryItems, addInventoryItem, type InventoryItem } from "@/lib/database";
import { Button } from "@/components/ui/button";

export function DatabaseTest() {
    const [dbInfo, setDbInfo] = useState<string>("");
    const [items, setItems] = useState<InventoryItem[]>([]);
    const [loading, setLoading] = useState(false);
    const [error, setError] = useState<string | null>(null);

    useEffect(() => {
        loadDbInfo();
        loadItems();
    }, []);

    const loadDbInfo = async () => {
        try {
            const info = await getDbInfo();
            setDbInfo(info);
        } catch (err) {
            console.error("Failed to load database info:", err);
            setError(String(err));
        }
    };

    const loadItems = async () => {
        setLoading(true);
        setError(null);
        try {
            const data = await getInventoryItems();
            setItems(data);
        } catch (err) {
            console.error("Failed to load inventory items:", err);
            setError(String(err));
        } finally {
            setLoading(false);
        }
    };

    const handleAddSampleItem = async () => {
        setLoading(true);
        setError(null);
        try {
            await addInventoryItem({
                name: `Sample Item ${Date.now()}`,
                description: "This is a test item",
                quantity: Math.floor(Math.random() * 100),
                price: Math.random() * 100,
                category: "Test",
            });
            await loadItems();
        } catch (err) {
            console.error("Failed to add item:", err);
            setError(String(err));
        } finally {
            setLoading(false);
        }
    };

    return (
        <div className="p-6 max-w-4xl mx-auto space-y-6">
            <div className="space-y-2">
                <h1 className="text-3xl font-bold">Database Test</h1>
                <p className="text-muted-foreground">Testing SQLite database functionality</p>
            </div>

            {/* Database Info */}
            <div className="p-4 bg-muted rounded-lg">
                <h2 className="font-semibold mb-2">Database Information</h2>
                <pre className="text-sm whitespace-pre-wrap">{dbInfo || "Loading..."}</pre>
            </div>

            {/* Error Display */}
            {error && (
                <div className="p-4 bg-destructive/10 text-destructive rounded-lg">
                    <strong>Error:</strong> {error}
                </div>
            )}

            {/* Actions */}
            <div className="flex gap-2">
                <Button onClick={handleAddSampleItem} disabled={loading}>
                    Add Sample Item
                </Button>
                <Button onClick={loadItems} variant="outline" disabled={loading}>
                    Refresh
                </Button>
            </div>

            {/* Inventory Items */}
            <div className="space-y-2">
                <h2 className="text-xl font-semibold">
                    Inventory Items ({items.length})
                </h2>

                {loading && <p className="text-muted-foreground">Loading...</p>}

                {!loading && items.length === 0 && (
                    <p className="text-muted-foreground">
                        No items found. Click "Add Sample Item" to create one.
                    </p>
                )}

                {items.length > 0 && (
                    <div className="border rounded-lg overflow-hidden">
                        <table className="w-full">
                            <thead className="bg-muted">
                                <tr>
                                    <th className="text-left p-3">ID</th>
                                    <th className="text-left p-3">Name</th>
                                    <th className="text-left p-3">Description</th>
                                    <th className="text-right p-3">Quantity</th>
                                    <th className="text-right p-3">Price</th>
                                    <th className="text-left p-3">Category</th>
                                </tr>
                            </thead>
                            <tbody className="divide-y">
                                {items.map((item) => (
                                    <tr key={item.id} className="hover:bg-muted/50">
                                        <td className="p-3">{item.id}</td>
                                        <td className="p-3 font-medium">{item.name}</td>
                                        <td className="p-3 text-muted-foreground">
                                            {item.description || "-"}
                                        </td>
                                        <td className="p-3 text-right">{item.quantity}</td>
                                        <td className="p-3 text-right">${item.price.toFixed(2)}</td>
                                        <td className="p-3">{item.category || "-"}</td>
                                    </tr>
                                ))}
                            </tbody>
                        </table>
                    </div>
                )}
            </div>
        </div>
    );
}

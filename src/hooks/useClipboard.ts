import { useState, useEffect, useCallback } from "react";
import { invoke } from "@tauri-apps/api/core";
import { readText } from "@tauri-apps/plugin-clipboard-manager";
import type { ClipboardItem } from "../types/clipboard";

export function useClipboard() {
  const [items, setItems] = useState<ClipboardItem[]>([]);
  const [isLoading, setIsLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [lastClipboardContent, setLastClipboardContent] = useState<string>("");

  const fetchHistory = useCallback(async () => {
    try {
      const history = await invoke<ClipboardItem[]>("get_clipboard_history");
      setItems(history);
      setError(null);
    } catch (err) {
      setError(err as string);
    } finally {
      setIsLoading(false);
    }
  }, []);

  const addItem = useCallback(async (content: string) => {
    try {
      const newItem = await invoke<ClipboardItem>("add_clipboard_item", { content });
      setItems((prev) => {
        const filtered = prev.filter((item) => item.id !== newItem.id);
        return [newItem, ...filtered];
      });
    } catch (err) {
      setError(err as string);
    }
  }, []);

  const deleteItem = useCallback(async (id: string) => {
    try {
      await invoke<boolean>("delete_clipboard_item", { id });
      setItems((prev) => prev.filter((item) => item.id !== id));
    } catch (err) {
      setError(err as string);
    }
  }, []);

  const clearHistory = useCallback(async () => {
    try {
      await invoke<boolean>("clear_history");
      setItems([]);
    } catch (err) {
      setError(err as string);
    }
  }, []);

  const copyToClipboard = useCallback(async (content: string) => {
    try {
      await invoke<boolean>("copy_to_clipboard", { content });
      setLastClipboardContent(content);
    } catch (err) {
      setError(err as string);
    }
  }, []);

  const searchHistory = useCallback(async (query: string): Promise<ClipboardItem[]> => {
    if (!query.trim()) {
      return items;
    }
    try {
      return await invoke<ClipboardItem[]>("search_history", { query });
    } catch (err) {
      setError(err as string);
      return [];
    }
  }, [items]);

  // Monitor clipboard for changes
  useEffect(() => {
    const checkClipboard = async () => {
      try {
        const text = await readText();
        if (text && text !== lastClipboardContent && text.trim()) {
          setLastClipboardContent(text);
          await addItem(text);
        }
      } catch {
        // Clipboard might be empty or contain non-text content
      }
    };

    // Initial check
    checkClipboard();

    // Poll clipboard every second
    const interval = setInterval(checkClipboard, 1000);

    return () => clearInterval(interval);
  }, [lastClipboardContent, addItem]);

  // Load history on mount
  useEffect(() => {
    fetchHistory();
  }, [fetchHistory]);

  return {
    items,
    isLoading,
    error,
    addItem,
    deleteItem,
    clearHistory,
    copyToClipboard,
    searchHistory,
    fetchHistory,
  };
}

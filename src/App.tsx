import { useState, useEffect, useRef } from "react";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { listen } from "@tauri-apps/api/event";
import { invoke } from "@tauri-apps/api/core";
import { useClipboard } from "./hooks/useClipboard";
import "./App.css";

function App() {
  const { items } = useClipboard();
  const [selectedIndex, setSelectedIndex] = useState(0);
  const selectedIndexRef = useRef(selectedIndex);

  // Keep ref in sync with state
  useEffect(() => {
    selectedIndexRef.current = selectedIndex;
  }, [selectedIndex]);

  // Get current selected item
  const currentItem = items.length > 0 ? items[selectedIndex] : null;

  // Truncate text for display
  const truncateText = (text: string, maxLength: number = 80) => {
    if (text.length <= maxLength) return text;
    return text.substring(0, maxLength) + "...";
  };

  // Listen for events from Rust backend
  useEffect(() => {
    const setupListeners = async () => {
      // Cycle to next item
      const unlistenCycle = await listen("cycle-selection", () => {
        setSelectedIndex((prev) => {
          const itemCount = items.length;
          if (itemCount === 0) return 0;
          return (prev + 1) % itemCount;
        });
      });

      // Reset selection to first item
      const unlistenReset = await listen("reset-selection", () => {
        setSelectedIndex(0);
      });

      // Paste selected item and hide window
      const unlistenPaste = await listen("paste-selected", async () => {
        const idx = selectedIndexRef.current;
        if (items.length > 0 && items[idx]) {
          const content = items[idx].content;
          try {
            // Hide window first so paste goes to previous app
            const appWindow = getCurrentWindow();
            await appWindow.hide();
            // Small delay to ensure window is hidden
            await new Promise((resolve) => setTimeout(resolve, 50));
            // Then paste
            await invoke("paste_from_clipboard", { content });
          } catch (err) {
            console.error("Failed to paste:", err);
          }
        } else {
          // No items, just hide
          const appWindow = getCurrentWindow();
          await appWindow.hide();
        }
      });

      return () => {
        unlistenCycle();
        unlistenReset();
        unlistenPaste();
      };
    };

    const cleanup = setupListeners();
    return () => {
      cleanup.then((fn) => fn());
    };
  }, [items]);

  return (
    <div className="overlay">
      <div className="overlay-content">
        <div className="overlay-header">
          <span className="overlay-title">Clipboard</span>
          {items.length > 0 && (
            <span className="overlay-counter">
              {selectedIndex + 1} / {items.length}
            </span>
          )}
        </div>
        {currentItem ? (
          <div className="overlay-text">
            {truncateText(currentItem.content)}
          </div>
        ) : (
          <div className="overlay-empty">No clipboard history</div>
        )}
      </div>
    </div>
  );
}

export default App;

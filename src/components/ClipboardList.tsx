import type { ClipboardItem } from "../types/clipboard";
import { ClipboardItemCard } from "./ClipboardItemCard";

interface ClipboardListProps {
  items: ClipboardItem[];
  selectedIndex: number;
  onCopy: (content: string) => void;
  onDelete: (id: string) => void;
  isLoading: boolean;
}

export function ClipboardList({
  items,
  selectedIndex,
  onCopy,
  onDelete,
  isLoading,
}: ClipboardListProps) {
  if (isLoading) {
    return (
      <div className="clipboard-list-empty">
        <p>Loading...</p>
      </div>
    );
  }

  if (items.length === 0) {
    return (
      <div className="clipboard-list-empty">
        <p>No clipboard history yet.</p>
        <p className="hint">Copy some text to get started!</p>
      </div>
    );
  }

  return (
    <div className="clipboard-list">
      {items.map((item, index) => (
        <ClipboardItemCard
          key={item.id}
          item={item}
          onCopy={onCopy}
          onDelete={onDelete}
          isSelected={index === selectedIndex}
        />
      ))}
    </div>
  );
}

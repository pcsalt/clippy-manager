import type { ClipboardItem } from "../types/clipboard";

interface ClipboardItemCardProps {
  item: ClipboardItem;
  onCopy: (content: string) => void;
  onDelete: (id: string) => void;
  isSelected: boolean;
}

export function ClipboardItemCard({ item, onCopy, onDelete, isSelected }: ClipboardItemCardProps) {
  const formatDate = (dateString: string) => {
    const date = new Date(dateString);
    const now = new Date();
    const diffMs = now.getTime() - date.getTime();
    const diffMins = Math.floor(diffMs / 60000);
    const diffHours = Math.floor(diffMs / 3600000);
    const diffDays = Math.floor(diffMs / 86400000);

    if (diffMins < 1) return "Just now";
    if (diffMins < 60) return `${diffMins}m ago`;
    if (diffHours < 24) return `${diffHours}h ago`;
    if (diffDays < 7) return `${diffDays}d ago`;
    return date.toLocaleDateString();
  };

  const truncateContent = (content: string, maxLength: number = 150) => {
    if (content.length <= maxLength) return content;
    return content.substring(0, maxLength) + "...";
  };

  const handleCopy = () => {
    onCopy(item.content);
  };

  const handleDelete = (e: React.MouseEvent) => {
    e.stopPropagation();
    onDelete(item.id);
  };

  return (
    <div
      className={`clipboard-item ${isSelected ? "selected" : ""}`}
      onClick={handleCopy}
      role="button"
      tabIndex={0}
      onKeyDown={(e) => {
        if (e.key === "Enter" || e.key === " ") {
          handleCopy();
        }
      }}
    >
      <div className="clipboard-item-content">
        <pre>{truncateContent(item.content)}</pre>
      </div>
      <div className="clipboard-item-footer">
        <span className="clipboard-item-time">{formatDate(item.created_at)}</span>
        <button
          className="clipboard-item-delete"
          onClick={handleDelete}
          aria-label="Delete item"
        >
          Delete
        </button>
      </div>
    </div>
  );
}

export interface ClipboardItem {
  id: string;
  content: string;
  content_type: string;
  created_at: string;
  is_favorite: boolean;
}

export interface ClipboardState {
  items: ClipboardItem[];
  searchQuery: string;
  isLoading: boolean;
  error: string | null;
}

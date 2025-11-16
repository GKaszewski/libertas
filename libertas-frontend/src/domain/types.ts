

// --- Core Types ---

export type User = {
  id: string;
  username: string;
  email: string;
  storage_used: number; // in bytes
  storage_quota: number; // in bytes
};

export type Media = {
  id: string;
  original_filename: string;
  mime_type: string;
  hash: string;
  file_url: string;
  thumbnail_url: string | null;
  created_at: string;
  date_taken: string | null;
};

export type Album = {
  id: string;
  owner_id: string;
  name: string;
  description: string | null;
  is_public: boolean;
  created_at: string;
  updated_at: string;
  thumbnail_media_id: string | null;
};

export type Person = {
  id: string;
  owner_id: string;
  name: string;
  thumbnail_media_id: string | null;
};

export type Tag = {
  id: string;
  name: string;
};

export type FaceRegion = {
  id: string;
  media_id: string;
  person_id: string | null;
  x_min: number;
  y_min: number;
  x_max: number;
  y_max: number;
};

export type MediaMetadata = {
  source: string;
  tag_name: string;
  tag_value: string;
};

// --- API Response Types ---

export type PaginatedResponse<T> = {
  data: T[]
  page: number
  limit: number
  total_items: number
  total_pages: number
  has_next_page: boolean
  has_prev_page: boolean
}


export type MediaDetails = {
  id: string;
  original_filename: string;
    mime_type: string;
    hash: string;
    file_url: string;
    thumbnail_url: string | null;
    created_at: string;
    date_taken: string | null;
  metadata: MediaMetadata[];
};

// --- Permission Enums ---

export type AlbumPermission = "view" | "contribute";

export type PersonPermission = "view" | "can_use";
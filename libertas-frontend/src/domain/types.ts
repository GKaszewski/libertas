export type PaginatedResponse<T> = {
  data: T[]
  page: number
  limit: number
  total_items: number
  total_pages: number
  has_next_page: boolean
  has_prev_page: boolean
}

export type User = {
  id: string
  username: string
  email: string
  storage_used: number
  storage_quota: number
}

export type Media = {
  id: string
  original_filename: string
  mime_type: string
  hash: string
  file_url: string
  thumbnail_url: string | null
}

export type Album = {
  id: string
  owner_id: string
  name: string
  description: string | null
  is_public: boolean
  created_at: string
  updated_at: string
  thumbnail_media_id: string | null
}

export type Person = {
  id: string
  owner_id: string
  name: string
  thumbnail_media_id: string | null
  created_at: string
  updated_at: string
}
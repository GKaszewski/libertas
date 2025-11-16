import type { Tag } from "@/domain/types";
import apiClient from "@/services/api-client";

export type AddTagsPayload = {
  tags: string[];
};

/**
 * Fetches all tags for a specific media item.
 */
export const listTagsForMedia = async (mediaId: string): Promise<Tag[]> => {
  const { data } = await apiClient.get(`/media/${mediaId}/tags`);
  return data;
};

/**
 * Adds one or more tags to a media item.
 */
export const addTagsToMedia = async (
  mediaId: string,
  payload: AddTagsPayload,
): Promise<Tag[]> => {
  const { data } = await apiClient.post(`/media/${mediaId}/tags`, payload);
  return data;
};

/**
 * Removes a single tag from a media item.
 */
export const removeTagFromMedia = async (
  mediaId: string,
  tagName: string,
): Promise<void> => {
  // Backend expects the tag name to be URL-encoded
  await apiClient.delete(`/media/${mediaId}/tags/${encodeURIComponent(tagName)}`);
};
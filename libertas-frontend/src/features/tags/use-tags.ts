import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import {
  addTagsToMedia,
  listTagsForMedia,
  removeTagFromMedia,
  type AddTagsPayload,
} from "@/services/tag-service";

const TAG_KEY = ["tags"];

/**
 * Query hook to fetch all tags for a specific media item.
 */
export const useListMediaTags = (mediaId: string) => {
  return useQuery({
    queryKey: [TAG_KEY, "list", mediaId],
    queryFn: () => listTagsForMedia(mediaId),
    enabled: !!mediaId,
  });
};

/**
 * Mutation hook to add tags to a media item.
 */
export const useAddMediaTags = (mediaId: string) => {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (payload: AddTagsPayload) => addTagsToMedia(mediaId, payload),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: [TAG_KEY, "list", mediaId] });
    },
  });
};

/**
 * Mutation hook to remove a tag from a media item.
 */
export const useRemoveMediaTag = (mediaId: string) => {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (tagName: string) => removeTagFromMedia(mediaId, tagName),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: [TAG_KEY, "list", mediaId] });
    },
  });
};
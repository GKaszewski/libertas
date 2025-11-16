import {
  useInfiniteQuery,
  useMutation,
  useQuery, // Import useQuery
  useQueryClient,
} from "@tanstack/react-query";
import {
  deleteMedia, // Import deleteMedia
  getMediaDetails, // Import getMediaDetails
  getMediaList,
  uploadMedia,
} from "@/services/media-service";

const MEDIA_KEY = ["media"];

/**
 * Query hook to fetch a paginated list of all media.
 * This uses `useInfiniteQuery` for "load more" functionality.
 */
export const useGetMediaList = () => {
  return useInfiniteQuery({
    queryKey: [MEDIA_KEY, "list"],
    queryFn: ({ pageParam = 1 }) => getMediaList({ page: pageParam, limit: 20 }),
    getNextPageParam: (lastPage) => {
      return lastPage.has_next_page ? lastPage.page + 1 : undefined;
    },
    initialPageParam: 1,
  });
};

/**
 * Query hook to fetch details for a single media item.
 */
export const useGetMediaDetails = (mediaId: string) => {
  return useQuery({
    queryKey: [MEDIA_KEY, "details", mediaId],
    queryFn: () => getMediaDetails(mediaId),
    enabled: !!mediaId,
  });
};

/**
 * Mutation hook to upload a new media file.
 */
export const useUploadMedia = () => {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: ({ file }: { file: File }) =>
      uploadMedia(file, (progress) => {
        // TODO: Update upload progress state
        console.log("Upload Progress:", progress);
      }),
    onSuccess: () => {
      // Invalidate the entire media list
      queryClient.invalidateQueries({ queryKey: [MEDIA_KEY, "list"] });
    },
    onError: (error) => {
      console.error("Upload failed:", error);
      // TODO: Add user-facing toast
    },
  });
};

/**
 * Mutation hook to delete a media item.
 */
export const useDeleteMedia = () => {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (mediaId: string) => deleteMedia(mediaId),
    onSuccess: () => {
      // Invalidate the list to remove the deleted item
      queryClient.invalidateQueries({ queryKey: [MEDIA_KEY, "list"] });
      // TODO: Invalidate any open details queries for this media
    },
    onError: (error) => {
      console.error("Delete media failed:", error);
      // TODO: Add user-facing toast
    },
  });
};
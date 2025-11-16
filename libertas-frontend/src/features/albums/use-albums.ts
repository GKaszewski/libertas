import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import {
  addMediaToAlbum,
  createAlbum,
  deleteAlbum,
  getAlbum,
  getAlbumMedia,
  getAlbums,
  removeMediaFromAlbum,
  setAlbumThumbnail,
  shareAlbum,
  updateAlbum,
  type AddMediaToAlbumPayload,
  type CreateAlbumPayload,
  type RemoveMediaFromAlbumPayload,
  type SetAlbumThumbnailPayload,
  type ShareAlbumPayload,
  type UpdateAlbumPayload,
} from "@/services/album-service";
import { useNavigate } from "@tanstack/react-router";

const ALBUMS_KEY = ["albums"];

/**
 * Query hook to fetch a list of all albums.
 */
export const useGetAlbums = () => {
  return useQuery({
    queryKey: [ALBUMS_KEY, "list"],
    queryFn: getAlbums,
  });
};

/**
 * Query hook to fetch a single album by ID.
 */
export const useGetAlbum = (albumId: string) => {
  return useQuery({
    queryKey: [ALBUMS_KEY, "details", albumId],
    queryFn: () => getAlbum(albumId),
    enabled: !!albumId,
  });
};

/**
 * Query hook to fetch all media for a single album.
 */
export const useGetAlbumMedia = (albumId: string) => {
  return useQuery({
    queryKey: [ALBUMS_KEY, "details", albumId, "media"],
    queryFn: () => getAlbumMedia(albumId),
    enabled: !!albumId,
  });
};

/**
 * Mutation hook to create a new album.
 */
export const useCreateAlbum = () => {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: createAlbum,
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: [ALBUMS_KEY, "list"] });
    },
    onError: (error) => {
      console.error("Failed to create album:", error);
    },
  });
};

/**
 * Mutation hook to update an album's details.
 */
export const useUpdateAlbum = (albumId: string) => {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (payload: UpdateAlbumPayload) => updateAlbum(albumId, payload),
    onSuccess: (updatedAlbum) => {
      // Update the list query
      queryClient.invalidateQueries({ queryKey: [ALBUMS_KEY, "list"] });
      // Update the details query
      queryClient.setQueryData(
        [ALBUMS_KEY, "details", albumId],
        updatedAlbum,
      );
    },
  });
};

/**
 * Mutation hook to delete an album.
 */
export const useDeleteAlbum = (albumId: string) => {
  const queryClient = useQueryClient();
  const navigate = useNavigate();

  return useMutation({
    mutationFn: () => deleteAlbum(albumId),
    onSuccess: () => {
      // Invalidate the list
      queryClient.invalidateQueries({ queryKey: [ALBUMS_KEY, "list"] });
      // Remove the details query
      queryClient.removeQueries({
        queryKey: [ALBUMS_KEY, "details", albumId],
      });
      // Navigate away from the deleted album
      navigate({ to: "/albums" });
    },
  });
};

/**
 * Mutation hook to add media to an album.
 */
export const useAddMediaToAlbum = (albumId: string) => {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (payload: AddMediaToAlbumPayload) =>
      addMediaToAlbum(albumId, payload),
    onSuccess: () => {
      queryClient.invalidateQueries({
        queryKey: [ALBUMS_KEY, "details", albumId, "media"],
      });
    },
  });
};

/**
 * Mutation hook to remove media from an album.
 */
export const useRemoveMediaFromAlbum = (albumId: string) => {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (payload: RemoveMediaFromAlbumPayload) =>
      removeMediaFromAlbum(albumId, payload),
    onSuccess: () => {
      queryClient.invalidateQueries({
        queryKey: [ALBUMS_KEY, "details", albumId, "media"],
      });
    },
  });
};

/**
 * Mutation hook to share an album with another user.
 */
export const useShareAlbum = (albumId: string) => {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (payload: ShareAlbumPayload) => shareAlbum(albumId, payload),
    onSuccess: () => {
      // Invalidate sharing info (when we add that query)
      // queryClient.invalidateQueries({ queryKey: [ALBUMS_KEY, "details", albumId, "shares"] });
      // TODO: Add success toast
    },
  });
};

/**
 * Mutation hook to set an album's thumbnail.
 */
export const useSetAlbumThumbnail = (albumId: string) => {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (payload: SetAlbumThumbnailPayload) =>
      setAlbumThumbnail(albumId, payload),
    onSuccess: () => {
      // Invalidate both the album details (for the thumbnail_id) and the list
      queryClient.invalidateQueries({
        queryKey: [ALBUMS_KEY, "details", albumId],
      });
      queryClient.invalidateQueries({ queryKey: [ALBUMS_KEY, "list"] });
      // TODO: Add success toast
    },
  });
};
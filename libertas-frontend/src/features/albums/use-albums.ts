import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { addMediaToAlbum, createAlbum, getAlbum, getAlbumMedia, getAlbums, removeMediaFromAlbum, type AddMediaToAlbumPayload, type RemoveMediaFromAlbumPayload } from '@/services/album-service'

const ALBUMS_KEY = ["albums"];

/**
 * Query hook to fetch a list of all albums.
 */
export const useGetAlbums = () => {
  return useQuery({
    queryKey: ['albums'],
    queryFn: getAlbums,
  })
}

/**
 * Mutation hook to create a new album.
 */
export const useCreateAlbum = () => {
  const queryClient = useQueryClient()

  return useMutation({
    mutationFn: createAlbum,
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['albums'] })
    },
    onError: (error) => {
      console.error('Failed to create album:', error)
      // TODO: Add user-facing toast
    },
  })
}

export const useGetAlbumMedia = (albumId: string) => {
  return useQuery({
    queryKey: [ALBUMS_KEY, albumId, "media"],
    queryFn: () => getAlbumMedia(albumId),
    enabled: !!albumId,
  });
};

/**
 * Mutation hook to add media to an album.
 */
export const useAddMediaToAlbum = () => {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: ({
      albumId,
      payload,
    }: {
      albumId: string;
      payload: AddMediaToAlbumPayload;
    }) => addMediaToAlbum(albumId, payload),
    onSuccess: (_data, variables) => {
      queryClient.invalidateQueries({
        queryKey: [ALBUMS_KEY, variables.albumId, "media"],
      });
    },
    onError: (error) => {
      console.error("Failed to add media to album:", error);
      // TODO: Add user-facing toast
    },
  });
};

/**
 * Query hook to fetch a single album by ID.
 */
export const useGetAlbum = (albumId: string) => {
  return useQuery({
    queryKey: [ALBUMS_KEY, albumId],
    queryFn: () => getAlbum(albumId),
    enabled: !!albumId,
  });
};

/**
 * Mutation hook to remove media from an album.
 */
export const useRemoveMediaFromAlbum = () => {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: ({
      albumId,
      payload,
    }: {
      albumId: string;
      payload: RemoveMediaFromAlbumPayload;
    }) => removeMediaFromAlbum(albumId, payload),
    onSuccess: (_data, variables) => {
      queryClient.invalidateQueries({
        queryKey: [ALBUMS_KEY, variables.albumId, "media"],
      });
      // TODO: Add success toast
    },
    onError: (error) => {
      console.error("Failed to remove media from album:", error);
      // TODO: Add error toast
    },
  });
};
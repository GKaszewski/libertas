import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { createAlbum, getAlbums } from '@/services/album-service'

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
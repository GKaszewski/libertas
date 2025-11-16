import { createFileRoute } from "@tanstack/react-router";
import { useGetAlbums } from "@/features/albums/use-albums";
import { AlbumCard } from "@/components/albums/album-card";
import { CreateAlbumDialog } from "@/components/albums/create-album-dialog";
import { Separator } from "@/components/ui/separator";

export const Route = createFileRoute("/albums/")({
  component: AlbumsPage,
});

function AlbumsPage() {
  const { data: albums, isLoading, error } = useGetAlbums();

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <h1 className="text-3xl font-bold">Albums</h1>
        <CreateAlbumDialog />
      </div>
      <Separator />

      {isLoading && <p>Loading albums...</p>}
      {error && <p>Error loading albums: {error.message}</p>}

      {albums && (
        <div className="grid grid-cols-1 sm:grid-cols-2 md:grid-cols-3 lg:grid-cols-4 gap-6">
          {albums.map((album) => (
            <AlbumCard key={album.id} album={album} />
          ))}
        </div>
      )}
    </div>
  );
}

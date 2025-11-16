import { useState } from "react";
import { createFileRoute } from "@tanstack/react-router";
import { useGetPerson, useListPersonMedia } from "@/features/people/use-people";
import { AuthenticatedImage } from "@/components/media/authenticated-image";
import { MediaViewer } from "@/components/media/media-viewer";
import { Button } from "@/components/ui/button";
import { type Media } from "@/domain/types";
import { EditPersonDialog } from "@/components/people/edit-person-dialog";

export const Route = createFileRoute("/people/$personId")({
  component: PersonDetailPage,
});

function PersonDetailPage() {
  const { personId } = Route.useParams();
  const { data: person, isLoading: isLoadingPerson } = useGetPerson(personId);
  const {
    data: mediaPages,
    isLoading: isLoadingMedia,
    fetchNextPage,
    hasNextPage,
    isFetchingNextPage,
  } = useListPersonMedia(personId);

  const [selectedMedia, setSelectedMedia] = useState<Media | null>(null);

  const allMedia = mediaPages?.pages.flatMap((page) => page.data) ?? [];

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between gap-4">
        <h1 className="text-3xl font-bold truncate">
          {person?.name ?? "Loading person..."}
        </h1>
        {person && <EditPersonDialog person={person} />}
      </div>

      {(isLoadingPerson || isLoadingMedia) && !mediaPages && (
        <p>Loading photos...</p>
      )}

      {allMedia.length > 0 && (
        <div className="grid grid-cols-3 sm:grid-cols-4 md:grid-cols-6 lg:grid-cols-8 gap-2">
          {allMedia.map((m) => (
            <div
              key={m.id}
              className="aspect-square bg-gray-200 rounded-md overflow-hidden cursor-pointer hover:opacity-80 transition-opacity"
              onClick={() => setSelectedMedia(m)}
            >
              <AuthenticatedImage
                src={m.thumbnail_url ?? m.file_url}
                alt={m.original_filename}
                className="w-full h-full object-cover"
              />
            </div>
          ))}
        </div>
      )}

      {hasNextPage && (
        <div className="flex justify-center mt-6">
          <Button onClick={() => fetchNextPage()} disabled={isFetchingNextPage}>
            {isFetchingNextPage ? "Loading more..." : "Load More"}
          </Button>
        </div>
      )}

      {!isLoadingMedia && allMedia.length === 0 && (
        <p>No photos have been tagged with this person yet.</p>
      )}

      <MediaViewer
        media={selectedMedia}
        onOpenChange={(open) => {
          if (!open) {
            setSelectedMedia(null);
          }
        }}
      />
    </div>
  );
}

import { createFileRoute } from "@tanstack/react-router";

export const Route = createFileRoute("/people/")({
  component: PeoplePage,
});

function PeoplePage() {
  return (
    <div>
      <h1 className="text-3xl font-bold">People</h1>
      <p className="mt-4">
        This is where you'll see all the people identified in your photos.
      </p>
      {/* TODO: Add 'Cluster Faces' button */}
    </div>
  );
}

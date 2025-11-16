import { createFileRoute } from "@tanstack/react-router";
import { useListPeople, useClusterFaces } from "@/features/people/use-people";
import { Button } from "@/components/ui/button";
import { PersonCard } from "@/components/people/person-card";
import { Separator } from "@/components/ui/separator";

export const Route = createFileRoute("/people/")({
  component: PeoplePage,
});

function PeoplePage() {
  const { data: people, isLoading, error } = useListPeople();
  const { mutate: clusterFaces, isPending: isClustering } = useClusterFaces();

  const handleCluster = () => {
    clusterFaces(undefined, {
      onSuccess: () => {
        // TODO: Add a success toast
        console.log("Clustering job started!");
      },
    });
  };

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <h1 className="text-3xl font-bold">People</h1>
        <Button onClick={handleCluster} disabled={isClustering}>
          {isClustering ? "Clustering..." : "Scan for New People"}
        </Button>
      </div>
      <Separator />

      {isLoading && <p>Loading people...</p>}
      {error && <p>Error loading people: {error.message}</p>}

      {people && people.length > 0 && (
        <div className="grid grid-cols-2 sm:grid-cols-3 md:grid-cols-4 lg:grid-cols-6 gap-6">
          {people.map((person) => (
            <PersonCard key={person.id} person={person} />
          ))}
        </div>
      )}

      {people && people.length === 0 && (
        <p>No people found. Try scanning for new people to get started.</p>
      )}
    </div>
  );
}

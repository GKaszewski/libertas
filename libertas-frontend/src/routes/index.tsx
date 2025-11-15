import { createFileRoute } from "@tanstack/react-router";

export const Route = createFileRoute("/")({
  component: Dashboard,
});

function Dashboard() {
  return (
    <div className="p-4">
      <h1 className="text-2xl font-bold">Welcome to Libertas</h1>
      <p>This is your main dashboard.</p>
    </div>
  );
}

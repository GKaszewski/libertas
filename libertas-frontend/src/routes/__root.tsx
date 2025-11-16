import {
  Link,
  Outlet,
  createRootRouteWithContext,
  useNavigate,
} from "@tanstack/react-router";
import { TanStackRouterDevtools } from "@tanstack/react-router-devtools";
import { ReactQueryDevtools } from "@tanstack/react-query-devtools";
import type { QueryClient } from "@tanstack/react-query";
import { useAuthStorage } from "@/hooks/use-auth-storage";
import { useEffect } from "react";
import { Sidebar } from "@/components/layout/sidebar";
import { UploadDialog } from "@/components/media/upload-dialog";

export const Route = createRootRouteWithContext<{
  queryClient: QueryClient;
}>()({
  component: RootComponent,
  notFoundComponent: () => {
    return (
      <div>
        <p>This is the notFoundComponent configured on root route</p>
        <Link to="/">Start Over</Link>
      </div>
    );
  },
});

function RootComponent() {
  const token = useAuthStorage((s) => s.token);
  const navigate = useNavigate();

  useEffect(() => {
    if (!token && location.pathname !== "/login") {
      navigate({
        to: "/login",
        replace: true,
      });
    }
  }, [token, navigate]);

  if (!token) {
    return (
      <>
        <Outlet />
        <ReactQueryDevtools buttonPosition="top-right" />
        <TanStackRouterDevtools position="bottom-right" />
      </>
    );
  }

  return (
    <>
      <div className="flex h-screen bg-gray-100">
        <Sidebar /> {/*  */}
        <div className="flex-1 flex flex-col h-screen">
          <header className="bg-white shadow-sm border-b border-gray-200">
            <div className="mx-auto px-4 sm:px-6 lg:px-8">
              <div className="flex justify-end h-16 items-center">
                <UploadDialog />
              </div>
            </div>
          </header>

          <main className="flex-1 p-6 overflow-y-auto">
            <Outlet />
          </main>
        </div>
      </div>
      <ReactQueryDevtools buttonPosition="top-right" />
      <TanStackRouterDevtools position="bottom-right" />
    </>
  );
}

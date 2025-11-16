import {
  Outlet,
  createRootRouteWithContext,
  useNavigate,
  useLocation,
} from "@tanstack/react-router";
import { TanStackRouterDevtools } from "@tanstack/react-router-devtools";
import { ReactQueryDevtools } from "@tanstack/react-query-devtools";
import type { QueryClient } from "@tanstack/react-query";
import { useAuthStorage } from "@/hooks/use-auth-storage";
import { useEffect } from "react";
import { Sidebar } from "@/components/layout/sidebar";
import { UploadDialog } from "@/components/media/upload-dialog";
import { useGetMe } from "@/features/user/use-user"; // Import the new hook

export const Route = createRootRouteWithContext<{
  queryClient: QueryClient;
}>()({
  component: RootComponent,
  // notFoundComponent can stay as-is
});

function RootComponent() {
  const { token, user, setUser } = useAuthStorage();
  const navigate = useNavigate();
  const location = useLocation();

  // 1. Fetch user data if we have a token but no user object in the store
  const { data: userData } = useGetMe(!!token && !user);

  // 2. When user data loads, save it to the global auth store
  useEffect(() => {
    if (userData) {
      setUser(userData);
    }
  }, [userData, setUser]);

  // 3. Handle redirecting unauthenticated users to login
  useEffect(() => {
    if (!token && location.pathname !== "/login") {
      navigate({
        to: "/login",
        replace: true,
      });
    }
  }, [token, navigate, location.pathname]);

  // 4. Render public routes (login page)
  if (!token) {
    return (
      <>
        <Outlet />
        <ReactQueryDevtools buttonPosition="top-right" />
        <TanStackRouterDevtools position="bottom-right" />
      </>
    );
  }

  // 5. Render the full authenticated app layout
  return (
    <>
      <div className="flex h-screen bg-gray-100">
        <Sidebar />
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

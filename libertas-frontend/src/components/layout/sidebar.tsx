import { Link, useNavigate } from "@tanstack/react-router";
import { Home, Images, Library, Users } from "lucide-react";
import { cn } from "@/lib/utils";
import { useAuthStorage } from "@/hooks/use-auth-storage";

export function Sidebar() {
  const { user, clearAuth } = useAuthStorage();
  const navigate = useNavigate();

  const handleLogout = () => {
    clearAuth();
    navigate({ to: "/login" });
  };

  return (
    <nav className="w-64 h-full bg-gray-800 text-white flex flex-col">
      <div className="p-4 border-b border-gray-700">
        <h1 className="text-2xl font-bold">Libertas</h1>
      </div>
      <div className="flex-1 p-4 space-y-2">
        <SidebarLink to="/" icon={<Home size={18} />}>
          Home
        </SidebarLink>
        <SidebarLink to="/media" icon={<Images size={18} />}>
          Photos
        </SidebarLink>
        <SidebarLink to="/albums" icon={<Library size={18} />}>
          Albums
        </SidebarLink>
        <SidebarLink to="/people" icon={<Users size={18} />}>
          People
        </SidebarLink>
      </div>
      <div className="p-4 border-t border-gray-700">
        <p className="text-sm text-gray-400">{user?.email ?? "Loading..."}</p>
        <button
          onClick={handleLogout}
          className="w-full mt-2 text-left text-red-400 hover:text-red-300"
        >
          Log out
        </button>
      </div>
    </nav>
  );
}

function SidebarLink({
  to,
  icon,
  children,
}: {
  to: string;
  icon: React.ReactNode;
  children: React.ReactNode;
}) {
  return (
    <Link
      to={to}
      className={cn(
        "flex items-center space-x-3 px-3 py-2 rounded-md text-gray-300 hover:bg-gray-700 hover:text-white"
      )}
      activeProps={{
        className: "bg-gray-900 text-white",
      }}
    >
      {icon}
      <span>{children}</span>
    </Link>
  );
}

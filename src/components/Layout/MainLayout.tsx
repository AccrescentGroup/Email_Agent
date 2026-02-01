import { Outlet } from "react-router-dom";
import { Sidebar } from "@/components/Sidebar/Sidebar";
import { useUIStore } from "@/stores/uiStore";
import { cn } from "@/lib/utils";

export function MainLayout() {
  const { isSidebarCollapsed } = useUIStore();

  return (
    <div className="flex h-screen w-screen overflow-hidden bg-background">
      <Sidebar />
      <main
        className={cn(
          "flex-1 flex flex-col overflow-hidden transition-all duration-300",
          isSidebarCollapsed ? "ml-16" : "ml-72"
        )}
      >
        <Outlet />
      </main>
    </div>
  );
}

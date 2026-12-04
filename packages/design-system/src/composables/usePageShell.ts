import { reactive } from "vue";
import type { BreadcrumbPart } from "../organisms/TopBar.vue";

export interface TopBarMenuAction {
  label: string;
  icon?: string;
  danger?: boolean;
  onClick: () => void | Promise<void>;
}

const state = reactive<{
  breadcrumbs: BreadcrumbPart[];
  saveStatus: "idle" | "saving" | "saved";
  menuActions: TopBarMenuAction[];
  sidebarRefreshTick: number;
}>({
  breadcrumbs: [{ icon: "🏠", label: "Inicio" }],
  saveStatus: "idle",
  menuActions: [],
  sidebarRefreshTick: 0,
});

export function usePageShell() {
  function setPageMeta(opts: {
    breadcrumbs: BreadcrumbPart[];
    saveStatus?: "idle" | "saving" | "saved";
    menuActions?: TopBarMenuAction[];
  }) {
    state.breadcrumbs = opts.breadcrumbs;
    state.saveStatus = opts.saveStatus ?? "idle";
    state.menuActions = opts.menuActions ?? [];
  }

  function setSaveStatus(status: "idle" | "saving" | "saved") {
    state.saveStatus = status;
  }

  function refreshSidebar() {
    state.sidebarRefreshTick += 1;
  }

  return {
    state,
    setPageMeta,
    setSaveStatus,
    refreshSidebar,
  };
}

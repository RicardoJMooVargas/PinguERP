import { reactive } from "vue";

export interface ContextMenuItem {
  type?: "item";
  id?: string;
  label: string;
  icon?: string;
  shortcut?: string;
  danger?: boolean;
  disabled?: boolean;
  onSelect: () => void | Promise<void>;
}

export interface ContextMenuSeparator {
  type: "separator";
}

export type ContextMenuEntry = ContextMenuItem | ContextMenuSeparator;

export interface ContextMenuOptions {
  header?: string;
  quickActions?: ContextMenuItem[];
}

interface ContextMenuState {
  open: boolean;
  x: number;
  y: number;
  header: string;
  quickActions: ContextMenuItem[];
  items: ContextMenuEntry[];
}

const state = reactive<ContextMenuState>({
  open: false,
  x: 0,
  y: 0,
  header: "",
  quickActions: [],
  items: [],
});

export function useContextMenu() {
  function openContextMenu(
    event: MouseEvent,
    items: ContextMenuEntry[],
    options?: string | ContextMenuOptions,
  ) {
    event.preventDefault();
    event.stopPropagation();
    state.x = event.clientX;
    state.y = event.clientY;
    if (typeof options === "string") {
      state.header = options;
      state.quickActions = [];
    } else {
      state.header = options?.header ?? "";
      state.quickActions = options?.quickActions ?? [];
    }
    state.items = items;
    state.open = true;
  }

  function closeContextMenu() {
    state.open = false;
  }

  return {
    state,
    openContextMenu,
    closeContextMenu,
  };
}

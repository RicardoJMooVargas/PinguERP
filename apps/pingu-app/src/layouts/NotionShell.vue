<script setup lang="ts">
import { onMounted, onUnmounted, ref, watch } from "vue";
import { RouterLink, useRoute, useRouter } from "vue-router";
import {
  api,
  docRefToPath,
  type DocRef,
  type ErpUiModule,
  type SyncStatusDto,
  type TrashItemDto,
} from "@pingu/core-contracts";
import {
  ContextMenu,
  QuickFindDialog,
  SidebarNav,
  TopBar,
  TrashDialog,
  useContextMenu,
  usePageShell,
  useViewport,
} from "@pingu/design-system";

const props = defineProps<{
  modules: ErpUiModule[];
}>();

const route = useRoute();
const router = useRouter();
const { state, refreshSidebar } = usePageShell();
const { state: ctxMenu, closeContextMenu } = useContextMenu();
const { isMobile } = useViewport();

const sidebarCollapsed = ref(false);
const sidebarPeekOpen = ref(false);
const mobileDrawerOpen = ref(false);
let peekCloseTimer: ReturnType<typeof setTimeout> | null = null;
const recentByModule = ref<Record<string, DocRef[]>>({});
const syncStatus = ref<SyncStatusDto | null>(null);
const menuOpen = ref(false);

const quickFindOpen = ref(false);
const quickFindResults = ref<DocRef[]>([]);

const trashOpen = ref(false);
const trashItems = ref<TrashItemDto[]>([]);
let unlistenSync: (() => void) | null = null;

function openPeek() {
  if (peekCloseTimer) {
    clearTimeout(peekCloseTimer);
    peekCloseTimer = null;
  }
  if (sidebarCollapsed.value) {
    sidebarPeekOpen.value = true;
  }
}

function scheduleClosePeek() {
  if (peekCloseTimer) {
    clearTimeout(peekCloseTimer);
  }
  peekCloseTimer = setTimeout(() => {
    peekCloseTimer = null;
    if (!ctxMenu.open) {
      sidebarPeekOpen.value = false;
    }
  }, 200);
}

async function loadSyncStatus() {
  try {
    syncStatus.value = await api.sync.getStatus();
  } catch {
    // Keep existing status if transient error occurs
  }
}

async function loadRecent() {
  const entries = await Promise.all(
    props.modules.map(async (m) => [m.id, await m.listRecent()] as const),
  );
  recentByModule.value = Object.fromEntries(entries);
  await loadSyncStatus();
}

async function onSyncPillClick() {
  const s = syncStatus.value;
  if (s && s.syncMode === "hybrid_cloud" && s.openConflictsCount === 0 && !s.isSyncing) {
    try {
      const report = await api.sync.syncNow();
      syncStatus.value = report.status;
      await loadRecent();
      return;
    } catch {
      await loadSyncStatus();
    }
  }
  await router.push("/configuracion");
}

async function onSearch(q: string) {
  quickFindResults.value = await api.app.quickFind(q);
}

async function onSelectQuickFind(doc: DocRef) {
  quickFindOpen.value = false;
  await router.push(docRefToPath(doc));
}

async function openTrash() {
  trashItems.value = await api.app.listTrash();
  trashOpen.value = true;
}

async function onRestore(item: TrashItemDto) {
  await api.app.restoreDoc(item.module, item.kind, item.id);
  trashItems.value = await api.app.listTrash();
  refreshSidebar();
}

function onGlobalKeydown(e: KeyboardEvent) {
  if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
    e.preventDefault();
    quickFindOpen.value = true;
  }
}

watch(sidebarCollapsed, (collapsed) => {
  if (!collapsed) {
    if (peekCloseTimer) {
      clearTimeout(peekCloseTimer);
      peekCloseTimer = null;
    }
    sidebarPeekOpen.value = false;
  }
});

watch(
  () => ctxMenu.open,
  (isOpen, wasOpen) => {
    if (wasOpen && !isOpen && sidebarCollapsed.value && sidebarPeekOpen.value) {
      scheduleClosePeek();
    }
  },
);

watch(
  () => route.fullPath,
  () => {
    mobileDrawerOpen.value = false;
  },
);

watch(isMobile, (mob) => {
  if (!mob) {
    mobileDrawerOpen.value = false;
  }
});

watch(() => state.sidebarRefreshTick, loadRecent);

onMounted(async () => {
  loadRecent();
  window.addEventListener("keydown", onGlobalKeydown);
  if ("__TAURI_INTERNALS__" in window) {
    try {
      const { listen } = await import("@tauri-apps/api/event");
      unlistenSync = await listen("pingu:sync-updated", () => {
        loadRecent();
      });
    } catch {
      // Ignore outside Tauri runtime
    }
  }
});

onUnmounted(() => {
  if (peekCloseTimer) {
    clearTimeout(peekCloseTimer);
  }
  unlistenSync?.();
  window.removeEventListener("keydown", onGlobalKeydown);
});
</script>

<template>
  <div class="h-[100dvh] w-screen overflow-hidden flex bg-pc-bg text-pc-text print:h-auto print:overflow-visible print:block">
    <div
      v-if="!isMobile && sidebarCollapsed"
      class="pc-no-print fixed left-0 top-11 bottom-0 w-3.5 z-30"
      @mouseenter="openPeek"
      @mouseleave="scheduleClosePeek"
    />

    <SidebarNav
      :modules="modules"
      :recent-by-module="recentByModule"
      :collapsed="sidebarCollapsed"
      :peek-open="sidebarPeekOpen"
      :mobile="isMobile"
      :mobile-open="mobileDrawerOpen"
      @toggle-collapse="sidebarCollapsed = !sidebarCollapsed"
      @close-mobile="mobileDrawerOpen = false"
      @open-quick-find="quickFindOpen = true"
      @open-trash="openTrash"
      @created="loadRecent"
      @changed="loadRecent"
      @peek-enter="openPeek"
      @peek-leave="scheduleClosePeek"
    />

    <div class="flex-1 min-w-0 flex flex-col h-full">
      <TopBar
        :breadcrumbs="state.breadcrumbs"
        :sidebar-collapsed="sidebarCollapsed"
        :is-mobile="isMobile"
        :save-status="state.saveStatus"
        :sync-status="syncStatus"
        @expand-sidebar="isMobile ? (mobileDrawerOpen = true) : (sidebarCollapsed = false)"
        @peek-enter="openPeek"
        @peek-leave="scheduleClosePeek"
        @sync-click="onSyncPillClick"
      >
        <template #actions>
          <div v-if="state.menuActions.length > 0" class="relative">
            <button
              type="button"
              @click="menuOpen = !menuOpen"
              title="Opciones del documento"
              class="w-7 h-7 flex items-center justify-center rounded-[6px] text-pc-muted hover:bg-pc-hover hover:text-pc-text cursor-pointer"
            >
              •••
            </button>
            <div v-if="menuOpen" class="fixed inset-0 z-30" @click="menuOpen = false" />
            <div
              v-if="menuOpen"
              class="absolute right-0 top-full mt-1 z-40 w-52 bg-pc-bg border border-pc-border rounded-[8px] shadow-lg p-1 flex flex-col gap-0.5"
            >
              <button
                v-for="act in state.menuActions"
                :key="act.label"
                type="button"
                @click="menuOpen = false; act.onClick()"
                class="flex items-center gap-2 px-2.5 py-1.5 rounded-[6px] text-xs text-left cursor-pointer transition-colors"
                :class="act.danger ? 'text-pc-danger hover:bg-pc-danger-bg' : 'text-pc-text hover:bg-pc-hover'"
              >
                <span v-if="act.icon">{{ act.icon }}</span>
                <span>{{ act.label }}</span>
              </button>
            </div>
          </div>
        </template>
      </TopBar>

      <main class="flex-1 overflow-y-auto bg-pc-bg">
        <router-view />
      </main>

      <!-- Mobile Bottom Navigation Bar -->
      <nav
        v-if="isMobile"
        class="pc-no-print shrink-0 h-14 border-t border-pc-border bg-pc-sidebar/95 backdrop-blur grid grid-cols-5 items-stretch select-none"
      >
        <RouterLink
          to="/"
          class="flex flex-col items-center justify-center gap-0.5 text-[11px] transition-colors"
          :class="route.path === '/' ? 'text-pc-accent-strong font-semibold' : 'text-pc-muted'"
        >
          <span class="text-base leading-none">🏠</span>
          <span>Inicio</span>
        </RouterLink>
        <RouterLink
          to="/cotizaciones"
          class="flex flex-col items-center justify-center gap-0.5 text-[11px] transition-colors"
          :class="route.path.startsWith('/cotizaciones') ? 'text-pc-accent-strong font-semibold' : 'text-pc-muted'"
        >
          <span class="text-base leading-none">📄</span>
          <span>Cotiz.</span>
        </RouterLink>
        <RouterLink
          to="/ventas"
          class="flex flex-col items-center justify-center gap-0.5 text-[11px] transition-colors"
          :class="route.path.startsWith('/ventas') ? 'text-pc-accent-strong font-semibold' : 'text-pc-muted'"
        >
          <span class="text-base leading-none">🧾</span>
          <span>Ventas</span>
        </RouterLink>
        <RouterLink
          to="/catalogo"
          class="flex flex-col items-center justify-center gap-0.5 text-[11px] transition-colors"
          :class="route.path.startsWith('/catalogo') ? 'text-pc-accent-strong font-semibold' : 'text-pc-muted'"
        >
          <span class="text-base leading-none">📦</span>
          <span>Catálogo</span>
        </RouterLink>
        <button
          type="button"
          @click="mobileDrawerOpen = true"
          class="flex flex-col items-center justify-center gap-0.5 text-[11px] text-pc-muted hover:text-pc-text cursor-pointer"
        >
          <span class="text-base leading-none">☰</span>
          <span>Menú</span>
        </button>
      </nav>
    </div>

    <QuickFindDialog
      :open="quickFindOpen"
      :results="quickFindResults"
      @close="quickFindOpen = false"
      @search="onSearch"
      @select="onSelectQuickFind"
    />

    <TrashDialog
      :open="trashOpen"
      :items="trashItems"
      @close="trashOpen = false"
      @restore="onRestore"
    />

    <ContextMenu
      :open="ctxMenu.open"
      :x="ctxMenu.x"
      :y="ctxMenu.y"
      :header="ctxMenu.header"
      :quick-actions="ctxMenu.quickActions"
      :items="ctxMenu.items"
      @close="closeContextMenu"
    />
  </div>
</template>

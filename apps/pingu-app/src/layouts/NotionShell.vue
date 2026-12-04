<script setup lang="ts">
import { onMounted, onUnmounted, ref, watch } from "vue";
import { useRouter } from "vue-router";
import {
  api,
  docRefToPath,
  type DocRef,
  type ErpUiModule,
  type TrashItemDto,
} from "@pingu/core-contracts";
import {
  QuickFindDialog,
  SidebarNav,
  TopBar,
  TrashDialog,
  usePageShell,
} from "@pingu/design-system";

const props = defineProps<{
  modules: ErpUiModule[];
}>();

const router = useRouter();
const { state, refreshSidebar } = usePageShell();

const sidebarCollapsed = ref(false);
const recentByModule = ref<Record<string, DocRef[]>>({});
const menuOpen = ref(false);

const quickFindOpen = ref(false);
const quickFindResults = ref<DocRef[]>([]);

const trashOpen = ref(false);
const trashItems = ref<TrashItemDto[]>([]);

async function loadRecent() {
  const entries = await Promise.all(
    props.modules.map(async (m) => [m.id, await m.listRecent()] as const),
  );
  recentByModule.value = Object.fromEntries(entries);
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

watch(() => state.sidebarRefreshTick, loadRecent);

onMounted(() => {
  loadRecent();
  window.addEventListener("keydown", onGlobalKeydown);
});

onUnmounted(() => {
  window.removeEventListener("keydown", onGlobalKeydown);
});
</script>

<template>
  <div class="h-screen w-screen overflow-hidden flex bg-pc-bg text-pc-text">
    <SidebarNav
      :modules="modules"
      :recent-by-module="recentByModule"
      :collapsed="sidebarCollapsed"
      @toggle-collapse="sidebarCollapsed = !sidebarCollapsed"
      @open-quick-find="quickFindOpen = true"
      @open-trash="openTrash"
      @created="loadRecent"
    />

    <div class="flex-1 min-w-0 flex flex-col h-full">
      <TopBar
        :breadcrumbs="state.breadcrumbs"
        :sidebar-collapsed="sidebarCollapsed"
        :save-status="state.saveStatus"
        @expand-sidebar="sidebarCollapsed = false"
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
  </div>
</template>

<script setup lang="ts">
import { ref } from "vue";
import { RouterLink, useRoute, useRouter } from "vue-router";
import {
  docRefToPath,
  type DocRef,
  type ErpUiModule,
} from "@pingu/core-contracts";

const props = defineProps<{
  modules: ErpUiModule[];
  recentByModule: Record<string, DocRef[]>;
  collapsed: boolean;
}>();

const emit = defineEmits<{
  (e: "toggle-collapse"): void;
  (e: "open-quick-find"): void;
  (e: "open-trash"): void;
  (e: "created", path: string): void;
}>();

const route = useRoute();
const router = useRouter();

const expanded = ref<Record<string, boolean>>({
  quotations: true,
  sales: true,
  catalog: false,
  contacts: false,
});

function toggleExpand(id: string) {
  expanded.value[id] = !expanded.value[id];
}

async function runQuickCreate(mod: ErpUiModule) {
  const first = mod.createActions[0];
  if (!first) return;
  const path = await first.run();
  expanded.value[mod.id] = true;
  emit("created", path);
  await router.push(path);
}

function isModuleActive(mod: ErpUiModule): boolean {
  return route.path === mod.basePath || route.path.startsWith(mod.basePath + "/");
}

function recentDocsForModule(moduleId: string): DocRef[] {
  return [...(props.recentByModule[moduleId] || [])]
    .sort((a, b) => b.updatedAt - a.updatedAt)
    .slice(0, 5);
}
</script>

<template>
  <aside
    v-if="!collapsed"
    class="w-[248px] shrink-0 h-full bg-pc-sidebar border-r border-pc-border flex flex-col select-none text-[13px]"
  >
    <!-- Workspace Header -->
    <div class="h-11 px-3 flex items-center justify-between border-b border-pc-border/60">
      <RouterLink
        to="/"
        class="flex items-center gap-2 font-semibold text-pc-text truncate hover:bg-pc-hover px-1.5 py-1 rounded-[6px] transition-colors"
      >
        <span class="text-base leading-none">🐧</span>
        <span class="truncate">PinguCotization</span>
      </RouterLink>
      <button
        type="button"
        title="Contraer barra lateral"
        @click="emit('toggle-collapse')"
        class="w-6 h-6 flex items-center justify-center rounded-[5px] text-pc-muted hover:bg-pc-hover hover:text-pc-text cursor-pointer"
      >
        «
      </button>
    </div>

    <!-- Top Actions (Notion Quick Find / Updates / Settings) -->
    <div class="px-2 py-2 flex flex-col gap-0.5">
      <button
        type="button"
        @click="emit('open-quick-find')"
        class="flex items-center justify-between px-2 py-1.5 rounded-[6px] text-pc-muted hover:bg-pc-hover hover:text-pc-text transition-colors cursor-pointer"
      >
        <span class="flex items-center gap-2">
          <span>🔍</span>
          <span>Búsqueda rápida</span>
        </span>
        <kbd class="text-[10px] text-pc-faint bg-pc-bg border border-pc-border px-1.5 py-0.5 rounded">
          Ctrl+K
        </kbd>
      </button>

      <RouterLink
        to="/"
        class="flex items-center gap-2 px-2 py-1.5 rounded-[6px] transition-colors"
        :class="route.path === '/' ? 'bg-pc-active text-pc-text font-medium' : 'text-pc-muted hover:bg-pc-hover hover:text-pc-text'"
      >
        <span>🏠</span>
        <span>Inicio</span>
      </RouterLink>

      <RouterLink
        to="/configuracion"
        class="flex items-center gap-2 px-2 py-1.5 rounded-[6px] transition-colors"
        :class="route.path === '/configuracion' ? 'bg-pc-active text-pc-text font-medium' : 'text-pc-muted hover:bg-pc-hover hover:text-pc-text'"
      >
        <span>⚙️</span>
        <span>Configuración</span>
      </RouterLink>
    </div>

    <!-- Modules (Notion WORKSPACE section) -->
    <div class="flex-1 overflow-y-auto px-2 py-2">
      <div class="px-2 pb-1 text-[11px] font-semibold tracking-wider text-pc-faint uppercase">
        Módulos
      </div>

      <div class="flex flex-col gap-0.5">
        <div v-for="mod in props.modules" :key="mod.id">
          <div
            class="group flex items-center gap-1 px-1 py-1 rounded-[6px] transition-colors"
            :class="route.path === mod.basePath ? 'bg-pc-active text-pc-text font-medium' : isModuleActive(mod) ? 'bg-pc-hover/70 text-pc-text' : 'text-pc-text hover:bg-pc-hover'"
          >
            <button
              type="button"
              @click="toggleExpand(mod.id)"
              class="w-5 h-5 flex items-center justify-center rounded text-[10px] text-pc-faint hover:bg-pc-active/60 hover:text-pc-text cursor-pointer shrink-0"
            >
              {{ expanded[mod.id] ? "▾" : "▸" }}
            </button>

            <RouterLink
              :to="mod.basePath"
              class="flex-1 min-w-0 flex items-center gap-2 py-0.5 truncate"
            >
              <span class="shrink-0 leading-none">{{ mod.icon }}</span>
              <span class="truncate font-medium">{{ mod.name }}</span>
            </RouterLink>

            <button
              v-if="mod.createActions.length > 0"
              type="button"
              :title="`Nuevo ${mod.mainDocument.singular}`"
              @click.stop="runQuickCreate(mod)"
              class="opacity-0 group-hover:opacity-100 w-5 h-5 flex items-center justify-center rounded text-pc-muted hover:bg-pc-active hover:text-pc-text transition-opacity cursor-pointer shrink-0"
            >
              +
            </button>
          </div>

          <!-- Expanded Recent Documents -->
          <div v-if="expanded[mod.id]" class="pl-5 pr-1 py-0.5 flex flex-col gap-0.5">
            <RouterLink
              v-for="doc in recentDocsForModule(mod.id)"
              :key="doc.id"
              :to="docRefToPath(doc)"
              class="flex items-center gap-2 px-2 py-1 rounded-[5px] text-xs transition-colors truncate"
              :class="route.path === docRefToPath(doc) ? 'bg-pc-active text-pc-text font-medium' : 'text-pc-muted hover:bg-pc-hover hover:text-pc-text'"
            >
              <span class="shrink-0 leading-none">{{ doc.icon || "📄" }}</span>
              <span class="truncate">{{ doc.title }}</span>
            </RouterLink>
            <div
              v-if="(props.recentByModule[mod.id] || []).length === 0"
              class="px-2 py-1 text-[11px] text-pc-faint italic"
            >
              Sin documentos aún
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- Bottom Footer -->
    <div class="px-2 py-2 border-t border-pc-border/60 flex flex-col gap-0.5">
      <button
        type="button"
        @click="emit('open-trash')"
        class="flex items-center gap-2 px-2 py-1.5 rounded-[6px] text-pc-muted hover:bg-pc-hover hover:text-pc-text transition-colors cursor-pointer"
      >
        <span>🗑️</span>
        <span>Papelera</span>
      </button>
    </div>
  </aside>
</template>

<script setup lang="ts">
import { ref } from "vue";
import { RouterLink, useRoute, useRouter } from "vue-router";
import {
  docRefToPath,
  type DocRef,
  type ErpUiModule,
} from "@pingu/core-contracts";
import {
  useContextMenu,
  type ContextMenuEntry,
  type ContextMenuItem,
} from "../composables/useContextMenu";
import { useDocumentActions } from "../composables/useDocumentActions";
import { useTheme } from "../composables/useTheme";

const props = withDefaults(
  defineProps<{
    modules: ErpUiModule[];
    recentByModule: Record<string, DocRef[]>;
    collapsed: boolean;
    peekOpen?: boolean;
    mobile?: boolean;
    mobileOpen?: boolean;
  }>(),
  {
    peekOpen: false,
    mobile: false,
    mobileOpen: false,
  },
);

const emit = defineEmits<{
  (e: "toggle-collapse"): void;
  (e: "close-mobile"): void;
  (e: "open-quick-find"): void;
  (e: "open-trash"): void;
  (e: "created", path: string): void;
  (e: "changed"): void;
  (e: "peek-enter"): void;
  (e: "peek-leave"): void;
  (e: "quick-new-doc"): void;
}>();

const route = useRoute();
const router = useRouter();
const { openContextMenu } = useContextMenu();
const { openDocumentContextMenu } = useDocumentActions({
  onChanged: () => emit("changed"),
});
const { resolvedMode, toggleDarkLight } = useTheme();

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
  if (props.mobile) emit("close-mobile");
  await router.push(path);
}

async function runDefaultQuickCreate() {
  const firstMod = props.modules.find((m) => m.createActions.length > 0);
  if (firstMod) {
    await runQuickCreate(firstMod);
  } else {
    emit("quick-new-doc");
  }
}

function isModuleActive(mod: ErpUiModule): boolean {
  return route.path === mod.basePath || route.path.startsWith(mod.basePath + "/");
}

function recentDocsForModule(moduleId: string): DocRef[] {
  return [...(props.recentByModule[moduleId] || [])]
    .sort((a, b) => b.updatedAt - a.updatedAt)
    .slice(0, 5);
}

async function runCreateAction(
  mod: ErpUiModule,
  run: () => Promise<string>,
) {
  const path = await run();
  expanded.value[mod.id] = true;
  emit("created", path);
  await router.push(path);
}

function onModuleContextMenu(event: MouseEvent, mod: ErpUiModule) {
  const quickActions: ContextMenuItem[] = [
    {
      label: `Ver ${mod.name}`,
      icon: "👁️",
      shortcut: "Enter",
      onSelect: async () => {
        await router.push(mod.basePath);
      },
    },
  ];
  if (mod.createActions[0]) {
    const first = mod.createActions[0];
    quickActions.push({
      label: `Crear: ${first.label}`,
      icon: "➕",
      onSelect: () => runCreateAction(mod, first.run),
    });
  }
  quickActions.push({
    label: expanded.value[mod.id] ? "Contraer recientes" : "Expandir recientes",
    icon: expanded.value[mod.id] ? "📁" : "📂",
    onSelect: () => toggleExpand(mod.id),
  });

  const entries: ContextMenuEntry[] = mod.createActions.map((act) => ({
    label: `Crear: ${act.label}`,
    icon: act.icon || "➕",
    onSelect: () => runCreateAction(mod, act.run),
  }));

  openContextMenu(event, entries, {
    header: `${mod.icon} ${mod.name}`,
    quickActions,
  });
}

function onDocContextMenu(event: MouseEvent, _mod: ErpUiModule, doc: DocRef) {
  openDocumentContextMenu(event, doc);
}
</script>

<template>
  <!-- Docked Sidebar (desktop normal mode) -->
  <aside
    v-if="!mobile && !collapsed"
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

    <!-- Top Actions (Notion Quick Find / Inicio / Settings) -->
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
            @contextmenu.prevent="onModuleContextMenu($event, mod)"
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
              <span class="truncate font-semibold">{{ mod.name }}</span>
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
          <div
            v-if="expanded[mod.id]"
            class="ml-[33px] pl-2.5 pr-1 my-0.5 py-0.5 border-l border-pc-border/80 flex flex-col gap-0.5"
          >
            <RouterLink
              v-for="doc in recentDocsForModule(mod.id)"
              :key="doc.id"
              :to="docRefToPath(doc)"
              @contextmenu.prevent="onDocContextMenu($event, mod, doc)"
              class="relative min-w-0 flex items-center gap-1.5 px-2 py-1 rounded-[5px] text-[12px] transition-colors before:content-[''] before:absolute before:-left-2.5 before:top-1/2 before:w-2 before:h-px before:bg-pc-border/80"
              :class="
                route.path === docRefToPath(doc)
                  ? 'bg-pc-active text-pc-text font-medium before:bg-pc-accent-strong'
                  : 'text-pc-muted hover:bg-pc-hover hover:text-pc-text hover:before:bg-pc-accent'
              "
            >
              <span class="text-[11px] opacity-85 shrink-0 leading-none">{{ doc.icon || "📄" }}</span>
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
    <div class="px-2 py-2 border-t border-pc-border/60 flex items-center justify-between gap-1">
      <button
        type="button"
        @click="emit('open-trash')"
        class="flex-1 flex items-center gap-2 px-2 py-1.5 rounded-[6px] text-pc-muted hover:bg-pc-hover hover:text-pc-text transition-colors cursor-pointer"
      >
        <span>🗑️</span>
        <span>Papelera</span>
      </button>

      <button
        type="button"
        :title="resolvedMode === 'dark' ? 'Cambiar a modo claro' : 'Cambiar a modo oscuro'"
        @click="toggleDarkLight"
        class="w-7 h-7 flex items-center justify-center rounded-[6px] text-pc-muted hover:bg-pc-hover hover:text-pc-text transition-colors cursor-pointer shrink-0"
      >
        {{ resolvedMode === "dark" ? "☀️" : "🌙" }}
      </button>
    </div>
  </aside>

  <!-- Floating Hover-Peek Sidebar (Notion style when collapsed on desktop) -->
  <Transition name="pc-peek">
    <aside
      v-if="!mobile && collapsed && peekOpen"
      @mouseenter="emit('peek-enter')"
      @mouseleave="emit('peek-leave')"
      class="pc-no-print fixed left-2 top-[50px] bottom-3 w-[272px] z-40 rounded-[14px] bg-pc-sidebar/96 backdrop-blur-xl border border-pc-border shadow-2xl flex flex-col select-none text-[13px] overflow-hidden"
    >
      <!-- Top Search Pill & Quick Action Icons -->
      <div class="px-2.5 pt-2.5 pb-2 flex items-center gap-1.5">
        <button
          type="button"
          @click="emit('open-quick-find')"
          class="flex-1 min-w-0 flex items-center justify-between gap-2 px-2.5 py-1.5 rounded-[8px] bg-pc-bg/75 border border-pc-border hover:border-pc-accent/70 text-pc-muted hover:text-pc-text text-xs transition-colors cursor-pointer"
        >
          <span class="truncate">Buscar…</span>
          <kbd class="text-[10px] text-pc-faint bg-pc-sidebar border border-pc-border px-1.5 py-0.5 rounded shrink-0">
            Ctrl+K
          </kbd>
        </button>

        <button
          type="button"
          title="Nueva cotización"
          @click="runDefaultQuickCreate"
          class="w-7 h-7 flex items-center justify-center rounded-[7px] text-pc-muted hover:bg-pc-hover hover:text-pc-text transition-colors cursor-pointer shrink-0"
        >
          ✏️
        </button>

        <button
          type="button"
          title="Fijar barra lateral"
          @click="emit('toggle-collapse')"
          class="w-7 h-7 flex items-center justify-center rounded-[7px] text-pc-muted hover:bg-pc-hover hover:text-pc-text transition-colors cursor-pointer shrink-0 text-xs font-semibold"
        >
          ⇥
        </button>
      </div>

      <!-- Quick Pill Row (Inicio + Settings + Trash icons) -->
      <div class="px-2.5 pb-2 flex items-center gap-1.5 border-b border-pc-border/60">
        <RouterLink
          to="/"
          class="flex items-center gap-1.5 px-3 py-1 rounded-full text-xs transition-colors"
          :class="
            route.path === '/'
              ? 'bg-pc-active text-pc-text font-semibold shadow-2xs'
              : 'bg-pc-bg/60 text-pc-text hover:bg-pc-hover'
          "
        >
          <span>🏠</span>
          <span>Inicio</span>
        </RouterLink>

        <RouterLink
          to="/configuracion"
          title="Configuración"
          class="w-7 h-7 flex items-center justify-center rounded-full transition-colors"
          :class="
            route.path === '/configuracion'
              ? 'bg-pc-active text-pc-text'
              : 'text-pc-muted hover:bg-pc-hover hover:text-pc-text'
          "
        >
          ⚙️
        </RouterLink>

        <button
          type="button"
          title="Papelera"
          @click="emit('open-trash')"
          class="w-7 h-7 flex items-center justify-center rounded-full text-pc-muted hover:bg-pc-hover hover:text-pc-text transition-colors cursor-pointer"
        >
          🗑️
        </button>
      </div>

      <!-- Scrollable Modules & Recent Docs Tree -->
      <div class="flex-1 overflow-y-auto px-2 py-2">
        <div class="px-2 pb-1 text-[11px] font-semibold tracking-wider text-pc-faint uppercase">
          Espacio de trabajo
        </div>

        <div class="flex flex-col gap-0.5">
          <div v-for="mod in props.modules" :key="'peek-' + mod.id">
            <div
              @contextmenu.prevent="onModuleContextMenu($event, mod)"
              class="group flex items-center gap-1 px-1 py-1 rounded-[7px] transition-colors"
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

            <div
              v-if="expanded[mod.id]"
              class="ml-[33px] pl-2.5 pr-1 my-0.5 py-0.5 border-l border-pc-border/80 flex flex-col gap-0.5"
            >
              <RouterLink
                v-for="doc in recentDocsForModule(mod.id)"
                :key="'peek-doc-' + doc.id"
                :to="docRefToPath(doc)"
                @contextmenu.prevent="onDocContextMenu($event, mod, doc)"
                class="relative min-w-0 flex items-center gap-1.5 px-2 py-1 rounded-[6px] text-[12px] transition-colors before:content-[''] before:absolute before:-left-2.5 before:top-1/2 before:w-2 before:h-px before:bg-pc-border/80"
                :class="
                  route.path === docRefToPath(doc)
                    ? 'bg-pc-active text-pc-text font-medium before:bg-pc-accent-strong'
                    : 'text-pc-muted hover:bg-pc-hover hover:text-pc-text hover:before:bg-pc-accent'
                "
              >
                <span class="text-[11px] opacity-85 shrink-0 leading-none">{{ doc.icon || "📄" }}</span>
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

      <!-- Bottom Workspace Footer -->
      <div class="px-3 py-2 border-t border-pc-border/70 flex items-center justify-between gap-2 bg-pc-sidebar/80">
        <RouterLink
          to="/"
          class="flex items-center gap-2 min-w-0 hover:opacity-85 transition-opacity"
        >
          <span class="w-5 h-5 rounded-[5px] bg-pc-accent-soft text-pc-accent-strong font-bold text-[11px] inline-flex items-center justify-center shrink-0">
            P
          </span>
          <span class="text-xs font-semibold text-pc-text truncate">PinguCotization</span>
        </RouterLink>

        <div class="flex items-center gap-1 shrink-0">
          <button
            type="button"
            :title="resolvedMode === 'dark' ? 'Cambiar a modo claro' : 'Cambiar a modo oscuro'"
            @click="toggleDarkLight"
            class="w-6 h-6 flex items-center justify-center rounded-[6px] text-pc-muted hover:bg-pc-hover hover:text-pc-text transition-colors cursor-pointer"
          >
            {{ resolvedMode === "dark" ? "☀️" : "🌙" }}
          </button>
          <button
            type="button"
            title="Fijar barra lateral"
            @click="emit('toggle-collapse')"
            class="w-6 h-6 flex items-center justify-center rounded-[6px] text-pc-muted hover:bg-pc-hover hover:text-pc-text transition-colors cursor-pointer text-xs font-semibold"
          >
            ⇥
          </button>
        </div>
      </div>
    </aside>
  </Transition>

  <!-- Mobile Slide-Over Drawer -->
  <Transition name="pc-fade">
    <div
      v-if="mobile && mobileOpen"
      class="pc-no-print fixed inset-0 z-40 bg-black/45 backdrop-blur-[1px]"
      @click="emit('close-mobile')"
    />
  </Transition>

  <Transition name="pc-drawer">
    <aside
      v-if="mobile && mobileOpen"
      class="pc-no-print fixed inset-y-0 left-0 z-50 w-[82vw] max-w-[300px] bg-pc-sidebar border-r border-pc-border shadow-2xl flex flex-col select-none text-[14px]"
    >
      <div class="h-12 px-3.5 flex items-center justify-between border-b border-pc-border/60 shrink-0">
        <RouterLink
          to="/"
          @click="emit('close-mobile')"
          class="flex items-center gap-2 font-semibold text-pc-text truncate px-1 py-1 rounded-[6px]"
        >
          <span class="text-lg leading-none">🐧</span>
          <span class="truncate">PinguCotization</span>
        </RouterLink>
        <button
          type="button"
          title="Cerrar menú"
          @click="emit('close-mobile')"
          class="w-8 h-8 flex items-center justify-center rounded-[7px] text-pc-muted hover:bg-pc-hover hover:text-pc-text cursor-pointer"
        >
          ✕
        </button>
      </div>

      <div class="px-2.5 py-2 flex flex-col gap-0.5 shrink-0">
        <button
          type="button"
          @click="emit('close-mobile'); emit('open-quick-find')"
          class="flex items-center gap-2.5 px-2.5 py-2 rounded-[7px] text-pc-muted hover:bg-pc-hover hover:text-pc-text transition-colors cursor-pointer"
        >
          <span>🔍</span>
          <span>Búsqueda rápida</span>
        </button>

        <RouterLink
          to="/"
          @click="emit('close-mobile')"
          class="flex items-center gap-2.5 px-2.5 py-2 rounded-[7px] transition-colors"
          :class="route.path === '/' ? 'bg-pc-active text-pc-text font-medium' : 'text-pc-muted hover:bg-pc-hover hover:text-pc-text'"
        >
          <span>🏠</span>
          <span>Inicio</span>
        </RouterLink>

        <RouterLink
          to="/configuracion"
          @click="emit('close-mobile')"
          class="flex items-center gap-2.5 px-2.5 py-2 rounded-[7px] transition-colors"
          :class="route.path === '/configuracion' ? 'bg-pc-active text-pc-text font-medium' : 'text-pc-muted hover:bg-pc-hover hover:text-pc-text'"
        >
          <span>⚙️</span>
          <span>Configuración</span>
        </RouterLink>
      </div>

      <div class="flex-1 overflow-y-auto px-2.5 py-2">
        <div class="px-2 pb-1 text-[11px] font-semibold tracking-wider text-pc-faint uppercase">
          Módulos
        </div>

        <div class="flex flex-col gap-0.5">
          <div v-for="mod in props.modules" :key="'mob-' + mod.id">
            <div
              class="flex items-center gap-1 px-1 py-1 rounded-[7px] transition-colors"
              :class="route.path === mod.basePath ? 'bg-pc-active text-pc-text font-medium' : isModuleActive(mod) ? 'bg-pc-hover/70 text-pc-text' : 'text-pc-text hover:bg-pc-hover'"
            >
              <button
                type="button"
                @click="toggleExpand(mod.id)"
                class="w-7 h-7 flex items-center justify-center rounded text-xs text-pc-faint hover:bg-pc-active/60 hover:text-pc-text cursor-pointer shrink-0"
              >
                {{ expanded[mod.id] ? "▾" : "▸" }}
              </button>

              <RouterLink
                :to="mod.basePath"
                @click="emit('close-mobile')"
                class="flex-1 min-w-0 flex items-center gap-2 py-1 truncate"
              >
                <span class="shrink-0 leading-none">{{ mod.icon }}</span>
                <span class="truncate font-medium">{{ mod.name }}</span>
              </RouterLink>

              <button
                v-if="mod.createActions.length > 0"
                type="button"
                :title="`Nuevo ${mod.mainDocument.singular}`"
                @click.stop="runQuickCreate(mod)"
                class="w-7 h-7 flex items-center justify-center rounded text-pc-muted hover:bg-pc-active hover:text-pc-text cursor-pointer shrink-0 font-semibold"
              >
                +
              </button>
            </div>

            <div
              v-if="expanded[mod.id]"
              class="ml-[42px] pl-3 pr-1 my-0.5 py-0.5 border-l border-pc-border/80 flex flex-col gap-0.5"
            >
              <RouterLink
                v-for="doc in recentDocsForModule(mod.id)"
                :key="'mob-doc-' + doc.id"
                :to="docRefToPath(doc)"
                @click="emit('close-mobile')"
                class="relative min-w-0 flex items-center gap-2 px-2.5 py-1.5 rounded-[6px] text-[13px] transition-colors before:content-[''] before:absolute before:-left-3 before:top-1/2 before:w-2.5 before:h-px before:bg-pc-border/80"
                :class="
                  route.path === docRefToPath(doc)
                    ? 'bg-pc-active text-pc-text font-medium before:bg-pc-accent-strong'
                    : 'text-pc-muted hover:bg-pc-hover hover:text-pc-text hover:before:bg-pc-accent'
                "
              >
                <span class="text-[12px] opacity-85 shrink-0 leading-none">{{ doc.icon || "📄" }}</span>
                <span class="truncate">{{ doc.title }}</span>
              </RouterLink>
              <div
                v-if="(props.recentByModule[mod.id] || []).length === 0"
                class="px-2.5 py-1 text-xs text-pc-faint italic"
              >
                Sin documentos aún
              </div>
            </div>
          </div>
        </div>
      </div>

      <div class="px-3 py-2.5 border-t border-pc-border/60 flex items-center justify-between gap-2 shrink-0">
        <button
          type="button"
          @click="emit('close-mobile'); emit('open-trash')"
          class="flex-1 flex items-center gap-2 px-2.5 py-2 rounded-[7px] text-pc-muted hover:bg-pc-hover hover:text-pc-text transition-colors cursor-pointer"
        >
          <span>🗑️</span>
          <span>Papelera</span>
        </button>

        <button
          type="button"
          :title="resolvedMode === 'dark' ? 'Cambiar a modo claro' : 'Cambiar a modo oscuro'"
          @click="toggleDarkLight"
          class="w-9 h-9 flex items-center justify-center rounded-[7px] text-pc-muted hover:bg-pc-hover hover:text-pc-text transition-colors cursor-pointer shrink-0"
        >
          {{ resolvedMode === "dark" ? "☀️" : "🌙" }}
        </button>
      </div>
    </aside>
  </Transition>
</template>

<style scoped>
.pc-peek-enter-active,
.pc-peek-leave-active {
  transition: opacity 150ms ease, transform 170ms cubic-bezier(0.16, 1, 0.3, 1);
}

.pc-peek-enter-from,
.pc-peek-leave-to {
  opacity: 0;
  transform: translateX(-12px);
}

.pc-fade-enter-active,
.pc-fade-leave-active {
  transition: opacity 180ms ease;
}
.pc-fade-enter-from,
.pc-fade-leave-to {
  opacity: 0;
}

.pc-drawer-enter-active,
.pc-drawer-leave-active {
  transition: transform 220ms cubic-bezier(0.16, 1, 0.3, 1);
}
.pc-drawer-enter-from,
.pc-drawer-leave-to {
  transform: translateX(-100%);
}
</style>

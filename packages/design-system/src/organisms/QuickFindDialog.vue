<script setup lang="ts">
import { computed, nextTick, ref, watch } from "vue";
import type { DocRef } from "@pingu/core-contracts";

const props = defineProps<{
  open: boolean;
  results: DocRef[];
}>();

const emit = defineEmits<{
  (e: "close"): void;
  (e: "search", query: string): void;
  (e: "select", doc: DocRef): void;
}>();

const query = ref("");
const activeIdx = ref(0);
const inputEl = ref<HTMLInputElement | null>(null);

watch(
  () => props.open,
  async (val) => {
    if (val) {
      query.value = "";
      activeIdx.value = 0;
      emit("search", "");
      await nextTick();
      inputEl.value?.focus();
    }
  },
);

watch(query, (q) => {
  activeIdx.value = 0;
  emit("search", q);
});

const MODULE_LABELS: Record<string, string> = {
  quotations: "Cotizaciones",
  sales: "Ventas",
  catalog: "Catálogo",
  contacts: "Contactos",
  tasks: "Tareas",
  files: "Archivos",
};

const grouped = computed(() => {
  const map = new Map<string, DocRef[]>();
  for (const r of props.results) {
    const arr = map.get(r.module) ?? [];
    arr.push(r);
    map.set(r.module, arr);
  }
  return Array.from(map.entries()).map(([module, items]) => ({
    module,
    label: MODULE_LABELS[module] ?? module,
    items,
  }));
});

function onKeydown(e: KeyboardEvent) {
  if (e.key === "Escape") {
    emit("close");
    return;
  }
  if (props.results.length === 0) return;
  if (e.key === "ArrowDown") {
    e.preventDefault();
    activeIdx.value = (activeIdx.value + 1) % props.results.length;
  } else if (e.key === "ArrowUp") {
    e.preventDefault();
    activeIdx.value =
      (activeIdx.value - 1 + props.results.length) % props.results.length;
  } else if (e.key === "Enter") {
    e.preventDefault();
    const chosen = props.results[activeIdx.value];
    if (chosen) emit("select", chosen);
  }
}
</script>

<template>
  <Teleport to="body">
    <div
      v-if="open"
      class="fixed inset-0 z-50 bg-black/25 flex items-start justify-center pt-4 sm:pt-[12vh] px-3 sm:px-4"
      @click.self="emit('close')"
      @keydown="onKeydown"
    >
      <div class="w-full max-w-[580px] bg-pc-bg border border-pc-border rounded-[10px] shadow-xl overflow-hidden">
        <div class="flex items-center gap-2.5 px-3.5 py-2.5 border-b border-pc-border">
          <span class="text-pc-muted">🔍</span>
          <input
            ref="inputEl"
            v-model="query"
            type="text"
            placeholder="Buscar cotizaciones, notas, productos, contactos..."
            class="flex-1 bg-transparent text-sm text-pc-text placeholder:text-pc-faint outline-none"
          />
          <kbd class="text-[11px] text-pc-faint border border-pc-border rounded px-1.5 py-0.5">
            Esc
          </kbd>
        </div>

        <div class="max-h-[380px] overflow-y-auto p-2">
          <div v-if="results.length === 0" class="py-8 text-center text-sm text-pc-faint">
            No se encontraron documentos
          </div>

          <div v-for="group in grouped" :key="group.module" class="mb-2 last:mb-0">
            <div class="px-2 py-1 text-[11px] font-semibold text-pc-faint uppercase tracking-wider">
              {{ group.label }}
            </div>
            <button
              v-for="doc in group.items"
              :key="doc.module + ':' + doc.id"
              type="button"
              @click="emit('select', doc)"
              class="w-full flex items-center justify-between gap-3 px-2.5 py-1.5 rounded-[6px] text-left text-sm cursor-pointer transition-colors"
              :class="
                results[activeIdx]?.id === doc.id && results[activeIdx]?.module === doc.module
                  ? 'bg-pc-active text-pc-text'
                  : 'text-pc-text hover:bg-pc-hover'
              "
            >
              <span class="flex items-center gap-2 truncate">
                <span class="shrink-0">{{ doc.icon || "📄" }}</span>
                <span class="truncate font-medium">{{ doc.title }}</span>
              </span>
              <span v-if="doc.subtitle" class="text-xs text-pc-faint shrink-0">
                {{ doc.subtitle }}
              </span>
            </button>
          </div>
        </div>
      </div>
    </div>
  </Teleport>
</template>

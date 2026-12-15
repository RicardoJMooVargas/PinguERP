<script setup lang="ts">
import { computed, nextTick, onUnmounted, ref, watch } from "vue";

export interface RelationOption {
  id: string;
  icon?: string;
  title: string;
  subtitle?: string | null;
}

const props = withDefaults(
  defineProps<{
    modelValue?: string | null;
    options: RelationOption[];
    placeholder?: string;
    allowClear?: boolean;
  }>(),
  {
    modelValue: null,
    placeholder: "Seleccionar...",
    allowClear: true,
  },
);

const emit = defineEmits<{
  (e: "update:modelValue", value: string | null): void;
}>();

const open = ref(false);
const search = ref("");
const triggerEl = ref<HTMLElement | null>(null);
const searchInput = ref<HTMLInputElement | null>(null);
const panelStyle = ref<Record<string, string>>({});

const selected = computed(
  () => props.options.find((o) => o.id === props.modelValue) ?? null,
);

const filtered = computed(() => {
  const q = search.value.trim().toLowerCase();
  if (!q) return props.options;
  return props.options.filter(
    (o) =>
      o.title.toLowerCase().includes(q) ||
      (o.subtitle && o.subtitle.toLowerCase().includes(q)),
  );
});

function updatePosition() {
  const el = triggerEl.value;
  if (!el) return;
  const rect = el.getBoundingClientRect();
  const panelWidth = Math.max(268, Math.min(340, rect.width));
  const estHeight = 250;
  const margin = 8;

  const left = Math.min(
    Math.max(margin, rect.left),
    Math.max(margin, window.innerWidth - panelWidth - margin),
  );

  const spaceBelow = window.innerHeight - rect.bottom;
  const openUpwards = spaceBelow < estHeight && rect.top > estHeight;

  if (openUpwards) {
    panelStyle.value = {
      left: `${left}px`,
      bottom: `${window.innerHeight - rect.top + 4}px`,
      width: `${panelWidth}px`,
    };
  } else {
    panelStyle.value = {
      left: `${left}px`,
      top: `${rect.bottom + 4}px`,
      width: `${panelWidth}px`,
    };
  }
}

function toggle() {
  open.value = !open.value;
}

function close() {
  open.value = false;
  search.value = "";
}

function pick(id: string | null) {
  emit("update:modelValue", id);
  close();
}

function onKeydown(e: KeyboardEvent) {
  if (e.key === "Escape") {
    e.preventDefault();
    close();
  }
}

watch(open, async (isOpen) => {
  if (isOpen) {
    updatePosition();
    window.addEventListener("resize", updatePosition);
    window.addEventListener("scroll", updatePosition, true);
    window.addEventListener("keydown", onKeydown);
    await nextTick();
    searchInput.value?.focus();
  } else {
    window.removeEventListener("resize", updatePosition);
    window.removeEventListener("scroll", updatePosition, true);
    window.removeEventListener("keydown", onKeydown);
  }
});

onUnmounted(() => {
  window.removeEventListener("resize", updatePosition);
  window.removeEventListener("scroll", updatePosition, true);
  window.removeEventListener("keydown", onKeydown);
});
</script>

<template>
  <div class="relative inline-block w-full">
    <button
      ref="triggerEl"
      type="button"
      @click="toggle"
      class="w-full flex items-center justify-between gap-2 px-2 py-1 rounded-[6px] text-sm hover:bg-pc-hover/70 transition-colors text-left cursor-pointer"
    >
      <span v-if="selected" class="flex items-center gap-1.5 truncate text-pc-text">
        <span>{{ selected.icon || "📄" }}</span>
        <span class="truncate font-medium">{{ selected.title }}</span>
      </span>
      <span v-else class="text-pc-faint truncate">{{ placeholder }}</span>
      <span class="text-[10px] text-pc-faint shrink-0">▾</span>
    </button>

    <Teleport to="body">
      <div v-if="open" class="fixed inset-0 z-40" @mousedown="close" />
      <div
        v-if="open"
        :style="panelStyle"
        @mousedown.stop
        class="fixed z-50 bg-pc-bg border border-pc-border rounded-[10px] shadow-xl p-1.5"
      >
        <input
          ref="searchInput"
          v-model="search"
          type="text"
          placeholder="Buscar..."
          class="w-full px-2 py-1 mb-1.5 text-xs bg-pc-sidebar rounded-[6px] outline-none"
        />
        <div class="max-h-56 overflow-y-auto flex flex-col gap-0.5">
          <button
            v-if="allowClear && modelValue"
            type="button"
            @click="pick(null)"
            class="px-2 py-1 text-xs text-pc-muted hover:bg-pc-hover rounded-[5px] text-left cursor-pointer"
          >
            ✕ Quitar vínculo
          </button>
          <button
            v-for="opt in filtered"
            :key="opt.id"
            type="button"
            @click="pick(opt.id)"
            class="flex items-center justify-between gap-2 px-2 py-1.5 rounded-[5px] hover:bg-pc-hover text-left text-xs cursor-pointer"
            :class="
              opt.id === modelValue
                ? 'bg-pc-accent-soft text-pc-accent-strong'
                : 'text-pc-text'
            "
          >
            <span class="flex items-center gap-1.5 truncate">
              <span>{{ opt.icon || "📄" }}</span>
              <span class="truncate font-medium">{{ opt.title }}</span>
            </span>
            <span v-if="opt.subtitle" class="text-[11px] text-pc-faint shrink-0">
              {{ opt.subtitle }}
            </span>
          </button>
          <div v-if="filtered.length === 0" class="px-2 py-2 text-xs text-pc-faint text-center">
            Sin resultados
          </div>
        </div>
      </div>
    </Teleport>
  </div>
</template>

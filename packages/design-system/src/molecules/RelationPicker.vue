<script setup lang="ts">
import { computed, ref } from "vue";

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

const selected = computed(() =>
  props.options.find((o) => o.id === props.modelValue) ?? null,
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

function pick(id: string | null) {
  emit("update:modelValue", id);
  open.value = false;
  search.value = "";
}
</script>

<template>
  <div class="relative inline-block w-full">
    <button
      type="button"
      @click="open = !open"
      class="w-full flex items-center justify-between gap-2 px-2 py-1 rounded-[6px] text-sm hover:bg-pc-hover/70 transition-colors text-left cursor-pointer"
    >
      <span v-if="selected" class="flex items-center gap-1.5 truncate text-pc-text">
        <span>{{ selected.icon || "📄" }}</span>
        <span class="truncate font-medium">{{ selected.title }}</span>
      </span>
      <span v-else class="text-pc-faint truncate">{{ placeholder }}</span>
      <span class="text-[10px] text-pc-faint shrink-0">▾</span>
    </button>

    <div v-if="open" class="fixed inset-0 z-30" @click="open = false" />
    <div
      v-if="open"
      class="absolute left-0 top-full mt-1 z-40 w-[260px] bg-pc-bg border border-pc-border rounded-[8px] shadow-md p-1.5"
    >
      <input
        v-model="search"
        type="text"
        placeholder="Buscar..."
        autofocus
        class="w-full px-2 py-1 mb-1 text-xs bg-pc-sidebar rounded-[5px] outline-none border border-pc-border focus:border-pc-accent"
      />
      <div class="max-h-48 overflow-y-auto flex flex-col gap-0.5">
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
          class="flex items-center justify-between gap-2 px-2 py-1 rounded-[5px] hover:bg-pc-hover text-left text-xs cursor-pointer"
          :class="opt.id === modelValue ? 'bg-pc-accent-soft text-pc-accent-strong' : 'text-pc-text'"
        >
          <span class="flex items-center gap-1.5 truncate">
            <span>{{ opt.icon || "📄" }}</span>
            <span class="truncate font-medium">{{ opt.title }}</span>
          </span>
          <span v-if="opt.subtitle" class="text-[11px] text-pc-faint shrink-0">{{ opt.subtitle }}</span>
        </button>
        <div v-if="filtered.length === 0" class="px-2 py-2 text-xs text-pc-faint text-center">
          Sin resultados
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref } from "vue";
import { RouterLink } from "vue-router";
import type { DocRef } from "@pingu/core-contracts";
import PcBadge from "../atoms/PcBadge.vue";
import { useDocumentActions } from "../composables/useDocumentActions";

export interface ModuleHomeGroupItem {
  id: string;
  icon: string;
  title: string;
  meta?: string;
  badge?: string;
  badgeTone?: "blue" | "green" | "amber" | "red" | "neutral";
  to: string;
  docRef?: DocRef;
}

export interface ModuleHomeGroup {
  key: string;
  title: string;
  items: ModuleHomeGroupItem[];
}

withDefaults(
  defineProps<{
    icon: string;
    title: string;
    description: string;
    groups: ModuleHomeGroup[];
  }>(),
  {},
);

const emit = defineEmits<{
  (e: "changed"): void;
}>();

const viewMode = ref<"grouped" | "table">("grouped");
const { openDocumentContextMenu } = useDocumentActions({
  onChanged: () => emit("changed"),
});

function onItemMenu(event: MouseEvent, item: ModuleHomeGroupItem) {
  if (!item.docRef) return;
  openDocumentContextMenu(event, item.docRef);
}
</script>

<template>
  <div class="max-w-[980px] mx-auto px-4 sm:px-8 py-5 sm:py-10">
    <!-- Notion Page Header -->
    <div class="mb-6 sm:mb-7">
      <div class="text-[38px] sm:text-[52px] leading-none mb-2.5 sm:mb-3 select-none">{{ icon }}</div>
      <div class="flex flex-wrap items-end justify-between gap-3 sm:gap-4">
        <div>
          <h1 class="text-2xl sm:text-3xl font-bold tracking-tight text-pc-text">{{ title }}</h1>
          <p class="text-sm text-pc-muted mt-1">{{ description }}</p>
        </div>

        <div class="flex items-center gap-2">
          <div class="inline-flex bg-pc-sidebar p-0.5 rounded-[7px] border border-pc-border">
            <button
              type="button"
              @click="viewMode = 'grouped'"
              class="px-2.5 py-1 rounded-[5px] text-xs font-medium transition-colors cursor-pointer"
              :class="viewMode === 'grouped' ? 'bg-pc-bg text-pc-text shadow-xs' : 'text-pc-muted hover:text-pc-text'"
            >
              Agrupado
            </button>
            <button
              type="button"
              @click="viewMode = 'table'"
              class="px-2.5 py-1 rounded-[5px] text-xs font-medium transition-colors cursor-pointer"
              :class="viewMode === 'table' ? 'bg-pc-bg text-pc-text shadow-xs' : 'text-pc-muted hover:text-pc-text'"
            >
              Tabla
            </button>
          </div>
          <slot name="actions" />
        </div>
      </div>
    </div>

    <!-- Optional KPI / Summary Slot -->
    <div v-if="$slots.summary" class="mb-7">
      <slot name="summary" />
    </div>

    <!-- Notion Grouped Columns View -->
    <div
      v-if="viewMode === 'grouped'"
      class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-8"
    >
      <section v-for="group in groups" :key="group.key" class="min-w-0">
        <div class="flex items-center justify-between border-b border-pc-border pb-1.5 mb-2.5">
          <h2 class="text-base font-semibold text-pc-text truncate">
            {{ group.title }}
          </h2>
          <span class="text-xs text-pc-faint tabular-nums">{{ group.items.length }}</span>
        </div>

        <div class="flex flex-col gap-0.5">
          <RouterLink
            v-for="item in group.items"
            :key="item.id"
            :to="item.to"
            @contextmenu="item.docRef ? onItemMenu($event, item) : undefined"
            class="group flex items-center justify-between gap-2 px-2 py-1.5 -mx-2 rounded-[6px] hover:bg-pc-hover transition-colors"
          >
            <span class="flex items-center gap-2 min-w-0">
              <span class="text-base shrink-0 leading-none">{{ item.icon }}</span>
              <span class="text-sm font-medium text-pc-text truncate underline decoration-pc-border group-hover:decoration-pc-accent-strong underline-offset-3">
                {{ item.title }}
              </span>
            </span>

            <span class="flex items-center gap-1.5 shrink-0">
              <PcBadge v-if="item.badge" :tone="item.badgeTone ?? 'neutral'">
                {{ item.badge }}
              </PcBadge>
              <span v-if="item.meta" class="text-xs text-pc-muted tabular-nums">
                {{ item.meta }}
              </span>
              <button
                v-if="item.docRef"
                type="button"
                title="Opciones"
                @click.prevent.stop="onItemMenu($event, item)"
                class="opacity-75 sm:opacity-0 sm:group-hover:opacity-100 px-1.5 py-0.5 rounded text-xs text-pc-faint hover:text-pc-text hover:bg-pc-active/60 transition-opacity cursor-pointer"
              >
                •••
              </button>
              <span v-else class="opacity-75 sm:opacity-0 sm:group-hover:opacity-100 text-xs text-pc-faint transition-opacity">
                •••
              </span>
            </span>
          </RouterLink>

          <div
            v-if="group.items.length === 0"
            class="py-3 text-xs text-pc-faint italic"
          >
            Sin documentos en esta sección
          </div>
        </div>
      </section>
    </div>

    <!-- Table View -->
    <div v-else class="overflow-x-auto">
      <slot name="table" />
    </div>
  </div>
</template>

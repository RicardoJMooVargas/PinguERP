<script setup lang="ts">
import { RouterLink } from "vue-router";
import PcBadge from "../atoms/PcBadge.vue";
import ThemePickerPopover from "../molecules/ThemePickerPopover.vue";

export interface BreadcrumbPart {
  icon?: string;
  label: string;
  to?: string;
}

defineProps<{
  breadcrumbs: BreadcrumbPart[];
  sidebarCollapsed: boolean;
  saveStatus?: "idle" | "saving" | "saved";
}>();

const emit = defineEmits<{
  (e: "expand-sidebar"): void;
  (e: "peek-enter"): void;
  (e: "peek-leave"): void;
}>();
</script>

<template>
  <header class="h-11 px-4 border-b border-pc-border/70 bg-pc-bg flex items-center justify-between gap-4 shrink-0 select-none">
    <div class="flex items-center gap-2 min-w-0">
      <button
        v-if="sidebarCollapsed"
        type="button"
        title="Mostrar barra lateral"
        @click="emit('expand-sidebar')"
        @mouseenter="emit('peek-enter')"
        @mouseleave="emit('peek-leave')"
        class="w-7 h-7 flex items-center justify-center rounded-[6px] text-pc-muted hover:bg-pc-hover hover:text-pc-text cursor-pointer"
      >
        ☰
      </button>

      <nav class="flex items-center gap-1 text-sm min-w-0">
        <template v-for="(part, idx) in breadcrumbs" :key="idx">
          <span v-if="idx > 0" class="text-pc-faint mx-0.5">/</span>
          <RouterLink
            v-if="part.to"
            :to="part.to"
            class="flex items-center gap-1.5 px-1.5 py-0.5 rounded-[5px] text-pc-muted hover:bg-pc-hover hover:text-pc-text truncate transition-colors"
          >
            <span v-if="part.icon" class="leading-none">{{ part.icon }}</span>
            <span class="truncate">{{ part.label }}</span>
          </RouterLink>
          <span v-else class="flex items-center gap-1.5 px-1.5 py-0.5 text-pc-text font-medium truncate">
            <span v-if="part.icon" class="leading-none">{{ part.icon }}</span>
            <span class="truncate">{{ part.label }}</span>
          </span>
        </template>
      </nav>
    </div>

    <div class="flex items-center gap-2.5 shrink-0">
      <span v-if="saveStatus === 'saving'" class="text-xs text-pc-faint">Guardando…</span>
      <span v-else-if="saveStatus === 'saved'" class="text-xs text-pc-faint">Guardado ✓</span>

      <ThemePickerPopover />

      <PcBadge tone="green">
        <span class="w-1.5 h-1.5 rounded-full bg-pc-success inline-block" />
        Local
      </PcBadge>

      <slot name="actions" />
    </div>
  </header>
</template>

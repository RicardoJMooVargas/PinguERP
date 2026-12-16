<script setup lang="ts">
import { computed } from "vue";
import { RouterLink } from "vue-router";
import { formatDateShort, type SyncStatusDto } from "@pingu/core-contracts";
import PcBadge from "../atoms/PcBadge.vue";
import ThemePickerPopover from "../molecules/ThemePickerPopover.vue";

export interface BreadcrumbPart {
  icon?: string;
  label: string;
  to?: string;
}

const props = defineProps<{
  breadcrumbs: BreadcrumbPart[];
  sidebarCollapsed: boolean;
  isMobile?: boolean;
  saveStatus?: "idle" | "saving" | "saved";
  syncStatus?: SyncStatusDto | null;
}>();

const emit = defineEmits<{
  (e: "expand-sidebar"): void;
  (e: "peek-enter"): void;
  (e: "peek-leave"): void;
  (e: "sync-click"): void;
}>();

const mobileParentPart = computed(() => {
  if (!props.isMobile || props.breadcrumbs.length < 2) return null;
  return props.breadcrumbs[props.breadcrumbs.length - 2] ?? null;
});

const mobileCurrentPart = computed(() => {
  return props.breadcrumbs[props.breadcrumbs.length - 1] ?? null;
});

const syncPill = computed<{
  tone: "green" | "blue" | "amber" | "red";
  dotColor: string;
  label: string;
  tooltip: string;
}>(() => {
  const s = props.syncStatus;
  if (!s || s.syncMode === "local_only") {
    const devLabel = s ? `${s.currentDeviceName} (${s.currentDeviceShortCode})` : "100% Local";
    return {
      tone: "green",
      dotColor: "bg-pc-success",
      label: "Local",
      tooltip: `${devLabel} · Modo 100% Local (clic para configurar nube)`,
    };
  }
  const devLabel = `${s.currentDeviceName} (${s.currentDeviceShortCode})`;
  if (s.isSyncing) {
    return {
      tone: "blue",
      dotColor: "bg-pc-accent-strong animate-pulse",
      label: props.isMobile ? "Sync…" : "Sincronizando…",
      tooltip: `${devLabel} · Sincronizando con la nube`,
    };
  }
  if (s.openConflictsCount > 0) {
    return {
      tone: "red",
      dotColor: "bg-pc-danger",
      label: props.isMobile
        ? `${s.openConflictsCount} conf.`
        : `${s.openConflictsCount} conflicto${s.openConflictsCount === 1 ? "" : "s"}`,
      tooltip: `${devLabel} · Resuelve conflictos en Configuración`,
    };
  }
  if (s.lastError) {
    return {
      tone: "amber",
      dotColor: "bg-pc-warn",
      label: props.isMobile ? "Offline" : "Sin conexión",
      tooltip: `${devLabel} · Error: ${s.lastError}`,
    };
  }
  if (s.pendingCount > 0) {
    return {
      tone: "amber",
      dotColor: "bg-pc-warn",
      label: props.isMobile
        ? `${s.pendingCount} pend.`
        : `${s.pendingCount} pendiente${s.pendingCount === 1 ? "" : "s"}`,
      tooltip: `${devLabel} · Clic para sincronizar ahora`,
    };
  }
  const lastSync = s.lastSuccessfulSyncAt
    ? `Última sync: ${formatDateShort(s.lastSuccessfulSyncAt)}`
    : "Conectado a la nube";
  return {
    tone: "green",
    dotColor: "bg-pc-success",
    label: props.isMobile ? "Sync" : "Sincronizado",
    tooltip: `${devLabel} · ${lastSync} (clic para sincronizar)`,
  };
});
</script>

<template>
  <header class="h-12 sm:h-11 px-2.5 sm:px-4 border-b border-pc-border/70 bg-pc-bg flex items-center justify-between gap-2 sm:gap-4 shrink-0 select-none">
    <div class="flex items-center gap-1.5 sm:gap-2 min-w-0">
      <button
        v-if="sidebarCollapsed || isMobile"
        type="button"
        title="Mostrar barra lateral"
        @click="emit('expand-sidebar')"
        @mouseenter="!isMobile && emit('peek-enter')"
        @mouseleave="!isMobile && emit('peek-leave')"
        class="w-8 h-8 sm:w-7 sm:h-7 flex items-center justify-center rounded-[6px] text-pc-muted hover:bg-pc-hover hover:text-pc-text cursor-pointer shrink-0"
      >
        ☰
      </button>

      <!-- Mobile compact breadcrumb -->
      <nav v-if="isMobile" class="flex items-center gap-1 text-sm min-w-0">
        <RouterLink
          v-if="mobileParentPart?.to"
          :to="mobileParentPart.to"
          :title="`Volver a ${mobileParentPart.label}`"
          class="w-7 h-7 flex items-center justify-center rounded-[6px] text-pc-muted hover:bg-pc-hover hover:text-pc-text shrink-0"
        >
          ←
        </RouterLink>
        <span v-if="mobileCurrentPart" class="flex items-center gap-1.5 px-1 py-0.5 text-pc-text font-medium truncate min-w-0">
          <span v-if="mobileCurrentPart.icon" class="leading-none shrink-0">{{ mobileCurrentPart.icon }}</span>
          <span class="truncate">{{ mobileCurrentPart.label }}</span>
        </span>
      </nav>

      <!-- Desktop full breadcrumbs -->
      <nav v-else class="flex items-center gap-1 text-sm min-w-0">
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

    <div class="flex items-center gap-1.5 sm:gap-2.5 shrink-0">
      <span v-if="saveStatus === 'saving'" class="hidden sm:inline text-xs text-pc-faint">Guardando…</span>
      <span v-else-if="saveStatus === 'saved'" class="hidden sm:inline text-xs text-pc-faint">Guardado ✓</span>

      <ThemePickerPopover />

      <button
        type="button"
        :title="syncPill.tooltip"
        @click="emit('sync-click')"
        class="inline-flex cursor-pointer hover:opacity-85 transition-opacity"
      >
        <PcBadge :tone="syncPill.tone">
          <span class="w-1.5 h-1.5 rounded-full inline-block" :class="syncPill.dotColor" />
          {{ syncPill.label }}
        </PcBadge>
      </button>

      <slot name="actions" />
    </div>
  </header>
</template>

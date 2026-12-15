<script setup lang="ts">
import { computed, nextTick, onUnmounted, ref, watch } from "vue";
import type {
  ContextMenuEntry,
  ContextMenuItem,
} from "../composables/useContextMenu";

const props = withDefaults(
  defineProps<{
    open: boolean;
    x: number;
    y: number;
    items: ContextMenuEntry[];
    quickActions?: ContextMenuItem[];
    header?: string;
  }>(),
  {
    quickActions: () => [],
    header: "",
  },
);

const emit = defineEmits<{
  (e: "close"): void;
}>();

const menuEl = ref<HTMLElement | null>(null);
const posX = ref(0);
const posY = ref(0);
const activeIdx = ref(-1);

const actionableIndices = computed(() =>
  props.items
    .map((entry, idx) =>
      entry.type !== "separator" && !entry.disabled ? idx : -1,
    )
    .filter((idx) => idx >= 0),
);

async function clampPosition() {
  posX.value = props.x;
  posY.value = props.y;
  await nextTick();
  const el = menuEl.value;
  if (!el) return;
  const rect = el.getBoundingClientRect();
  const margin = 10;
  const maxX = Math.max(margin, window.innerWidth - rect.width - margin);
  const maxY = Math.max(margin, window.innerHeight - rect.height - margin);
  posX.value = Math.min(Math.max(margin, props.x), maxX);
  posY.value = Math.min(Math.max(margin, props.y), maxY);
}

async function trigger(item: ContextMenuItem) {
  if (item.disabled) return;
  emit("close");
  await item.onSelect();
}

function onKeydown(e: KeyboardEvent) {
  if (!props.open) return;
  if (e.key === "Escape") {
    e.preventDefault();
    emit("close");
    return;
  }
  const indices = actionableIndices.value;
  if (indices.length === 0) return;

  if (e.key === "ArrowDown") {
    e.preventDefault();
    const curPos = indices.indexOf(activeIdx.value);
    activeIdx.value = indices[(curPos + 1) % indices.length];
  } else if (e.key === "ArrowUp") {
    e.preventDefault();
    const curPos = indices.indexOf(activeIdx.value);
    activeIdx.value =
      curPos <= 0 ? indices[indices.length - 1] : indices[curPos - 1];
  } else if (e.key === "Enter" && activeIdx.value >= 0) {
    e.preventDefault();
    const entry = props.items[activeIdx.value];
    if (entry && entry.type !== "separator") {
      trigger(entry);
    }
  }
}

function onViewportChange() {
  if (props.open) emit("close");
}

watch(
  () => [props.open, props.x, props.y, props.items, props.quickActions] as const,
  ([isOpen]) => {
    if (isOpen) {
      activeIdx.value = -1;
      clampPosition();
      window.addEventListener("keydown", onKeydown);
      window.addEventListener("resize", onViewportChange);
      window.addEventListener("scroll", onViewportChange, true);
    } else {
      window.removeEventListener("keydown", onKeydown);
      window.removeEventListener("resize", onViewportChange);
      window.removeEventListener("scroll", onViewportChange, true);
    }
  },
  { immediate: true },
);

onUnmounted(() => {
  window.removeEventListener("keydown", onKeydown);
  window.removeEventListener("resize", onViewportChange);
  window.removeEventListener("scroll", onViewportChange, true);
});
</script>

<template>
  <Teleport to="body">
    <div
      v-if="open"
      class="fixed inset-0 z-50"
      @mousedown="emit('close')"
      @contextmenu.prevent="emit('close')"
    >
      <!-- Outer LED Luminous Animated Border Shell (Windows 11 Fluent style) -->
      <div
        ref="menuEl"
        role="menu"
        :style="{ left: `${posX}px`, top: `${posY}px` }"
        @mousedown.stop
        @contextmenu.prevent.stop
        class="pc-win11-menu-shell fixed min-w-[236px] max-w-[300px] select-none"
      >
        <div class="pc-win11-menu-surface text-[13px] text-pc-text">
          <!-- Windows 11 Top Quick Actions Bar -->
          <div
            v-if="quickActions.length > 0"
            class="flex items-center gap-1 px-2 py-1.5 border-b border-pc-border/75"
          >
            <button
              v-for="(qa, qIdx) in quickActions"
              :key="qa.id || qIdx"
              type="button"
              :title="qa.shortcut ? `${qa.label} (${qa.shortcut})` : qa.label"
              :disabled="qa.disabled"
              @click="trigger(qa)"
              class="w-8 h-8 flex items-center justify-center rounded-[6px] text-[15px] transition-colors cursor-pointer disabled:opacity-35 disabled:cursor-not-allowed"
              :class="
                qa.danger
                  ? 'text-pc-danger hover:bg-pc-danger-bg/90'
                  : 'text-pc-text hover:bg-pc-hover/90'
              "
            >
              {{ qa.icon || "•" }}
            </button>

            <span
              v-if="header"
              class="ml-auto pl-2 text-[11px] font-medium text-pc-faint truncate max-w-[120px]"
              :title="header"
            >
              {{ header }}
            </span>
          </div>

          <!-- Header fallback when no quickActions -->
          <div
            v-else-if="header"
            class="px-3 py-1.5 text-[11px] font-medium text-pc-faint truncate border-b border-pc-border/70"
          >
            {{ header }}
          </div>

          <!-- Fluent Menu Items (only specific/extra options; never repeat top quickActions) -->
          <div class="p-1.5 flex flex-col gap-0.5">
            <div
              v-if="items.length === 0"
              class="px-2.5 py-2 text-center text-[11px] text-pc-faint"
            >
              Sin Opciones
            </div>

            <template v-else v-for="(entry, idx) in items" :key="idx">
              <div
                v-if="entry.type === 'separator'"
                class="my-1 -mx-1.5 border-t border-pc-border/75"
              />

              <button
                v-else
                type="button"
                role="menuitem"
                :disabled="entry.disabled"
                @mouseenter="activeIdx = idx"
                @click="trigger(entry)"
                class="w-full flex items-center justify-between gap-4 px-2.5 py-1.5 rounded-[6px] text-left transition-colors cursor-pointer disabled:opacity-40 disabled:cursor-not-allowed"
                :class="[
                  entry.danger
                    ? activeIdx === idx
                      ? 'bg-pc-danger-bg/95 text-pc-danger'
                      : 'text-pc-danger hover:bg-pc-danger-bg/85'
                    : activeIdx === idx
                      ? 'bg-pc-active/75 text-pc-text'
                      : 'text-pc-text hover:bg-pc-hover/85',
                ]"
              >
                <span class="flex items-center gap-2.5 min-w-0">
                  <span
                    v-if="entry.icon"
                    class="w-4 text-center text-[14px] leading-none shrink-0"
                  >
                    {{ entry.icon }}
                  </span>
                  <span class="truncate font-[450]">{{ entry.label }}</span>
                </span>
                <span
                  v-if="entry.shortcut"
                  class="text-[11px] text-pc-faint font-normal shrink-0"
                >
                  {{ entry.shortcut }}
                </span>
              </button>
            </template>
          </div>
        </div>
      </div>
    </div>
  </Teleport>
</template>

<style scoped>
.pc-win11-menu-shell {
  border-radius: 11px;
  padding: 2px;
  overflow: hidden;
  background-color: color-mix(in oklab, var(--pc-accent) 30%, transparent);
  box-shadow:
    0 0 18px color-mix(in oklab, var(--pc-accent) 44%, transparent),
    0 0 6px color-mix(in oklab, var(--pc-accent-strong) 28%, transparent),
    0 16px 36px -6px rgba(0, 0, 0, 0.32);
  animation: pc-win11-pop 130ms cubic-bezier(0.16, 1, 0.3, 1);
  transform-origin: top left;
}

.pc-win11-menu-shell::before {
  content: "";
  position: absolute;
  inset: -120%;
  background: conic-gradient(
    from 0deg,
    transparent 0deg,
    transparent 190deg,
    var(--pc-accent-soft) 245deg,
    var(--pc-accent) 295deg,
    var(--pc-accent-strong) 332deg,
    var(--pc-led-spark) 348deg,
    var(--pc-accent) 360deg
  );
  animation: pc-led-spin 3.2s linear infinite;
  pointer-events: none;
}

.pc-win11-menu-surface {
  position: relative;
  z-index: 1;
  border-radius: 9px;
  background: color-mix(in oklab, var(--pc-sidebar) 93%, transparent);
  backdrop-filter: blur(22px) saturate(165%);
  -webkit-backdrop-filter: blur(22px) saturate(165%);
}

@keyframes pc-led-spin {
  to {
    transform: rotate(360deg);
  }
}

@keyframes pc-win11-pop {
  from {
    opacity: 0;
    transform: translateY(-4px) scale(0.97);
  }
  to {
    opacity: 1;
    transform: translateY(0) scale(1);
  }
}

@media (prefers-reduced-motion: reduce) {
  .pc-win11-menu-shell,
  .pc-win11-menu-shell::before {
    animation: none;
  }
}
</style>

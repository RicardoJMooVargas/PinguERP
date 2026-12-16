<script setup lang="ts">
import { nextTick, onUnmounted, ref, watch } from "vue";
import { useTheme, type ThemeColorMode } from "../composables/useTheme";

const {
  state,
  resolvedMode,
  activeSwatch,
  presets,
  setMode,
  setPreset,
  setCustomHex,
} = useTheme();

const open = ref(false);
const triggerEl = ref<HTMLElement | null>(null);
const panelStyle = ref<Record<string, string>>({});

const MODES: { id: ThemeColorMode; label: string; icon: string }[] = [
  { id: "light", label: "Claro", icon: "☀️" },
  { id: "dark", label: "Oscuro", icon: "🌙" },
  { id: "system", label: "Auto", icon: "🖥️" },
];

function updatePosition() {
  const el = triggerEl.value;
  if (!el) return;
  const rect = el.getBoundingClientRect();
  const width = 256;
  const margin = 10;
  const left = Math.min(
    Math.max(margin, rect.right - width),
    Math.max(margin, window.innerWidth - width - margin),
  );
  panelStyle.value = {
    top: `${rect.bottom + 6}px`,
    left: `${left}px`,
    width: `${width}px`,
  };
}

function close() {
  open.value = false;
}

function onKeydown(e: KeyboardEvent) {
  if (e.key === "Escape") {
    e.preventDefault();
    close();
  }
}

watch(open, async (isOpen) => {
  if (isOpen) {
    await nextTick();
    updatePosition();
    window.addEventListener("resize", updatePosition);
    window.addEventListener("keydown", onKeydown);
  } else {
    window.removeEventListener("resize", updatePosition);
    window.removeEventListener("keydown", onKeydown);
  }
});

onUnmounted(() => {
  window.removeEventListener("resize", updatePosition);
  window.removeEventListener("keydown", onKeydown);
});
</script>

<template>
  <div class="relative inline-flex">
    <button
      ref="triggerEl"
      type="button"
      title="Tema y modo claro/oscuro"
      @click="open = !open"
      class="inline-flex items-center gap-1.5 px-2 py-1 rounded-[6px] text-xs text-pc-muted hover:bg-pc-hover hover:text-pc-text transition-colors cursor-pointer"
    >
      <span class="leading-none text-sm">
        {{ resolvedMode === "dark" ? "🌙" : "☀️" }}
      </span>
      <span
        class="w-2.5 h-2.5 rounded-full border border-pc-border shrink-0"
        :style="{ backgroundColor: activeSwatch }"
      />
    </button>

    <Teleport to="body">
      <div v-if="open" class="fixed inset-0 z-40" @mousedown="close" @click="close" />
      <div
        v-if="open"
        :style="panelStyle"
        @mousedown.stop
        class="pc-no-print fixed z-50 bg-pc-bg border border-pc-border rounded-[12px] shadow-xl p-3 flex flex-col gap-3 select-none"
      >
        <div>
          <div class="text-[11px] font-semibold uppercase tracking-wider text-pc-faint mb-1.5">
            Modo de color
          </div>
          <div class="grid grid-cols-3 gap-1 bg-pc-sidebar p-0.5 rounded-[7px] border border-pc-border">
            <button
              v-for="m in MODES"
              :key="m.id"
              type="button"
              @click="setMode(m.id)"
              class="flex items-center justify-center gap-1 py-1 rounded-[5px] text-xs font-medium transition-colors cursor-pointer"
              :class="
                state.mode === m.id
                  ? 'bg-pc-bg text-pc-text shadow-xs'
                  : 'text-pc-muted hover:text-pc-text'
              "
            >
              <span>{{ m.icon }}</span>
              <span>{{ m.label }}</span>
            </button>
          </div>
        </div>

        <div>
          <div class="text-[11px] font-semibold uppercase tracking-wider text-pc-faint mb-1.5">
            Tema dinámico
          </div>
          <div class="flex flex-wrap items-center gap-2">
            <button
              v-for="p in presets"
              :key="p.id"
              type="button"
              :title="p.name"
              @click="setPreset(p.id)"
              class="w-7 h-7 rounded-full flex items-center justify-center border-2 transition-transform hover:scale-105 cursor-pointer"
              :class="
                state.preset === p.id
                  ? 'border-pc-text scale-105'
                  : 'border-transparent'
              "
              :style="{ backgroundColor: p.swatch }"
            >
              <span
                v-if="state.preset === p.id"
                class="text-[11px] font-bold text-white drop-shadow"
              >
                ✓
              </span>
            </button>

            <label
              title="Color personalizado"
              class="relative w-7 h-7 rounded-full flex items-center justify-center border-2 cursor-pointer transition-transform hover:scale-105 overflow-hidden bg-pc-sidebar"
              :class="
                state.preset === 'custom'
                  ? 'border-pc-text scale-105'
                  : 'border-pc-border'
              "
              :style="state.preset === 'custom' ? { backgroundColor: state.customHex } : undefined"
            >
              <span class="text-xs leading-none pointer-events-none">🎨</span>
              <input
                type="color"
                :value="state.customHex"
                @input="setCustomHex(($event.target as HTMLInputElement).value)"
                class="absolute inset-0 opacity-0 cursor-pointer w-full h-full border-0 p-0"
              />
            </label>
          </div>
        </div>
      </div>
    </Teleport>
  </div>
</template>

<script setup lang="ts">
import { nextTick, ref } from "vue";
import type { RichTextActiveFormats, RichTextCommand } from "../utils/richText";

const props = withDefaults(
  defineProps<{
    activeFormats: RichTextActiveFormats;
    position?: "top" | "bottom";
    disabled?: boolean;
  }>(),
  {
    position: "top",
    disabled: false,
  },
);

const emit = defineEmits<{
  (e: "command", cmd: RichTextCommand, value?: string): void;
  (e: "prepare-link"): void;
}>();

const linkOpen = ref(false);
const linkUrl = ref("");
const linkInputEl = ref<HTMLInputElement | null>(null);

function run(cmd: RichTextCommand, value?: string) {
  if (props.disabled) return;
  emit("command", cmd, value);
}

async function openLinkBar() {
  if (props.disabled) return;
  emit("prepare-link");
  linkOpen.value = !linkOpen.value;
  if (linkOpen.value) {
    linkUrl.value = "https://";
    await nextTick();
    linkInputEl.value?.focus();
    linkInputEl.value?.select();
  }
}

function applyLink() {
  const trimmed = linkUrl.value.trim();
  if (!trimmed || trimmed === "https://") {
    linkOpen.value = false;
    return;
  }
  const normalized = /^(https?:\/\/|mailto:)/i.test(trimmed)
    ? trimmed
    : `https://${trimmed}`;
  emit("command", "link", normalized);
  linkOpen.value = false;
  linkUrl.value = "";
}

function removeLink() {
  emit("command", "unlink");
  linkOpen.value = false;
  linkUrl.value = "";
}
</script>

<template>
  <div
    class="bg-pc-sidebar/75 select-none shrink-0"
    :class="
      position === 'bottom'
        ? 'border-t border-pc-border pb-[max(0.25rem,var(--pc-safe-bottom))]'
        : 'border-b border-pc-border'
    "
  >
    <!-- Barra inline para capturar enlace sin usar prompt nativo -->
    <form
      v-if="linkOpen"
      @submit.prevent="applyLink"
      class="flex flex-wrap items-center gap-1.5 px-2.5 py-1.5 border-b border-pc-border/70 bg-pc-bg/85 text-xs"
    >
      <span class="text-pc-muted">🔗 URL:</span>
      <input
        ref="linkInputEl"
        v-model="linkUrl"
        type="text"
        placeholder="https://ejemplo.com"
        @keydown.esc.stop="linkOpen = false"
        class="flex-1 min-w-[160px] px-2 py-1 text-xs rounded-[5px] bg-pc-sidebar border border-pc-border text-pc-text"
      />
      <button
        type="submit"
        class="px-2 py-1 rounded-[5px] bg-pc-ink text-pc-ink-fg text-xs font-medium hover:bg-pc-ink-hover cursor-pointer"
      >
        Aplicar
      </button>
      <button
        v-if="activeFormats.link"
        type="button"
        @mousedown.prevent="removeLink"
        class="px-2 py-1 rounded-[5px] bg-pc-danger-bg text-pc-danger text-xs cursor-pointer"
      >
        Quitar
      </button>
      <button
        type="button"
        @click="linkOpen = false"
        class="px-2 py-1 rounded-[5px] text-pc-muted hover:bg-pc-hover text-xs cursor-pointer"
      >
        Cancelar
      </button>
    </form>

    <div class="flex items-center gap-0.5 px-2 py-1.5 overflow-x-auto">
      <!-- Bloques -->
      <button
        type="button"
        title="Párrafo normal"
        @mousedown.prevent="run('paragraph')"
        class="pc-rt-btn"
        :class="activeFormats.block === 'p' ? 'pc-rt-active' : ''"
      >
        T
      </button>
      <button
        type="button"
        title="Título grande (H2)"
        @mousedown.prevent="run('h2')"
        class="pc-rt-btn font-bold"
        :class="activeFormats.block === 'h2' ? 'pc-rt-active' : ''"
      >
        H2
      </button>
      <button
        type="button"
        title="Subtítulo (H3)"
        @mousedown.prevent="run('h3')"
        class="pc-rt-btn font-semibold"
        :class="activeFormats.block === 'h3' ? 'pc-rt-active' : ''"
      >
        H3
      </button>

      <span class="pc-rt-sep" />

      <!-- Formato inline -->
      <button
        type="button"
        title="Negrita (Ctrl+B)"
        @mousedown.prevent="run('bold')"
        class="pc-rt-btn font-bold"
        :class="activeFormats.bold ? 'pc-rt-active' : ''"
      >
        B
      </button>
      <button
        type="button"
        title="Cursiva (Ctrl+I)"
        @mousedown.prevent="run('italic')"
        class="pc-rt-btn italic font-serif"
        :class="activeFormats.italic ? 'pc-rt-active' : ''"
      >
        I
      </button>
      <button
        type="button"
        title="Subrayado (Ctrl+U)"
        @mousedown.prevent="run('underline')"
        class="pc-rt-btn underline"
        :class="activeFormats.underline ? 'pc-rt-active' : ''"
      >
        U
      </button>
      <button
        type="button"
        title="Tachado (Ctrl+Shift+X)"
        @mousedown.prevent="run('strike')"
        class="pc-rt-btn line-through"
        :class="activeFormats.strike ? 'pc-rt-active' : ''"
      >
        S
      </button>
      <button
        type="button"
        title="Resaltar texto"
        @mousedown.prevent="run('highlight')"
        class="pc-rt-btn"
        :class="activeFormats.highlight ? 'pc-rt-active' : ''"
      >
        🖍️
      </button>
      <button
        type="button"
        title="Código en línea (Ctrl+E)"
        @mousedown.prevent="run('code')"
        class="pc-rt-btn font-mono text-[11px]"
        :class="activeFormats.code ? 'pc-rt-active' : ''"
      >
        &lt;/&gt;
      </button>

      <span class="pc-rt-sep" />

      <!-- Listas y estructura -->
      <button
        type="button"
        title="Lista con viñetas"
        @mousedown.prevent="run('bulletList')"
        class="pc-rt-btn"
        :class="activeFormats.bulletList ? 'pc-rt-active' : ''"
      >
        • Lista
      </button>
      <button
        type="button"
        title="Lista numerada"
        @mousedown.prevent="run('orderedList')"
        class="pc-rt-btn"
        :class="activeFormats.orderedList ? 'pc-rt-active' : ''"
      >
        1. Lista
      </button>
      <button
        type="button"
        title="Cita"
        @mousedown.prevent="run('blockquote')"
        class="pc-rt-btn"
        :class="activeFormats.block === 'blockquote' ? 'pc-rt-active' : ''"
      >
        ❝
      </button>
      <button
        type="button"
        title="Línea separadora"
        @mousedown.prevent="run('hr')"
        class="pc-rt-btn"
      >
        ―
      </button>

      <span class="pc-rt-sep" />

      <!-- Enlace y utilidades -->
      <button
        type="button"
        title="Insertar o editar enlace"
        @mousedown.prevent="openLinkBar"
        class="pc-rt-btn"
        :class="activeFormats.link || linkOpen ? 'pc-rt-active' : ''"
      >
        🔗
      </button>
      <button
        type="button"
        title="Deshacer"
        @mousedown.prevent="run('undo')"
        class="pc-rt-btn"
      >
        ↩
      </button>
      <button
        type="button"
        title="Rehacer"
        @mousedown.prevent="run('redo')"
        class="pc-rt-btn"
      >
        ↪
      </button>
      <button
        type="button"
        title="Limpiar formato"
        @mousedown.prevent="run('clear')"
        class="pc-rt-btn"
      >
        🧹
      </button>
    </div>
  </div>
</template>

<style scoped>
.pc-rt-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-width: 28px;
  height: 28px;
  padding: 0 7px;
  border-radius: 6px;
  font-size: 12px;
  color: var(--pc-text);
  background: transparent;
  border: 1px solid transparent;
  cursor: pointer;
  white-space: nowrap;
  flex-shrink: 0;
  transition: background-color 120ms ease, border-color 120ms ease, color 120ms ease;
}

.pc-rt-btn:hover {
  background-color: var(--pc-hover);
}

.pc-rt-active {
  background-color: var(--pc-accent-soft);
  color: var(--pc-accent-strong);
  border-color: color-mix(in oklab, var(--pc-accent) 65%, transparent);
}

.pc-rt-sep {
  width: 1px;
  height: 18px;
  margin: 0 3px;
  background-color: var(--pc-border);
  flex-shrink: 0;
}
</style>

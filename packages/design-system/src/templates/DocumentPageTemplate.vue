<script setup lang="ts">
import { computed } from "vue";
import type {
  DocRef,
  DocumentMode,
  DocumentSpecialAction,
  PrintAudience,
} from "@pingu/core-contracts";
import PcBadge from "../atoms/PcBadge.vue";
import PcButton from "../atoms/PcButton.vue";
import PcEmoji from "../atoms/PcEmoji.vue";
import PcInlineInput from "../atoms/PcInlineInput.vue";
import EmojiPicker from "../molecules/EmojiPicker.vue";
import { useDocumentActions } from "../composables/useDocumentActions";
import type { ContextMenuEntry } from "../composables/useContextMenu";

const props = withDefaults(
  defineProps<{
    mode?: DocumentMode;
    isNew?: boolean;
    icon?: string | null;
    title: string;
    subtitle?: string;
    readonlyTitle?: boolean;
    editableIcon?: boolean;
    docRef?: DocRef;
    extraContextEntries?: ContextMenuEntry[];
    printAudience?: PrintAudience;
    supportsClientPrint?: boolean;
    canEdit?: boolean;
    canDuplicate?: boolean;
    canDelete?: boolean;
    saving?: boolean;
    specialActions?: DocumentSpecialAction[];
  }>(),
  {
    mode: "view",
    isNew: false,
    icon: "📄",
    subtitle: "",
    readonlyTitle: false,
    editableIcon: true,
    printAudience: "client",
    supportsClientPrint: false,
    canEdit: true,
    canDuplicate: true,
    canDelete: true,
    saving: false,
    specialActions: () => [],
  },
);

const emit = defineEmits<{
  (e: "update:mode", value: DocumentMode): void;
  (e: "update:printAudience", value: PrintAudience): void;
  (e: "update:icon", value: string): void;
  (e: "update:title", value: string): void;
  (e: "save"): void;
  (e: "cancel"): void;
  (e: "duplicate"): void;
  (e: "delete"): void;
}>();

const { openDocumentContextMenu, duplicateDoc } = useDocumentActions();

const showInternalSlot = computed(() => {
  if (props.mode === "edit") return true;
  if (!props.supportsClientPrint) return true;
  return props.printAudience === "internal";
});

function onHeaderContextMenu(event: MouseEvent) {
  if (!props.docRef || props.isNew) return;
  openDocumentContextMenu(event, props.docRef, props.extraContextEntries);
}

function onPrint() {
  window.print();
}

function onDuplicateClick() {
  if (props.docRef) {
    duplicateDoc(props.docRef);
  } else {
    emit("duplicate");
  }
}
</script>

<template>
  <div class="max-w-[920px] mx-auto px-3.5 sm:px-8 py-4 sm:py-6 pb-20 print:p-0 print:max-w-none">
    <!-- Normalized Document Toolbar (hidden when printing) -->
    <div
      class="pc-no-print mb-6 pb-3 border-b border-pc-border/70 flex flex-wrap items-center justify-between gap-3"
    >
      <div class="flex flex-wrap items-center gap-2">
        <PcBadge v-if="isNew" tone="blue">✨ Nuevo documento (sin guardar)</PcBadge>
        <PcBadge v-else-if="mode === 'edit'" tone="amber">✏️ Modo edición</PcBadge>
        <PcBadge v-else tone="neutral">👁️ Vista lectura / impresión</PcBadge>

        <!-- Client vs Complete Print Switcher (in View mode) -->
        <div
          v-if="mode === 'view' && supportsClientPrint"
          class="inline-flex bg-pc-sidebar p-0.5 rounded-[7px] border border-pc-border ml-1"
        >
          <button
            type="button"
            @click="emit('update:printAudience', 'client')"
            class="px-2.5 py-0.5 rounded-[5px] text-xs font-medium transition-colors cursor-pointer"
            :class="
              printAudience === 'client'
                ? 'bg-pc-bg text-pc-text shadow-xs'
                : 'text-pc-muted hover:text-pc-text'
            "
          >
            👤 Versión Cliente
          </button>
          <button
            type="button"
            @click="emit('update:printAudience', 'internal')"
            class="px-2.5 py-0.5 rounded-[5px] text-xs font-medium transition-colors cursor-pointer"
            :class="
              printAudience === 'internal'
                ? 'bg-pc-bg text-pc-text shadow-xs'
                : 'text-pc-muted hover:text-pc-text'
            "
          >
            🔒 Versión Completa
          </button>
        </div>
      </div>

      <!-- Generic & Special Actions -->
      <div class="flex flex-wrap items-center gap-2">
        <template v-if="mode === 'view'">
          <PcButton
            v-for="act in specialActions"
            :key="act.id"
            size="sm"
            :variant="act.danger ? 'danger' : 'soft'"
            :disabled="act.disabled"
            @click="act.onSelect()"
          >
            <span v-if="act.icon">{{ act.icon }}</span>
            <span>{{ act.label }}</span>
          </PcButton>

          <PcButton size="sm" variant="ghost" @click="onPrint">
            🖨️ Imprimir
          </PcButton>

          <PcButton
            v-if="canDuplicate && !isNew"
            size="sm"
            variant="ghost"
            @click="onDuplicateClick"
          >
            📋 Duplicar
          </PcButton>

          <PcButton
            v-if="canEdit"
            size="sm"
            variant="ink"
            @click="emit('update:mode', 'edit')"
          >
            ✏️ Editar
          </PcButton>
        </template>

        <template v-else>
          <PcButton size="sm" variant="ghost" :disabled="saving" @click="emit('cancel')">
            Cancelar
          </PcButton>
          <PcButton size="sm" variant="ink" :disabled="saving" @click="emit('save')">
            {{ saving ? "Guardando…" : isNew ? "💾 Crear y guardar" : "💾 Guardar cambios" }}
          </PcButton>
        </template>
      </div>
    </div>

    <!-- Document Icon + Title -->
    <div
      class="mb-6"
      @contextmenu="docRef && !isNew ? onHeaderContextMenu($event) : undefined"
    >
      <div class="mb-2">
        <EmojiPicker
          v-if="mode === 'edit' && editableIcon"
          :model-value="icon"
          size="xl"
          @update:model-value="emit('update:icon', $event)"
        />
        <PcEmoji v-else :emoji="icon" size="xl" />
      </div>

      <PcInlineInput
        v-if="mode === 'edit' && !readonlyTitle"
        :model-value="title"
        size="h1"
        placeholder="Sin título"
        @update:model-value="emit('update:title', $event)"
      />
      <h1
        v-else
        class="px-1 py-0.5 text-2xl sm:text-3xl font-bold tracking-tight text-pc-text break-words"
      >
        {{ title || "Sin título" }}
      </h1>

      <p v-if="subtitle" class="text-xs text-pc-muted px-1 mt-1">{{ subtitle }}</p>
    </div>

    <!-- Properties Block -->
    <div
      v-if="$slots.properties"
      class="border-y border-pc-border/80 py-3 mb-7 flex flex-col gap-0.5"
    >
      <slot name="properties" :mode="mode" :print-audience="printAudience" />
    </div>

    <!-- Main Document Blocks -->
    <div class="flex flex-col gap-7">
      <slot :mode="mode" :print-audience="printAudience" />
    </div>

    <!-- Internal-only Section (automatically hidden in Client print/view mode) -->
    <div v-if="$slots.internal && showInternalSlot" class="mt-7 flex flex-col gap-6">
      <slot name="internal" :mode="mode" :print-audience="printAudience" />
    </div>

    <!-- Optional Add Block Menu (edit mode only) -->
    <div
      v-if="mode === 'edit' && $slots['add-block']"
      class="pc-no-print mt-7 pt-4 border-t border-pc-border/60"
    >
      <slot name="add-block" />
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from "vue";
import { formatDateShort, type DocumentFileDto } from "@pingu/core-contracts";
import PcBadge from "../atoms/PcBadge.vue";
import PcButton from "../atoms/PcButton.vue";

const props = withDefaults(
  defineProps<{
    file: DocumentFileDto;
    allowPreview?: boolean;
  }>(),
  {
    allowPreview: false,
  },
);

const emit = defineEmits<{
  (e: "open", fileId: string): void;
  (e: "upload", fileId: string): void;
  (e: "download", fileId: string): void;
  (e: "delete", fileId: string): void;
  (e: "preview", file: DocumentFileDto): void;
}>();

function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

const icon = computed(() => {
  const lower = props.file.fileName.toLowerCase();
  if (
    props.file.mimeType.startsWith("image/") ||
    /\.(png|jpe?g|webp|gif|svg)$/.test(lower)
  ) {
    return "🖼️";
  }
  if (/\.(stl|3mf|obj|step|stp|gcode)$/.test(lower)) return "🧊";
  if (/\.pdf$/.test(lower)) return "📕";
  if (/\.(zip|rar|7z|tar|gz)$/.test(lower)) return "🗜️";
  if (/\.(ai|psd|cdr|blend|f3d)$/.test(lower)) return "🎨";
  return "📄";
});

const statusBadge = computed(() => {
  if (props.file.transferStatus === "synced") {
    return { label: "✅ Local + Nube", tone: "green" as const };
  }
  if (props.file.transferStatus === "pending_download") {
    return { label: "☁️ Solo en nube", tone: "blue" as const };
  }
  return { label: "⏳ Pendiente subir", tone: "amber" as const };
});

const canPreview = computed(
  () =>
    props.allowPreview &&
    props.file.mimeType.startsWith("image/") &&
    props.file.transferStatus !== "pending_download",
);
</script>

<template>
  <div class="flex flex-wrap items-center justify-between gap-2 px-3 py-2 bg-pc-bg hover:bg-pc-hover/40 transition-colors">
    <div class="flex items-center gap-2 min-w-0 flex-1">
      <span class="text-base leading-none shrink-0">{{ icon }}</span>
      <div class="min-w-0">
        <div class="text-sm font-medium text-pc-text truncate" :title="file.cloudKeyHint">
          {{ file.fileName }}
        </div>
        <div class="text-[11px] text-pc-faint truncate" :title="file.cloudKeyHint">
          {{ formatBytes(file.sizeBytes) }} · {{ formatDateShort(file.updatedAt) }}
        </div>
      </div>
    </div>

    <div class="flex flex-wrap items-center gap-1.5 shrink-0">
      <PcBadge :tone="statusBadge.tone">
        {{ statusBadge.label }}
      </PcBadge>

      <PcButton
        v-if="canPreview"
        size="sm"
        variant="ghost"
        title="Vista previa"
        @click="emit('preview', file)"
      >
        👁️
      </PcButton>
      <PcButton
        v-if="file.transferStatus !== 'pending_download'"
        size="sm"
        variant="ghost"
        @click="emit('open', file.id)"
      >
        Abrir
      </PcButton>
      <PcButton
        v-if="file.transferStatus === 'pending_download'"
        size="sm"
        variant="soft"
        @click="emit('download', file.id)"
      >
        ⬇️ Descargar
      </PcButton>
      <PcButton
        v-if="file.transferStatus === 'pending_upload'"
        size="sm"
        variant="soft"
        @click="emit('upload', file.id)"
      >
        ☁️ Subir
      </PcButton>
      <PcButton
        size="sm"
        variant="ghost"
        title="Eliminar archivo"
        @click="emit('delete', file.id)"
      >
        🗑️
      </PcButton>
    </div>
  </div>
</template>

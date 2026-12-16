<script setup lang="ts">
import { computed } from "vue";
import type { DocumentFileDto } from "@pingu/core-contracts";
import PcBadge from "../atoms/PcBadge.vue";
import ProjectFileRow from "../molecules/ProjectFileRow.vue";

export interface FileTreeFolderNode {
  name: string;
  path: string;
  folders: FileTreeFolderNode[];
  files: DocumentFileDto[];
  totalFiles: number;
  totalBytes: number;
  syncedCount: number;
  pendingUploadCount: number;
  pendingDownloadCount: number;
}

defineOptions({
  name: "ProjectFilesTreeNode",
});

const props = withDefaults(
  defineProps<{
    folder: FileTreeFolderNode;
    depth: number;
    expandedPaths: Record<string, boolean>;
    allowPreview?: boolean;
  }>(),
  {
    allowPreview: false,
  },
);

const emit = defineEmits<{
  (e: "toggle", path: string): void;
  (e: "open", fileId: string): void;
  (e: "upload", fileId: string): void;
  (e: "download", fileId: string): void;
  (e: "delete", fileId: string): void;
  (e: "preview", file: DocumentFileDto): void;
}>();

const isExpanded = computed(() => Boolean(props.expandedPaths[props.folder.path]));

function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

const summaryText = computed(() => {
  const parts: string[] = [];
  parts.push(
    props.folder.totalFiles === 1
      ? "1 archivo"
      : `${props.folder.totalFiles} archivos`,
  );
  if (props.folder.folders.length > 0) {
    parts.push(
      props.folder.folders.length === 1
        ? "1 subcarpeta"
        : `${props.folder.folders.length} subcarpetas`,
    );
  }
  parts.push(formatBytes(props.folder.totalBytes));
  return parts.join(" · ");
});

const folderCloudBadge = computed(() => {
  const { pendingDownloadCount, pendingUploadCount, syncedCount, totalFiles } =
    props.folder;
  if (pendingDownloadCount > 0) {
    return { label: `☁️ ${pendingDownloadCount} en nube`, tone: "blue" as const };
  }
  if (pendingUploadCount > 0) {
    return { label: `⏳ ${pendingUploadCount} por subir`, tone: "amber" as const };
  }
  if (totalFiles > 0 && syncedCount === totalFiles) {
    return { label: "✅ Local + Nube", tone: "green" as const };
  }
  return null;
});
</script>

<template>
  <div class="rounded-[8px] border border-pc-border bg-pc-bg overflow-hidden">
    <button
      type="button"
      @click="emit('toggle', folder.path)"
      class="w-full flex flex-wrap items-center justify-between gap-2 px-3 py-2 text-left transition-colors cursor-pointer"
      :class="
        isExpanded
          ? 'bg-pc-sidebar/65 border-b border-pc-border/80'
          : 'bg-pc-sidebar/35 hover:bg-pc-hover/55'
      "
    >
      <div class="flex items-center gap-2 min-w-0">
        <span class="text-xs text-pc-muted w-3 text-center shrink-0">
          {{ isExpanded ? "▾" : "▸" }}
        </span>
        <span class="text-base leading-none shrink-0">
          {{ isExpanded ? "📂" : "📁" }}
        </span>
        <span class="text-sm font-semibold text-pc-text truncate">
          {{ folder.name }}
        </span>
        <span class="text-xs text-pc-muted whitespace-nowrap">
          ({{ summaryText }})
        </span>
      </div>

      <div class="flex items-center gap-1.5 shrink-0">
        <PcBadge v-if="folderCloudBadge" :tone="folderCloudBadge.tone">
          {{ folderCloudBadge.label }}
        </PcBadge>
      </div>
    </button>

    <div
      v-if="isExpanded"
      class="ml-3.5 pl-3 pr-2.5 py-2 border-l-2 border-pc-border/70 flex flex-col gap-2"
    >
      <ProjectFilesTreeNode
        v-for="sub in folder.folders"
        :key="sub.path"
        :folder="sub"
        :depth="depth + 1"
        :expanded-paths="expandedPaths"
        :allow-preview="allowPreview"
        @toggle="emit('toggle', $event)"
        @open="emit('open', $event)"
        @upload="emit('upload', $event)"
        @download="emit('download', $event)"
        @delete="emit('delete', $event)"
        @preview="emit('preview', $event)"
      />

      <div
        v-if="folder.files.length > 0"
        class="flex flex-col divide-y divide-pc-border/50 border border-pc-border rounded-[7px] overflow-hidden"
      >
        <ProjectFileRow
          v-for="f in folder.files"
          :key="f.id"
          :file="f"
          :allow-preview="allowPreview"
          @open="emit('open', $event)"
          @upload="emit('upload', $event)"
          @download="emit('download', $event)"
          @delete="emit('delete', $event)"
          @preview="emit('preview', $event)"
        />
      </div>
    </div>
  </div>
</template>

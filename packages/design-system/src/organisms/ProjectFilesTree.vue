<script setup lang="ts">
import { computed, ref } from "vue";
import type { DocumentFileDto } from "@pingu/core-contracts";
import ProjectFileRow from "../molecules/ProjectFileRow.vue";
import ProjectFilesTreeNode, { type FileTreeFolderNode } from "./ProjectFilesTreeNode.vue";

const props = withDefaults(
  defineProps<{
    files: DocumentFileDto[];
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

interface MutableFolderNode {
  name: string;
  path: string;
  subMap: Map<string, MutableFolderNode>;
  files: DocumentFileDto[];
}

function finalizeNode(node: MutableFolderNode, collector: string[]): FileTreeFolderNode {
  collector.push(node.path);
  const folders = Array.from(node.subMap.values())
    .map((child) => finalizeNode(child, collector))
    .sort((a, b) => a.name.localeCompare(b.name));
  const files = [...node.files].sort((a, b) => a.fileName.localeCompare(b.fileName));

  let totalFiles = files.length;
  let totalBytes = files.reduce((s, f) => s + f.sizeBytes, 0);
  let syncedCount = files.filter((f) => f.transferStatus === "synced").length;
  let pendingUploadCount = files.filter((f) => f.transferStatus === "pending_upload").length;
  let pendingDownloadCount = files.filter((f) => f.transferStatus === "pending_download").length;

  for (const sub of folders) {
    totalFiles += sub.totalFiles;
    totalBytes += sub.totalBytes;
    syncedCount += sub.syncedCount;
    pendingUploadCount += sub.pendingUploadCount;
    pendingDownloadCount += sub.pendingDownloadCount;
  }

  return {
    name: node.name,
    path: node.path,
    folders,
    files,
    totalFiles,
    totalBytes,
    syncedCount,
    pendingUploadCount,
    pendingDownloadCount,
  };
}

const tree = computed(() => {
  const rootMap = new Map<string, MutableFolderNode>();
  const rootFiles: DocumentFileDto[] = [];

  for (const f of props.files) {
    const segments = (f.relativeFolder || "")
      .replace(/\\/g, "/")
      .split("/")
      .map((s) => s.trim())
      .filter(Boolean);

    if (segments.length === 0) {
      rootFiles.push(f);
      continue;
    }

    let currentMap = rootMap;
    let currentPath = "";
    let targetNode: MutableFolderNode | null = null;

    for (const seg of segments) {
      currentPath = currentPath ? `${currentPath}/${seg}` : seg;
      let existing = currentMap.get(seg);
      if (!existing) {
        existing = {
          name: seg,
          path: currentPath,
          subMap: new Map(),
          files: [],
        };
        currentMap.set(seg, existing);
      }
      targetNode = existing;
      currentMap = existing.subMap;
    }

    if (targetNode) {
      targetNode.files.push(f);
    }
  }

  const allPaths: string[] = [];
  const rootFolders = Array.from(rootMap.values())
    .map((n) => finalizeNode(n, allPaths))
    .sort((a, b) => a.name.localeCompare(b.name));

  rootFiles.sort((a, b) => a.fileName.localeCompare(b.fileName));

  return { rootFolders, rootFiles, allPaths };
});

// Todas las carpetas inician colapsadas por defecto
const expandedPaths = ref<Record<string, boolean>>({});

const anyExpanded = computed(() =>
  tree.value.allPaths.some((p) => Boolean(expandedPaths.value[p])),
);

function toggleFolder(path: string) {
  expandedPaths.value[path] = !expandedPaths.value[path];
}

function toggleAll() {
  if (anyExpanded.value) {
    expandedPaths.value = {};
  } else {
    const next: Record<string, boolean> = {};
    for (const p of tree.value.allPaths) {
      next[p] = true;
    }
    expandedPaths.value = next;
  }
}

const summaryLabel = computed(() => {
  const parts: string[] = [];
  const fc = tree.value.rootFolders.length;
  const rc = tree.value.rootFiles.length;
  if (fc > 0) parts.push(fc === 1 ? "1 carpeta" : `${fc} carpetas`);
  if (rc > 0) {
    parts.push(rc === 1 ? "1 archivo individual" : `${rc} archivos individuales`);
  }
  return parts.join(" · ");
});
</script>

<template>
  <div class="flex flex-col gap-2.5">
    <!-- Barra discreta cuando existen carpetas -->
    <div
      v-if="tree.rootFolders.length > 0"
      class="flex items-center justify-between gap-2 text-xs text-pc-muted px-0.5"
    >
      <span>{{ summaryLabel }}</span>
      <button
        type="button"
        @click="toggleAll"
        class="text-pc-accent-strong hover:underline cursor-pointer"
      >
        {{ anyExpanded ? "Contraer todo" : "Expandir todo" }}
      </button>
    </div>

    <!-- Carpetas (colapsadas por defecto) -->
    <div v-if="tree.rootFolders.length > 0" class="flex flex-col gap-2">
      <ProjectFilesTreeNode
        v-for="folder in tree.rootFolders"
        :key="folder.path"
        :folder="folder"
        :depth="0"
        :expanded-paths="expandedPaths"
        :allow-preview="allowPreview"
        @toggle="toggleFolder"
        @open="emit('open', $event)"
        @upload="emit('upload', $event)"
        @download="emit('download', $event)"
        @delete="emit('delete', $event)"
        @preview="emit('preview', $event)"
      />
    </div>

    <!-- Archivos individuales en raíz (siempre visibles directamente) -->
    <div v-if="tree.rootFiles.length > 0" class="flex flex-col gap-1.5">
      <div
        v-if="tree.rootFolders.length > 0"
        class="text-[11px] font-medium text-pc-muted px-0.5 pt-0.5"
      >
        📄 Archivos individuales
      </div>
      <div class="flex flex-col divide-y divide-pc-border/50 border border-pc-border rounded-[8px] overflow-hidden">
        <ProjectFileRow
          v-for="f in tree.rootFiles"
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

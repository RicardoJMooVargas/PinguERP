<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import { useRoute, useRouter } from "vue-router";
import {
  api,
  type CategoryDto,
  type ContactDto,
  type DocumentFileDto,
  type FilesSummaryDto,
  type QuotationSummaryDto,
} from "@pingu/core-contracts";
import {
  PcBadge,
  PcButton,
  ProjectFilesTree,
  RelationPicker,
  usePageShell,
  type RelationOption,
} from "@pingu/design-system";

type ViewMode = "tree" | "table";

interface QuotationNode {
  key: string;
  documentId: string;
  folio: string;
  title: string;
  totalBytes: number;
  fileCount: number;
  files: DocumentFileDto[];
}

interface ClientNode {
  key: string;
  label: string;
  fileCount: number;
  quotations: QuotationNode[];
}

interface CategoryNode {
  key: string;
  label: string;
  fileCount: number;
  clients: ClientNode[];
}

interface TypeNode {
  key: string;
  label: string;
  fileCount: number;
  categories: CategoryNode[];
}

const route = useRoute();
const router = useRouter();
const { setPageMeta } = usePageShell();

const files = ref<DocumentFileDto[]>([]);
const summary = ref<FilesSummaryDto>({
  totalFiles: 0,
  totalBytes: 0,
  syncedCount: 0,
  pendingUploadCount: 0,
  cloudOnlyCount: 0,
  linkedDocumentsCount: 0,
});
const categories = ref<CategoryDto[]>([]);
const contacts = ref<ContactDto[]>([]);
const quotations = ref<QuotationSummaryDto[]>([]);

const loading = ref(false);
const viewMode = ref<ViewMode>("tree");
const selectedModule = ref<string>("quotations");
const selectedType = ref<string>("");
const selectedCategoryId = ref<string>("");
const selectedContactId = ref<string>("");
const selectedDocId = ref<string>(
  typeof route.query.doc === "string" ? route.query.doc : "",
);
const searchQuery = ref("");

// Subida rápida / directa desde cualquier nodo
const uploadTargetDocId = ref<string | null>(
  typeof route.query.doc === "string" && route.query.doc ? route.query.doc : null,
);
const quickFileInputEl = ref<HTMLInputElement | null>(null);
const quickFolderInputEl = ref<HTMLInputElement | null>(null);
const rowFileInputEl = ref<HTMLInputElement | null>(null);
const rowFolderInputEl = ref<HTMLInputElement | null>(null);
const rowUploadDocId = ref<string | null>(null);

const uploadProgress = ref<{ done: number; total: number; currentName: string } | null>(null);
const errorMessage = ref<string | null>(null);
const syncCloudActive = ref(false);

// Vista previa de imagen local
const previewModal = ref<{ fileName: string; dataUrl: string } | null>(null);

// Estado de nodos colapsados en el árbol
const collapsedNodes = ref<Record<string, boolean>>({});

function toggleNode(nodeKey: string) {
  collapsedNodes.value[nodeKey] = !collapsedNodes.value[nodeKey];
}

function isCollapsed(nodeKey: string): boolean {
  return Boolean(collapsedNodes.value[nodeKey]);
}

const TYPE_META: Record<string, string> = {
  production: "🏭 Producción",
  product_sale: "🛒 Productos",
  service: "🛠️ Servicios",
};

const quotationOptions = computed<RelationOption[]>(() =>
  quotations.value.map((q) => ({
    id: q.id,
    icon: q.icon,
    title: `${q.folio} · ${q.title}`,
    subtitle: [q.categoryName, q.contactName].filter(Boolean).join(" · ") || null,
  })),
);

const clientFilterOptions = computed(() => {
  const seen = new Map<string, string>();
  for (const c of contacts.value) {
    seen.set(c.id, c.displayName);
  }
  for (const f of files.value) {
    if (f.contactId && f.contactName && !seen.has(f.contactId)) {
      seen.set(f.contactId, f.contactName);
    }
  }
  return Array.from(seen.entries())
    .map(([id, name]) => ({ id, name }))
    .sort((a, b) => a.name.localeCompare(b.name));
});

const selectedDocLabel = computed(() => {
  if (!selectedDocId.value) return "";
  const q = quotations.value.find((x) => x.id === selectedDocId.value);
  if (q) return `${q.folio} · ${q.title}`;
  const f = files.value.find((x) => x.documentId === selectedDocId.value);
  if (f?.documentFolio || f?.documentTitle) {
    return `${f.documentFolio ?? ""} · ${f.documentTitle ?? ""}`.trim();
  }
  return selectedDocId.value;
});

const hasActiveFilters = computed(() =>
  Boolean(
    selectedType.value ||
      selectedCategoryId.value ||
      selectedContactId.value ||
      selectedDocId.value ||
      searchQuery.value.trim(),
  ),
);

function clearFilters() {
  selectedType.value = "";
  selectedCategoryId.value = "";
  selectedContactId.value = "";
  selectedDocId.value = "";
  searchQuery.value = "";
  if (route.query.doc) {
    router.replace({ path: "/archivos", query: {} });
  }
}

function clearDocFilter() {
  selectedDocId.value = "";
  if (route.query.doc) {
    router.replace({ path: "/archivos", query: {} });
  }
}

// Árbol jerárquico: Tipo -> Categoría -> Cliente -> Cotización -> Subcarpetas/Archivos
const treeNodes = computed<TypeNode[]>(() => {
  const typeMap = new Map<
    string,
    Map<
      string,
      {
        label: string;
        clients: Map<
          string,
          {
            label: string;
            docs: Map<
              string,
              {
                folio: string;
                title: string;
                files: DocumentFileDto[];
              }
            >;
          }
        >;
      }
    >
  >();

  for (const f of files.value) {
    const typeKey = f.quotationType || "other";
    if (!typeMap.has(typeKey)) typeMap.set(typeKey, new Map());
    const catMap = typeMap.get(typeKey)!;

    const catKey = f.categoryId || "__none__";
    const catLabel = f.categoryName || "Sin categoría";
    if (!catMap.has(catKey)) catMap.set(catKey, { label: catLabel, clients: new Map() });
    const catEntry = catMap.get(catKey)!;

    const cliKey = f.contactId || "__none__";
    const cliLabel = f.contactName || "Sin cliente / Uso general";
    if (!catEntry.clients.has(cliKey)) {
      catEntry.clients.set(cliKey, { label: cliLabel, docs: new Map() });
    }
    const cliEntry = catEntry.clients.get(cliKey)!;

    const docKey = f.documentId;
    if (!cliEntry.docs.has(docKey)) {
      cliEntry.docs.set(docKey, {
        folio: f.documentFolio || docKey,
        title: f.documentTitle || "Cotización",
        files: [],
      });
    }
    cliEntry.docs.get(docKey)!.files.push(f);
  }

  const typesOrder = ["production", "product_sale", "service", "other"];
  const result: TypeNode[] = [];

  for (const typeKey of Array.from(typeMap.keys()).sort(
    (a, b) => typesOrder.indexOf(a) - typesOrder.indexOf(b),
  )) {
    const catMap = typeMap.get(typeKey)!;
    const catNodes: CategoryNode[] = [];
    let typeFileCount = 0;

    for (const [catKey, catEntry] of Array.from(catMap.entries()).sort((a, b) =>
      a[1].label.localeCompare(b[1].label),
    )) {
      const clientNodes: ClientNode[] = [];
      let catFileCount = 0;

      for (const [cliKey, cliEntry] of Array.from(cliEntryEntries(catEntry.clients)).sort((a, b) =>
        a[1].label.localeCompare(b[1].label),
      )) {
        const docNodes: QuotationNode[] = [];
        let cliFileCount = 0;

        for (const [docKey, docEntry] of Array.from(cliEntry.docs.entries()).sort((a, b) =>
          a[1].folio.localeCompare(b[1].folio),
        )) {
          const docFileCount = docEntry.files.length;
          const totalBytes = docEntry.files.reduce((s, x) => s + x.sizeBytes, 0);
          cliFileCount += docFileCount;
          docNodes.push({
            key: `doc:${typeKey}:${catKey}:${cliKey}:${docKey}`,
            documentId: docKey,
            folio: docEntry.folio,
            title: docEntry.title,
            totalBytes,
            fileCount: docFileCount,
            files: docEntry.files,
          });
        }

        catFileCount += cliFileCount;
        clientNodes.push({
          key: `cli:${typeKey}:${catKey}:${cliKey}`,
          label: cliEntry.label,
          fileCount: cliFileCount,
          quotations: docNodes,
        });
      }

      typeFileCount += catFileCount;
      catNodes.push({
        key: `cat:${typeKey}:${catKey}`,
        label: catEntry.label,
        fileCount: catFileCount,
        clients: clientNodes,
      });
    }

    result.push({
      key: `type:${typeKey}`,
      label: TYPE_META[typeKey] ?? "📄 Otros",
      fileCount: typeFileCount,
      categories: catNodes,
    });
  }

  return result;
});

function cliEntryEntries<K, V>(map: Map<K, V>): Iterable<[K, V]> {
  return map.entries();
}

function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

function fileIcon(fileName: string, mimeType: string): string {
  const lower = fileName.toLowerCase();
  if (mimeType.startsWith("image/") || /\.(png|jpe?g|webp|gif|svg)$/.test(lower)) return "🖼️";
  if (/\.(stl|3mf|obj|step|stp|gcode)$/.test(lower)) return "🧊";
  if (/\.(pdf)$/.test(lower)) return "📕";
  if (/\.(zip|rar|7z|tar|gz)$/.test(lower)) return "🗜️";
  if (/\.(ai|psd|cdr|blend|f3d)$/.test(lower)) return "🎨";
  return "📄";
}

function transferBadge(status: DocumentFileDto["transferStatus"]) {
  if (status === "synced") return { label: "✅ Sincronizado", tone: "green" as const };
  if (status === "pending_download") return { label: "☁️ Solo en nube", tone: "blue" as const };
  return { label: "⏳ Pendiente subir", tone: "amber" as const };
}

function fileToBase64(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onload = () => {
      const res = typeof reader.result === "string" ? reader.result : "";
      const comma = res.indexOf(",");
      resolve(comma >= 0 ? res.slice(comma + 1) : res);
    };
    reader.onerror = () => reject(reader.error ?? new Error("Error leyendo archivo"));
    reader.readAsDataURL(file);
  });
}

async function loadMetadata() {
  const [cats, cts, quots, syncCfg] = await Promise.all([
    api.quotations.listCategories(),
    api.contacts.list(),
    api.quotations.list(),
    api.sync.getConfig().catch(() => null),
  ]);
  categories.value = cats;
  contacts.value = cts;
  quotations.value = quots;
  syncCloudActive.value = syncCfg?.syncMode === "hybrid_cloud";
  if (!uploadTargetDocId.value && quots.length > 0) {
    uploadTargetDocId.value = quots[0].id;
  }
}

async function loadFiles() {
  loading.value = true;
  errorMessage.value = null;
  try {
    const [list, sum] = await Promise.all([
      api.files.list({
        moduleCode: selectedModule.value || null,
        documentId: selectedDocId.value || null,
        quotationType: selectedType.value || null,
        categoryId: selectedCategoryId.value || null,
        contactId: selectedContactId.value || null,
        search: searchQuery.value.trim() || null,
      }),
      api.files.summary(),
    ]);
    files.value = list;
    summary.value = sum;
  } catch (e) {
    errorMessage.value = String(e);
  } finally {
    loading.value = false;
  }
}

async function attachEntriesToDoc(
  docId: string,
  entries: { file: File; relativeFolder: string }[],
) {
  if (!docId || entries.length === 0) return;
  errorMessage.value = null;
  uploadProgress.value = { done: 0, total: entries.length, currentName: entries[0].file.name };
  try {
    for (let i = 0; i < entries.length; i++) {
      const { file, relativeFolder } = entries[i];
      uploadProgress.value = { done: i, total: entries.length, currentName: file.name };
      const bytesBase64 = await fileToBase64(file);
      const saved = await api.files.save({
        moduleCode: "quotations",
        documentId: docId,
        relativeFolder,
        fileName: file.name,
        mimeType: file.type || null,
        bytesBase64,
      });
      if (syncCloudActive.value) {
        try {
          await api.files.upload(saved.id);
        } catch {
          // Queda en pending_upload si falla red/bucket
        }
      }
      uploadProgress.value = { done: i + 1, total: entries.length, currentName: file.name };
    }
    await loadFiles();
  } catch (e) {
    errorMessage.value = String(e);
  } finally {
    uploadProgress.value = null;
  }
}

async function onQuickFilesChange(event: Event, isFolder: boolean, targetId?: string | null) {
  const input = event.target as HTMLInputElement;
  const list = Array.from(input.files ?? []);
  input.value = "";
  const docId = targetId ?? uploadTargetDocId.value;
  if (!docId || list.length === 0) return;
  const entries = list.map((file) => {
    if (!isFolder) return { file, relativeFolder: "" };
    const rel = (file as File & { webkitRelativePath?: string }).webkitRelativePath || "";
    const parts = rel.split("/").filter(Boolean);
    const relativeFolder = parts.length > 1 ? parts.slice(0, -1).join("/") : "";
    return { file, relativeFolder };
  });
  await attachEntriesToDoc(docId, entries);
}

function triggerRowAttach(docId: string, isFolder: boolean) {
  rowUploadDocId.value = docId;
  if (isFolder) rowFolderInputEl.value?.click();
  else rowFileInputEl.value?.click();
}

async function handleOpenFile(id: string) {
  errorMessage.value = null;
  try {
    await api.files.open(id);
  } catch (e) {
    errorMessage.value = String(e);
  }
}

async function handleOpenFolder(docId: string) {
  errorMessage.value = null;
  try {
    await api.files.openFolder("quotations", docId);
  } catch (e) {
    errorMessage.value = String(e);
  }
}

async function handleUploadFile(id: string) {
  errorMessage.value = null;
  try {
    await api.files.upload(id);
    await loadFiles();
  } catch (e) {
    errorMessage.value = String(e);
  }
}

async function handleUploadAllPending() {
  const pending = files.value.filter((f) => f.transferStatus === "pending_upload");
  if (pending.length === 0) return;
  errorMessage.value = null;
  uploadProgress.value = { done: 0, total: pending.length, currentName: pending[0].fileName };
  try {
    for (let i = 0; i < pending.length; i++) {
      uploadProgress.value = {
        done: i,
        total: pending.length,
        currentName: pending[i].fileName,
      };
      await api.files.upload(pending[i].id);
      uploadProgress.value = {
        done: i + 1,
        total: pending.length,
        currentName: pending[i].fileName,
      };
    }
    await loadFiles();
  } catch (e) {
    errorMessage.value = String(e);
  } finally {
    uploadProgress.value = null;
  }
}

async function handleDownloadFile(id: string) {
  errorMessage.value = null;
  try {
    await api.files.download(id);
    await loadFiles();
  } catch (e) {
    errorMessage.value = String(e);
  }
}

async function handlePreviewImage(f: DocumentFileDto) {
  errorMessage.value = null;
  try {
    const dataUrl = await api.files.readDataUrl(f.id);
    if (!dataUrl) {
      errorMessage.value = "Vista previa no disponible localmente.";
      return;
    }
    previewModal.value = { fileName: f.fileName, dataUrl };
  } catch (e) {
    errorMessage.value = String(e);
  }
}

async function handleDeleteFile(id: string) {
  errorMessage.value = null;
  try {
    await api.files.delete(id);
    await loadFiles();
  } catch (e) {
    errorMessage.value = String(e);
  }
}

watch(
  () => route.query.doc,
  (val) => {
    const next = typeof val === "string" ? val : "";
    selectedDocId.value = next;
    if (next) uploadTargetDocId.value = next;
    loadFiles();
  },
);

watch([selectedModule, selectedType, selectedCategoryId, selectedContactId, searchQuery], () => {
  loadFiles();
});

onMounted(async () => {
  setPageMeta({
    breadcrumbs: [{ icon: "📁", label: "Archivos" }],
  });
  await loadMetadata();
  await loadFiles();
});
</script>

<template>
  <div class="max-w-[1040px] mx-auto px-4 sm:px-8 py-5 sm:py-10 flex flex-col gap-6">
    <!-- Encabezado estilo Notion -->
    <div>
      <div class="text-[38px] sm:text-[52px] leading-none mb-2.5 sm:mb-3 select-none">📁</div>
      <div class="flex flex-wrap items-end justify-between gap-3 sm:gap-4">
        <div>
          <h1 class="text-2xl sm:text-3xl font-bold tracking-tight text-pc-text">Archivos</h1>
          <p class="text-sm text-pc-muted mt-1">
            Almacenamiento local y en la nube organizado por tipo de cotización, categoría y cliente
          </p>
        </div>

        <div class="flex flex-wrap items-center gap-2">
          <div class="inline-flex bg-pc-sidebar p-0.5 rounded-[7px] border border-pc-border">
            <button
              type="button"
              @click="viewMode = 'tree'"
              class="px-2.5 py-1 rounded-[5px] text-xs font-medium transition-colors cursor-pointer"
              :class="viewMode === 'tree' ? 'bg-pc-bg text-pc-text shadow-xs' : 'text-pc-muted hover:text-pc-text'"
            >
              🌳 Árbol organizado
            </button>
            <button
              type="button"
              @click="viewMode = 'table'"
              class="px-2.5 py-1 rounded-[5px] text-xs font-medium transition-colors cursor-pointer"
              :class="viewMode === 'table' ? 'bg-pc-bg text-pc-text shadow-xs' : 'text-pc-muted hover:text-pc-text'"
            >
              📋 Tabla
            </button>
          </div>

          <PcButton
            v-if="summary.pendingUploadCount > 0"
            size="sm"
            variant="ink"
            @click="handleUploadAllPending"
          >
            ☁️ Subir pendientes ({{ summary.pendingUploadCount }})
          </PcButton>
        </div>
      </div>
    </div>

    <!-- Tarjetas resumen KPI -->
    <div class="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-6 gap-2.5">
      <div class="p-3 rounded-[9px] border border-pc-border bg-pc-sidebar/40">
        <div class="text-[11px] text-pc-muted">Archivos</div>
        <div class="text-lg font-bold text-pc-text tabular-nums">{{ summary.totalFiles }}</div>
      </div>
      <div class="p-3 rounded-[9px] border border-pc-border bg-pc-sidebar/40">
        <div class="text-[11px] text-pc-muted">Peso total</div>
        <div class="text-lg font-bold text-pc-text tabular-nums">
          {{ formatBytes(summary.totalBytes) }}
        </div>
      </div>
      <div class="p-3 rounded-[9px] border border-pc-border bg-pc-sidebar/40">
        <div class="text-[11px] text-pc-muted">Cotizaciones</div>
        <div class="text-lg font-bold text-pc-text tabular-nums">{{ summary.linkedDocumentsCount }}</div>
      </div>
      <div class="p-3 rounded-[9px] border border-pc-border bg-pc-sidebar/40">
        <div class="text-[11px] text-pc-muted">En nube</div>
        <div class="text-lg font-bold text-emerald-600 dark:text-emerald-400 tabular-nums">
          {{ summary.syncedCount }}
        </div>
      </div>
      <div class="p-3 rounded-[9px] border border-pc-border bg-pc-sidebar/40">
        <div class="text-[11px] text-pc-muted">Por subir</div>
        <div class="text-lg font-bold text-amber-600 dark:text-amber-400 tabular-nums">
          {{ summary.pendingUploadCount }}
        </div>
      </div>
      <div class="p-3 rounded-[9px] border border-pc-border bg-pc-sidebar/40">
        <div class="text-[11px] text-pc-muted">Solo en nube</div>
        <div class="text-lg font-bold text-sky-600 dark:text-sky-400 tabular-nums">
          {{ summary.cloudOnlyCount }}
        </div>
      </div>
    </div>

    <!-- Filtros + Barra rápida de carga -->
    <div class="flex flex-col gap-3 p-3.5 rounded-[10px] border border-pc-border bg-pc-sidebar/40">
      <div class="flex flex-wrap items-center gap-2">
        <select
          v-model="selectedModule"
          class="px-2.5 py-1.5 text-xs bg-pc-bg border border-pc-border rounded-[7px] text-pc-text outline-none cursor-pointer"
        >
          <option value="quotations">📄 Módulo: Cotizaciones</option>
        </select>

        <select
          v-model="selectedType"
          class="px-2.5 py-1.5 text-xs bg-pc-bg border border-pc-border rounded-[7px] text-pc-text outline-none cursor-pointer"
        >
          <option value="">Todos los tipos</option>
          <option value="production">🏭 Producción</option>
          <option value="product_sale">🛒 Productos</option>
          <option value="service">🛠️ Servicios</option>
        </select>

        <select
          v-model="selectedCategoryId"
          class="px-2.5 py-1.5 text-xs bg-pc-bg border border-pc-border rounded-[7px] text-pc-text outline-none cursor-pointer"
        >
          <option value="">Todas las categorías</option>
          <option value="__none__">Sin categoría</option>
          <option v-for="c in categories" :key="c.id" :value="c.id">
            🏷️ {{ c.name }}
          </option>
        </select>

        <select
          v-model="selectedContactId"
          class="px-2.5 py-1.5 text-xs bg-pc-bg border border-pc-border rounded-[7px] text-pc-text outline-none cursor-pointer"
        >
          <option value="">Todos los clientes</option>
          <option value="__none__">Sin cliente</option>
          <option v-for="cl in clientFilterOptions" :key="cl.id" :value="cl.id">
            👤 {{ cl.name }}
          </option>
        </select>

        <input
          v-model="searchQuery"
          type="text"
          placeholder="Buscar archivo, carpeta, folio o título..."
          class="flex-1 min-w-[200px] px-3 py-1.5 text-xs bg-pc-bg border border-pc-border rounded-[7px] text-pc-text placeholder:text-pc-faint outline-none focus:border-pc-accent-strong"
        />

        <PcButton v-if="hasActiveFilters" size="sm" variant="ghost" @click="clearFilters">
          Limpiar
        </PcButton>
      </div>

      <!-- Chip si viene filtrado por ?doc= -->
      <div v-if="selectedDocId" class="flex flex-wrap items-center gap-2 text-xs">
        <PcBadge tone="blue">
          Filtrado por cotización: {{ selectedDocLabel }}
        </PcBadge>
        <button
          type="button"
          @click="clearDocFilter"
          class="text-pc-accent-strong hover:underline cursor-pointer"
        >
          Mostrar todos
        </button>
      </div>

      <!-- Barra rápida para subir archivos directo a una cotización -->
      <div class="flex flex-wrap items-center gap-2 pt-2 border-t border-pc-border/60">
        <span class="text-xs text-pc-muted">Subir a cotización:</span>
        <div class="w-64 max-w-full">
          <RelationPicker
            :model-value="uploadTargetDocId"
            :options="quotationOptions"
            placeholder="Elegir cotización..."
            @update:model-value="uploadTargetDocId = $event"
          />
        </div>
        <input
          ref="quickFileInputEl"
          type="file"
          multiple
          class="hidden"
          @change="onQuickFilesChange($event, false)"
        />
        <input
          ref="quickFolderInputEl"
          type="file"
          webkitdirectory
          multiple
          class="hidden"
          @change="onQuickFilesChange($event, true)"
        />
        <PcButton
          size="sm"
          variant="soft"
          :disabled="!uploadTargetDocId"
          @click="quickFileInputEl?.click()"
        >
          📄 Adjuntar archivos
        </PcButton>
        <PcButton
          size="sm"
          variant="soft"
          :disabled="!uploadTargetDocId"
          @click="quickFolderInputEl?.click()"
        >
          📂 Adjuntar carpeta
        </PcButton>
      </div>

      <div v-if="uploadProgress" class="text-xs text-pc-accent-strong font-medium">
        Subiendo {{ uploadProgress.done }} de {{ uploadProgress.total }}:
        <span class="font-mono">{{ uploadProgress.currentName }}</span>
      </div>
      <div v-if="errorMessage" class="text-xs text-red-500">{{ errorMessage }}</div>
    </div>

    <!-- Inputs ocultos para botones por fila de cotización -->
    <input
      ref="rowFileInputEl"
      type="file"
      multiple
      class="hidden"
      @change="onQuickFilesChange($event, false, rowUploadDocId)"
    />
    <input
      ref="rowFolderInputEl"
      type="file"
      webkitdirectory
      multiple
      class="hidden"
      @change="onQuickFilesChange($event, true, rowUploadDocId)"
    />

    <!-- Estado vacío -->
    <div v-if="loading && files.length === 0" class="py-10 text-center text-sm text-pc-muted">
      Cargando archivos...
    </div>
    <div
      v-else-if="files.length === 0"
      class="py-10 px-4 text-center rounded-[10px] border border-dashed border-pc-border text-sm text-pc-muted"
    >
      No hay archivos registrados con los filtros actuales. Selecciona una cotización arriba para adjuntar archivos o carpetas completas.
    </div>

    <!-- VISTA 1: ÁRBOL ORGANIZADO (Tipo -> Categoría -> Cliente -> Cotización -> Subcarpetas/Archivos) -->
    <div v-else-if="viewMode === 'tree'" class="flex flex-col gap-4">
      <section
        v-for="typeNode in treeNodes"
        :key="typeNode.key"
        class="rounded-[10px] border border-pc-border bg-pc-bg overflow-hidden"
      >
        <button
          type="button"
          @click="toggleNode(typeNode.key)"
          class="w-full flex items-center justify-between gap-2 px-4 py-2.5 bg-pc-sidebar/60 border-b border-pc-border text-left cursor-pointer hover:bg-pc-hover/50"
        >
          <span class="flex items-center gap-2 font-semibold text-sm text-pc-text">
            <span class="text-xs text-pc-muted">{{ isCollapsed(typeNode.key) ? '▸' : '▾' }}</span>
            <span>{{ typeNode.label }}</span>
          </span>
          <PcBadge tone="neutral">{{ typeNode.fileCount }} archivos</PcBadge>
        </button>

        <div v-show="!isCollapsed(typeNode.key)" class="p-3 flex flex-col gap-3">
          <div
            v-for="catNode in typeNode.categories"
            :key="catNode.key"
            class="pl-2 sm:pl-3 border-l-2 border-pc-border/70 flex flex-col gap-2"
          >
            <button
              type="button"
              @click="toggleNode(catNode.key)"
              class="flex items-center justify-between gap-2 text-left py-1 cursor-pointer hover:text-pc-accent-strong"
            >
              <span class="flex items-center gap-1.5 text-sm font-semibold text-pc-text">
                <span class="text-xs text-pc-muted">{{ isCollapsed(catNode.key) ? '▸' : '▾' }}</span>
                <span>🏷️ {{ catNode.label }}</span>
              </span>
              <span class="text-xs text-pc-muted tabular-nums">{{ catNode.fileCount }}</span>
            </button>

            <div v-show="!isCollapsed(catNode.key)" class="flex flex-col gap-2.5">
              <div
                v-for="cliNode in catNode.clients"
                :key="cliNode.key"
                class="pl-2 sm:pl-4 border-l border-pc-border/60 flex flex-col gap-2"
              >
                <button
                  type="button"
                  @click="toggleNode(cliNode.key)"
                  class="flex items-center justify-between gap-2 text-left py-0.5 cursor-pointer"
                >
                  <span class="flex items-center gap-1.5 text-xs font-medium text-pc-muted">
                    <span>{{ isCollapsed(cliNode.key) ? '▸' : '▾' }}</span>
                    <span>👤 {{ cliNode.label }}</span>
                  </span>
                  <span class="text-[11px] text-pc-faint tabular-nums">{{ cliNode.fileCount }}</span>
                </button>

                <div v-show="!isCollapsed(cliNode.key)" class="flex flex-col gap-2.5">
                  <div
                    v-for="qNode in cliNode.quotations"
                    :key="qNode.key"
                    class="rounded-[8px] border border-pc-border bg-pc-sidebar/25 overflow-hidden"
                  >
                    <div class="flex flex-wrap items-center justify-between gap-2 px-3 py-2 bg-pc-sidebar/45 border-b border-pc-border/70">
                      <button
                        type="button"
                        @click="toggleNode(qNode.key)"
                        class="flex items-center gap-2 text-left min-w-0 cursor-pointer"
                      >
                        <span class="text-xs text-pc-muted">{{ isCollapsed(qNode.key) ? '▸' : '▾' }}</span>
                        <span class="text-xs font-mono text-pc-muted">{{ qNode.folio }}</span>
                        <span class="text-sm font-semibold text-pc-text truncate">{{ qNode.title }}</span>
                        <PcBadge tone="neutral">{{ qNode.fileCount }} · {{ formatBytes(qNode.totalBytes) }}</PcBadge>
                      </button>

                      <div class="flex flex-wrap items-center gap-1">
                        <PcButton size="sm" variant="ghost" @click="triggerRowAttach(qNode.documentId, false)">
                          + Archivos
                        </PcButton>
                        <PcButton size="sm" variant="ghost" @click="triggerRowAttach(qNode.documentId, true)">
                          + Carpeta
                        </PcButton>
                        <PcButton size="sm" variant="ghost" @click="handleOpenFolder(qNode.documentId)">
                          📂 Carpeta local
                        </PcButton>
                        <PcButton
                          size="sm"
                          variant="soft"
                          @click="router.push(`/cotizaciones/${qNode.documentId}`)"
                        >
                          📄 Cotización
                        </PcButton>
                      </div>
                    </div>

                    <div v-show="!isCollapsed(qNode.key)" class="p-2.5">
                      <ProjectFilesTree
                        :files="qNode.files"
                        :allow-preview="true"
                        @preview="handlePreviewImage"
                        @open="handleOpenFile"
                        @upload="handleUploadFile"
                        @download="handleDownloadFile"
                        @delete="handleDeleteFile"
                      />
                    </div>
                  </div>
                </div>
              </div>
            </div>
          </div>
        </div>
      </section>
    </div>

    <!-- VISTA 2: TABLA -->
    <div v-else class="border border-pc-border rounded-[8px] overflow-x-auto bg-pc-bg">
      <table class="w-full min-w-[840px] text-sm border-collapse">
        <thead>
          <tr class="bg-pc-sidebar border-b border-pc-border text-xs text-pc-muted">
            <th class="py-2 px-3 text-left font-medium">Archivo / Subcarpeta</th>
            <th class="py-2 px-3 text-left font-medium">Cotización</th>
            <th class="py-2 px-3 text-left font-medium">Tipo</th>
            <th class="py-2 px-3 text-left font-medium">Categoría</th>
            <th class="py-2 px-3 text-left font-medium">Cliente</th>
            <th class="py-2 px-3 text-right font-medium">Tamaño</th>
            <th class="py-2 px-3 text-left font-medium">Estado nube</th>
            <th class="py-2 px-3 text-right font-medium">Acciones</th>
          </tr>
        </thead>
        <tbody>
          <tr
            v-for="f in files"
            :key="f.id"
            class="border-b border-pc-border/60 hover:bg-pc-hover/40"
          >
            <td class="py-2 px-3">
              <div class="flex items-center gap-2">
                <span>{{ fileIcon(f.fileName, f.mimeType) }}</span>
                <div class="min-w-0">
                  <div class="font-medium text-pc-text truncate" :title="f.cloudKeyHint">
                    {{ f.fileName }}
                  </div>
                  <div class="text-[11px] text-pc-faint truncate">
                    📂 {{ f.relativeFolder || "(Raíz)" }}
                  </div>
                </div>
              </div>
            </td>
            <td class="py-2 px-3">
              <button
                type="button"
                @click="router.push(`/cotizaciones/${f.documentId}`)"
                class="text-left text-xs text-pc-accent-strong hover:underline cursor-pointer"
              >
                <span class="font-mono">{{ f.documentFolio }}</span>
                <span class="block text-pc-text">{{ f.documentTitle }}</span>
              </button>
            </td>
            <td class="py-2 px-3 text-xs text-pc-muted">
              {{ TYPE_META[f.quotationType || ''] ?? '—' }}
            </td>
            <td class="py-2 px-3">
              <PcBadge v-if="f.categoryName" tone="blue">{{ f.categoryName }}</PcBadge>
              <span v-else class="text-xs text-pc-faint">Sin categoría</span>
            </td>
            <td class="py-2 px-3 text-xs text-pc-muted">
              {{ f.contactName || "Sin cliente" }}
            </td>
            <td class="py-2 px-3 text-right text-xs tabular-nums text-pc-muted">
              {{ formatBytes(f.sizeBytes) }}
            </td>
            <td class="py-2 px-3">
              <PcBadge :tone="transferBadge(f.transferStatus).tone">
                {{ transferBadge(f.transferStatus).label }}
              </PcBadge>
            </td>
            <td class="py-2 px-3 text-right">
              <div class="inline-flex items-center gap-1">
                <PcButton
                  v-if="f.mimeType.startsWith('image/') && f.transferStatus !== 'pending_download'"
                  size="sm"
                  variant="ghost"
                  @click="handlePreviewImage(f)"
                >
                  👁️
                </PcButton>
                <PcButton
                  v-if="f.transferStatus !== 'pending_download'"
                  size="sm"
                  variant="ghost"
                  @click="handleOpenFile(f.id)"
                >
                  Abrir
                </PcButton>
                <PcButton
                  v-if="f.transferStatus === 'pending_upload'"
                  size="sm"
                  variant="soft"
                  @click="handleUploadFile(f.id)"
                >
                  ☁️
                </PcButton>
                <PcButton
                  v-if="f.transferStatus === 'pending_download'"
                  size="sm"
                  variant="soft"
                  @click="handleDownloadFile(f.id)"
                >
                  ⬇️
                </PcButton>
                <PcButton size="sm" variant="ghost" @click="handleDeleteFile(f.id)">
                  🗑️
                </PcButton>
              </div>
            </td>
          </tr>
        </tbody>
      </table>
    </div>

    <!-- Modal vista previa de imagen -->
    <Teleport to="body">
      <div
        v-if="previewModal"
        class="fixed inset-0 z-50 bg-black/60 flex items-center justify-center p-4"
        @click.self="previewModal = null"
      >
        <div class="max-w-[780px] max-h-[85vh] bg-pc-bg border border-pc-border rounded-[10px] shadow-2xl p-4 flex flex-col gap-3">
          <div class="flex items-center justify-between gap-3">
            <h3 class="text-sm font-semibold text-pc-text truncate">{{ previewModal.fileName }}</h3>
            <button
              type="button"
              @click="previewModal = null"
              class="text-pc-muted hover:text-pc-text cursor-pointer"
            >
              ✕
            </button>
          </div>
          <img
            :src="previewModal.dataUrl"
            :alt="previewModal.fileName"
            class="max-h-[70vh] object-contain rounded-[6px]"
          />
        </div>
      </div>
    </Teleport>
  </div>
</template>

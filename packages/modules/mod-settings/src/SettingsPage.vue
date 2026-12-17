<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import {
  api,
  formatDateShort,
  type SyncConfigDto,
  type SyncConflictDto,
  type SyncProvider,
  type SyncStatusDto,
  type RemoteWorkspaceSummaryDto,
  type UpdateSettingsInput,
  type UpdateSyncConfigInput,
} from "@pingu/core-contracts";
import {
  Callout,
  DocumentPageTemplate,
  MoneyInput,
  PcBadge,
  PcButton,
  PcInlineInput,
  PercentInput,
  PropertyRow,
  RoundingControl,
  usePageShell,
  useTheme,
  type ThemeColorMode,
} from "@pingu/design-system";

const { setPageMeta, setSaveStatus, refreshSidebar } = usePageShell();
const {
  state: themeState,
  presets: themePresets,
  setMode: setThemeMode,
  setPreset: setThemePreset,
  setCustomHex: setThemeCustomHex,
} = useTheme();

const THEME_MODES: { id: ThemeColorMode; label: string; icon: string }[] = [
  { id: "light", label: "Claro", icon: "☀️" },
  { id: "dark", label: "Oscuro", icon: "🌙" },
  { id: "system", label: "Automático del sistema", icon: "🖥️" },
];

const loading = ref(true);
const saving = ref(false);
const dbPath = ref("");
const syncMode = ref("local_only");

// Cloud sync & devices state
const syncConfig = ref<SyncConfigDto | null>(null);
const syncStatus = ref<SyncStatusDto | null>(null);
const syncConflicts = ref<SyncConflictDto[]>([]);
const deviceNameInput = ref("");
const syncProviderInput = ref<SyncProvider>("s3");
const cloudEndpointInput = ref("");
const cloudTokenInput = ref("");
const s3BucketInput = ref("");
const s3RegionInput = ref("auto");
const s3PrefixInput = ref("pingu-sync");
const s3AccessKeyInput = ref("");
const s3SecretKeyInput = ref("");
const cloudIntervalInput = ref(30);
const syncBusy = ref(false);
const syncFeedback = ref<{ tone: "green" | "amber" | "red"; text: string } | null>(null);
const showJoinForm = ref(false);
const confirmResetDb = ref(false);
const joinWorkspaceIdInput = ref("");
const discoveredS3Workspaces = ref<RemoteWorkspaceSummaryDto[]>([]);
const copiedWorkspaceId = ref(false);

const normalizedPrefixPreview = computed(() => {
  const clean = (s3PrefixInput.value || "")
    .trim()
    .replace(/\\/g, "/")
    .replace(/^\/+|\/+$/g, "");
  return clean || "pingu-sync";
});

const form = ref<UpdateSettingsInput>({
  businessDisplayName: "",
  taxId: "",
  phone: "",
  address: "",
  baseCurrency: "MXN",
  electricityKwhCostScaled: 30000,
  defaultWasteBps: 500,
  defaultTaxRateBps: 1600,
  defaultProfitMarginBps: 10000,
  defaultRoundingMode: "none",
  defaultRoundingStepScaled: 10000,
  defaultRoundingTarget: "with_tax",
  noteFooterText: "",
});

let saveTimer: ReturnType<typeof setTimeout> | null = null;

function scheduleSave() {
  if (loading.value) return;
  setSaveStatus("saving");
  if (saveTimer) clearTimeout(saveTimer);
  saveTimer = setTimeout(async () => {
    try {
      await api.settings.update(form.value);
      setSaveStatus("saved");
    } catch (e) {
      console.error(e);
      setSaveStatus("idle");
    }
  }, 600);
}

async function saveNow() {
  if (saving.value) return;
  saving.value = true;
  setSaveStatus("saving");
  try {
    await api.settings.update(form.value);
    const updatedSync = await api.sync.updateConfig(
      buildSyncConfigPayload(syncMode.value === "hybrid_cloud" ? "hybrid_cloud" : "local_only"),
    );
    cloudTokenInput.value = "";
    s3SecretKeyInput.value = "";
    syncConfig.value = updatedSync;
    await loadSyncState(true);
    refreshSidebar();
    setSaveStatus("saved");
  } catch (e) {
    console.error(e);
    setSaveStatus("idle");
  } finally {
    saving.value = false;
  }
}

async function loadSyncState(syncFormInputs = true) {
  try {
    const [cfg, st, conf] = await Promise.all([
      api.sync.getConfig(),
      api.sync.getStatus(),
      api.sync.listConflicts(),
    ]);
    syncConfig.value = cfg;
    syncStatus.value = st;
    syncConflicts.value = conf;
    syncMode.value = cfg.syncMode;
    if (syncFormInputs) {
      const hasConfiguredCloud = Boolean(cfg.cloudEndpoint || cfg.s3Bucket);
      syncProviderInput.value = hasConfiguredCloud ? cfg.syncProvider : "s3";
      deviceNameInput.value = cfg.currentDevice.name;
      cloudEndpointInput.value =
        cfg.cloudEndpoint || (syncProviderInput.value === "gateway" ? "http://127.0.0.1:8787" : "");
      s3BucketInput.value = cfg.s3Bucket ?? "";
      s3RegionInput.value = cfg.s3Region || "auto";
      s3PrefixInput.value = cfg.s3Prefix || "pingu-sync";
      s3AccessKeyInput.value = cfg.s3AccessKey ?? "";
      cloudIntervalInput.value = cfg.autoSyncIntervalSecs || 30;
    }
  } catch (e) {
    console.error("Error cargando estado de sincronización:", e);
  }
}

function buildSyncConfigPayload(mode: "local_only" | "hybrid_cloud"): UpdateSyncConfigInput {
  return {
    syncMode: mode,
    syncProvider: syncProviderInput.value,
    cloudEndpoint: cloudEndpointInput.value.trim() || null,
    syncToken: cloudTokenInput.value.trim() || null,
    keepExistingToken: cloudTokenInput.value.trim().length === 0,
    s3Bucket: s3BucketInput.value.trim() || null,
    s3Region: s3RegionInput.value.trim() || "auto",
    s3Prefix: normalizedPrefixPreview.value,
    s3AccessKey: s3AccessKeyInput.value.trim() || null,
    s3SecretKey: s3SecretKeyInput.value.trim() || null,
    keepExistingS3Secret: s3SecretKeyInput.value.trim().length === 0,
    autoSyncIntervalSecs: Number(cloudIntervalInput.value) || 30,
  };
}

function selectSyncProvider(provider: SyncProvider) {
  syncProviderInput.value = provider;
  if (provider === "gateway" && !cloudEndpointInput.value.trim()) {
    cloudEndpointInput.value = "http://127.0.0.1:8787";
  } else if (provider === "s3" && cloudEndpointInput.value.trim() === "http://127.0.0.1:8787") {
    cloudEndpointInput.value = "";
  }
}

async function saveDeviceName() {
  const clean = deviceNameInput.value.trim();
  if (!clean || syncBusy.value) return;
  syncBusy.value = true;
  syncFeedback.value = null;
  try {
    const renamed = await api.sync.renameDevice(clean);
    deviceNameInput.value = renamed.name;
    await loadSyncState(false);
    refreshSidebar();
    syncFeedback.value = {
      tone: "green",
      text: `Dispositivo renombrado a "${renamed.name}".`,
    };
  } catch (e) {
    syncFeedback.value = { tone: "amber", text: String(e) };
  } finally {
    syncBusy.value = false;
  }
}

async function setSyncMode(nextMode: "local_only" | "hybrid_cloud") {
  syncMode.value = nextMode;
  await saveSyncSettings();
}

async function saveSyncSettings() {
  if (syncBusy.value) return;
  syncBusy.value = true;
  syncFeedback.value = null;
  try {
    const updated = await api.sync.updateConfig(
      buildSyncConfigPayload(syncMode.value === "hybrid_cloud" ? "hybrid_cloud" : "local_only"),
    );
    cloudTokenInput.value = "";
    s3SecretKeyInput.value = "";
    syncConfig.value = updated;
    await loadSyncState();
    refreshSidebar();
    syncFeedback.value = {
      tone: "green",
      text:
        updated.syncMode === "hybrid_cloud"
          ? "Configuración de nube guardada."
          : "Modo 100% Local activado.",
    };
  } catch (e) {
    syncFeedback.value = { tone: "amber", text: String(e) };
  } finally {
    syncBusy.value = false;
  }
}

async function testCloudConnection() {
  if (syncBusy.value) return;
  syncBusy.value = true;
  syncFeedback.value = null;
  try {
    await api.sync.testConnection({
      syncProvider: syncProviderInput.value,
      cloudEndpoint: cloudEndpointInput.value.trim() || null,
      syncToken: cloudTokenInput.value.trim() || null,
      s3Bucket: s3BucketInput.value.trim() || null,
      s3Region: s3RegionInput.value.trim() || "auto",
      s3Prefix: normalizedPrefixPreview.value,
      s3AccessKey: s3AccessKeyInput.value.trim() || null,
      s3SecretKey: s3SecretKeyInput.value.trim() || null,
    });
    const updated = await api.sync.updateConfig(
      buildSyncConfigPayload(syncMode.value === "hybrid_cloud" ? "hybrid_cloud" : "local_only"),
    );
    cloudTokenInput.value = "";
    s3SecretKeyInput.value = "";
    syncConfig.value = updated;
    await loadSyncState(true);
    refreshSidebar();
    syncFeedback.value = {
      tone: "green",
      text:
        syncProviderInput.value === "s3"
          ? `Conexión exitosa con el bucket S3 "${s3BucketInput.value.trim()}" (carpeta ${normalizedPrefixPreview.value}/) y configuración guardada.`
          : "Conexión exitosa con el servidor de sincronización y configuración guardada.",
    };
  } catch (e) {
    syncFeedback.value = {
      tone: "amber",
      text: `No se pudo conectar: ${String(e)}`,
    };
  } finally {
    syncBusy.value = false;
  }
}

async function triggerSyncNow() {
  if (syncBusy.value) return;
  syncBusy.value = true;
  syncFeedback.value = null;
  try {
    syncMode.value = "hybrid_cloud";
    await api.sync.updateConfig(buildSyncConfigPayload("hybrid_cloud"));
    cloudTokenInput.value = "";
    s3SecretKeyInput.value = "";
    const report = await api.sync.syncNow();
    await loadSyncState(true);
    refreshSidebar();
    syncFeedback.value = {
      tone: report.conflicts > 0 ? "amber" : "green",
      text: `Sincronización completada · Subidos: ${report.pushed}, Descargados: ${report.pulled}, Conflictos: ${report.conflicts}`,
    };
  } catch (e) {
    await loadSyncState(false);
    syncFeedback.value = { tone: "amber", text: `Error al sincronizar: ${String(e)}` };
  } finally {
    syncBusy.value = false;
  }
}

async function triggerFullUpload() {
  if (syncBusy.value) return;
  syncBusy.value = true;
  syncFeedback.value = null;
  try {
    syncMode.value = "hybrid_cloud";
    await api.sync.updateConfig(buildSyncConfigPayload("hybrid_cloud"));
    cloudTokenInput.value = "";
    s3SecretKeyInput.value = "";
    const report = await api.sync.enqueueFullWorkspace();
    await loadSyncState(true);
    refreshSidebar();
    syncFeedback.value = {
      tone: "green",
      text: `Espacio subido a la nube · Registros enviados: ${report.pushed}, Imágenes: ${report.blobsUploaded}`,
    };
  } catch (e) {
    await loadSyncState(false);
    syncFeedback.value = { tone: "amber", text: `Error al subir espacio: ${String(e)}` };
  } finally {
    syncBusy.value = false;
  }
}

async function searchS3WorkspacesForJoin() {
  if (syncBusy.value) return;
  syncBusy.value = true;
  syncFeedback.value = null;
  try {
    const list = await api.sync.listS3Workspaces({
      syncProvider: "s3",
      cloudEndpoint: cloudEndpointInput.value.trim() || null,
      s3Bucket: s3BucketInput.value.trim() || null,
      s3Region: s3RegionInput.value.trim() || "auto",
      s3Prefix: normalizedPrefixPreview.value,
      s3AccessKey: s3AccessKeyInput.value.trim() || null,
      s3SecretKey: s3SecretKeyInput.value.trim() || null,
    });
    discoveredS3Workspaces.value = list;
    if (list.length === 1) {
      joinWorkspaceIdInput.value = list[0].workspaceId;
    }
    syncFeedback.value =
      list.length > 0
        ? {
            tone: "green",
            text: `Se encontraron ${list.length} espacio${list.length === 1 ? "" : "s"} en el bucket.`,
          }
        : {
            tone: "amber",
            text: `No se encontraron espacios previos en ${s3BucketInput.value.trim()}/${normalizedPrefixPreview.value}/.`,
          };
  } catch (e) {
    syncFeedback.value = { tone: "amber", text: `Error buscando espacios: ${String(e)}` };
  } finally {
    syncBusy.value = false;
  }
}

async function joinExistingWorkspace() {
  const wsId = joinWorkspaceIdInput.value.trim();
  const ep = cloudEndpointInput.value.trim();
  if (!wsId || !ep || syncBusy.value) return;
  syncBusy.value = true;
  syncFeedback.value = null;
  try {
    const report = await api.sync.joinWorkspace({
      targetWorkspaceId: wsId,
      syncProvider: syncProviderInput.value,
      cloudEndpoint: ep,
      syncToken: cloudTokenInput.value.trim() || null,
      s3Bucket: s3BucketInput.value.trim() || null,
      s3Region: s3RegionInput.value.trim() || "auto",
      s3Prefix: normalizedPrefixPreview.value,
      s3AccessKey: s3AccessKeyInput.value.trim() || null,
      s3SecretKey: s3SecretKeyInput.value.trim() || null,
      autoSyncIntervalSecs: Number(cloudIntervalInput.value) || 30,
    });
    showJoinForm.value = false;
    joinWorkspaceIdInput.value = "";
    cloudTokenInput.value = "";
    s3SecretKeyInput.value = "";
    await loadSettings();
    refreshSidebar();
    syncFeedback.value = {
      tone: "green",
      text: `Vinculado al espacio ${wsId}. Descargados ${report.pulled} registros y ${report.blobsDownloaded} imágenes.`,
    };
  } catch (e) {
    syncFeedback.value = {
      tone: "amber",
      text: `No se pudo vincular el espacio: ${String(e)}`,
    };
  } finally {
    syncBusy.value = false;
  }
}

async function copyWorkspaceId() {
  if (!syncConfig.value) return;
  try {
    await navigator.clipboard.writeText(syncConfig.value.workspaceId);
    copiedWorkspaceId.value = true;
    setTimeout(() => {
      copiedWorkspaceId.value = false;
    }, 1800);
  } catch {
    // Fallback ignored
  }
}

async function resolveConflict(id: string, resolution: "local" | "remote") {
  if (syncBusy.value) return;
  syncBusy.value = true;
  try {
    await api.sync.resolveConflict(id, resolution);
    await loadSyncState();
    refreshSidebar();
    syncFeedback.value = {
      tone: "green",
      text:
        resolution === "local"
          ? "Conflicto resuelto conservando tu versión local (se subirá en la próxima sincronización)."
          : "Conflicto resuelto aplicando la versión de la nube.",
    };
  } catch (e) {
    syncFeedback.value = { tone: "amber", text: String(e) };
  } finally {
    syncBusy.value = false;
  }
}

async function loadSettings() {
  const boot = await api.app.bootstrap();
  dbPath.value = boot.dbPath;
  syncMode.value = boot.settings.syncMode;
  form.value = {
    businessDisplayName: boot.settings.businessDisplayName ?? "",
    taxId: boot.settings.taxId ?? "",
    phone: boot.settings.phone ?? "",
    address: boot.settings.address ?? "",
    baseCurrency: boot.settings.baseCurrency,
    electricityKwhCostScaled: boot.settings.electricityKwhCostScaled,
    defaultWasteBps: boot.settings.defaultWasteBps,
    defaultTaxRateBps: boot.settings.defaultTaxRateBps,
    defaultProfitMarginBps: boot.settings.defaultProfitMarginBps,
    defaultRoundingMode: boot.settings.defaultRoundingMode,
    defaultRoundingStepScaled: boot.settings.defaultRoundingStepScaled,
    defaultRoundingTarget: boot.settings.defaultRoundingTarget,
    noteFooterText: boot.settings.noteFooterText ?? "",
  };
  await loadSyncState();
}

async function resetLocalDatabase() {
  if (syncBusy.value) return;
  if (!confirmResetDb.value) {
    confirmResetDb.value = true;
    return;
  }
  syncBusy.value = true;
  syncFeedback.value = null;
  try {
    await api.app.resetLocalDatabase();
    window.dispatchEvent(new CustomEvent("pingu:reset-onboarding"));
  } catch (e) {
    syncFeedback.value = { tone: "red", text: `No se pudo reiniciar la BD local: ${String(e)}` };
    confirmResetDb.value = false;
  } finally {
    syncBusy.value = false;
  }
}

onMounted(async () => {
  setPageMeta({
    breadcrumbs: [{ icon: "⚙️", label: "Configuración" }],
    saveStatus: "idle",
  });
  await loadSettings();
  loading.value = false;
});
</script>

<template>
  <div v-if="loading" class="p-10 text-sm text-pc-muted">Cargando configuración...</div>

  <DocumentPageTemplate
    v-else
    mode="edit"
    icon="⚙️"
    title="Configuración del Espacio Local"
    subtitle="Valores predeterminados para cotizaciones, notas de venta y almacenamiento local"
    :readonly-title="true"
    :editable-icon="false"
    :can-duplicate="false"
    :can-delete="false"
    :saving="saving"
    @save="saveNow"
    @cancel="loadSettings"
  >
    <template #properties>
      <PropertyRow icon="🏢" label="Nombre comercial">
        <PcInlineInput
          :model-value="form.businessDisplayName ?? ''"
          placeholder="Mi Negocio"
          @update:model-value="form.businessDisplayName = $event; scheduleSave()"
        />
      </PropertyRow>
      <PropertyRow icon="🪪" label="RFC / Tax ID">
        <PcInlineInput
          :model-value="form.taxId ?? ''"
          placeholder="Opcional"
          @update:model-value="form.taxId = $event; scheduleSave()"
        />
      </PropertyRow>
      <PropertyRow icon="📞" label="Teléfono">
        <PcInlineInput
          :model-value="form.phone ?? ''"
          placeholder="Teléfono de contacto"
          @update:model-value="form.phone = $event; scheduleSave()"
        />
      </PropertyRow>
      <PropertyRow icon="📍" label="Dirección">
        <PcInlineInput
          :model-value="form.address ?? ''"
          placeholder="Dirección para notas"
          @update:model-value="form.address = $event; scheduleSave()"
        />
      </PropertyRow>
      <PropertyRow icon="💱" label="Moneda base">
        <PcInlineInput
          :model-value="form.baseCurrency"
          placeholder="MXN"
          @update:model-value="form.baseCurrency = $event || 'MXN'; scheduleSave()"
        />
      </PropertyRow>
    </template>

    <!-- Apariencia y Temas Dinámicos -->
    <section class="flex flex-col gap-2">
      <h2 class="text-base font-semibold text-pc-text border-b border-pc-border pb-1.5">
        🎨 Apariencia y Temas Dinámicos
      </h2>
      <div class="flex flex-col gap-1">
        <PropertyRow icon="🌗" label="Modo de color">
          <div class="flex flex-wrap items-center gap-1.5 px-1">
            <button
              v-for="m in THEME_MODES"
              :key="m.id"
              type="button"
              @click="setThemeMode(m.id)"
              class="inline-flex items-center gap-1.5 px-2.5 py-1 rounded-[6px] border text-xs font-medium transition-colors cursor-pointer"
              :class="
                themeState.mode === m.id
                  ? 'bg-pc-accent-soft border-pc-accent text-pc-accent-strong'
                  : 'bg-pc-bg border-pc-border text-pc-muted hover:bg-pc-hover hover:text-pc-text'
              "
            >
              <span>{{ m.icon }}</span>
              <span>{{ m.label }}</span>
            </button>
          </div>
        </PropertyRow>

        <PropertyRow icon="🎨" label="Tema dinámico">
          <div class="flex flex-wrap items-center gap-2 px-1 py-0.5">
            <button
              v-for="p in themePresets"
              :key="p.id"
              type="button"
              @click="setThemePreset(p.id)"
              class="inline-flex items-center gap-2 px-2.5 py-1 rounded-[7px] border text-xs font-medium transition-colors cursor-pointer"
              :class="
                themeState.preset === p.id
                  ? 'bg-pc-accent-soft border-pc-accent text-pc-accent-strong'
                  : 'bg-pc-bg border-pc-border text-pc-text hover:bg-pc-hover'
              "
            >
              <span
                class="w-3.5 h-3.5 rounded-full border border-black/15 shrink-0"
                :style="{ backgroundColor: p.swatch }"
              />
              <span>{{ p.name }}</span>
            </button>

            <label
              class="relative inline-flex items-center gap-2 px-2.5 py-1 rounded-[7px] border text-xs font-medium transition-colors cursor-pointer"
              :class="
                themeState.preset === 'custom'
                  ? 'bg-pc-accent-soft border-pc-accent text-pc-accent-strong'
                  : 'bg-pc-bg border-pc-border text-pc-text hover:bg-pc-hover'
              "
            >
              <span
                class="w-3.5 h-3.5 rounded-full border border-black/15 shrink-0"
                :style="{ backgroundColor: themeState.customHex }"
              />
              <span>Personalizado</span>
              <input
                type="color"
                :value="themeState.customHex"
                @input="setThemeCustomHex(($event.target as HTMLInputElement).value)"
                class="absolute inset-0 opacity-0 cursor-pointer w-full h-full border-0 p-0"
              />
            </label>
          </div>
        </PropertyRow>
      </div>
    </section>

    <!-- Precios, Beneficio e Impuestos -->
    <section class="flex flex-col gap-2">
      <h2 class="text-base font-semibold text-pc-text border-b border-pc-border pb-1.5">
        Precios, Beneficio Interno e Impuestos
      </h2>
      <div class="flex flex-col gap-0.5">
        <PropertyRow icon="🧾" label="IVA por defecto">
          <div class="w-28">
            <PercentInput
              :model-value="form.defaultTaxRateBps"
              @update:model-value="form.defaultTaxRateBps = $event; scheduleSave()"
            />
          </div>
        </PropertyRow>
        <PropertyRow icon="🔒" label="% Beneficio interno">
          <div class="w-28">
            <PercentInput
              :model-value="form.defaultProfitMarginBps"
              @update:model-value="form.defaultProfitMarginBps = $event; scheduleSave()"
            />
          </div>
          <span class="text-xs text-pc-faint ml-2">100% por defecto (no visible al cliente)</span>
        </PropertyRow>
        <PropertyRow icon="⚡" label="Tarifa eléctrica / kWh">
          <div class="w-28">
            <MoneyInput
              :model-value="form.electricityKwhCostScaled"
              @update:model-value="form.electricityKwhCostScaled = $event; scheduleSave()"
            />
          </div>
        </PropertyRow>
        <PropertyRow icon="♻️" label="Merma por defecto">
          <div class="w-28">
            <PercentInput
              :model-value="form.defaultWasteBps"
              @update:model-value="form.defaultWasteBps = $event; scheduleSave()"
            />
          </div>
        </PropertyRow>
      </div>
    </section>

    <!-- Redondeo Predeterminado -->
    <section class="flex flex-col gap-2">
      <h2 class="text-base font-semibold text-pc-text border-b border-pc-border pb-1.5">
        Redondeo Predeterminado en Cotizaciones
      </h2>
      <div class="py-2">
        <RoundingControl
          :mode="form.defaultRoundingMode"
          :step-scaled="form.defaultRoundingStepScaled"
          :target="form.defaultRoundingTarget"
          :show-unit-targets="true"
          @update:mode="form.defaultRoundingMode = $event; scheduleSave()"
          @update:step-scaled="form.defaultRoundingStepScaled = $event; scheduleSave()"
          @update:target="form.defaultRoundingTarget = $event; scheduleSave()"
        />
      </div>
      <PropertyRow icon="📝" label="Pie de nota de venta">
        <PcInlineInput
          :model-value="form.noteFooterText ?? ''"
          placeholder="Gracias por su preferencia."
          @update:model-value="form.noteFooterText = $event; scheduleSave()"
        />
      </PropertyRow>
    </section>

    <!-- Sincronización en la Nube y Dispositivos -->
    <section class="flex flex-col gap-3">
      <h2 class="text-base font-semibold text-pc-text border-b border-pc-border pb-1.5">
        ☁️ Sincronización en la Nube y Dispositivos
      </h2>

      <Callout :icon="syncMode === 'hybrid_cloud' ? '☁️' : '💾'" :tone="syncMode === 'hybrid_cloud' ? 'blue' : 'green'">
        <div class="flex flex-wrap items-center justify-between gap-2">
          <div>
            <div class="text-sm font-medium text-pc-text">
              Modo activo: {{ syncMode === "hybrid_cloud" ? "Híbrido (Local + Nube)" : "100% Local" }}
            </div>
            <div class="text-xs text-pc-muted mt-0.5 break-all">
              SQLite: <code class="bg-pc-bg px-1.5 py-0.5 rounded border border-pc-border">{{ dbPath }}</code>
            </div>
          </div>

          <div class="inline-flex bg-pc-bg p-0.5 rounded-[7px] border border-pc-border shrink-0">
            <button
              type="button"
              @click="setSyncMode('local_only')"
              class="px-2.5 py-1 rounded-[5px] text-xs font-medium transition-colors cursor-pointer"
              :class="syncMode === 'local_only' ? 'bg-pc-active text-pc-text' : 'text-pc-muted hover:text-pc-text'"
            >
              💾 100% Local
            </button>
            <button
              type="button"
              @click="setSyncMode('hybrid_cloud')"
              class="px-2.5 py-1 rounded-[5px] text-xs font-medium transition-colors cursor-pointer"
              :class="syncMode === 'hybrid_cloud' ? 'bg-pc-active text-pc-text' : 'text-pc-muted hover:text-pc-text'"
            >
              ☁️ Nube Híbrida
            </button>
          </div>
        </div>
      </Callout>

      <!-- Este dispositivo con nombre -->
      <div class="flex flex-col gap-1">
        <PropertyRow icon="💻" label="Nombre del equipo">
          <div class="flex flex-wrap items-center gap-2 w-full">
            <div class="flex-1 min-w-[160px]">
              <PcInlineInput
                :model-value="deviceNameInput"
                placeholder="Ej. PC Taller, Laptop Oficina..."
                @update:model-value="deviceNameInput = $event"
              />
            </div>
            <div class="flex items-center gap-1.5 shrink-0">
              <PcBadge tone="blue">{{ syncConfig?.currentDevice.shortCode || "D01" }}</PcBadge>
              <PcBadge tone="neutral">{{ syncConfig?.currentDevice.platform || "windows" }}</PcBadge>
              <PcButton size="sm" variant="soft" :disabled="syncBusy" @click="saveDeviceName">
                Guardar nombre
              </PcButton>
            </div>
          </div>
        </PropertyRow>

        <PropertyRow icon="🔑" label="Workspace ID">
          <div class="flex flex-wrap items-center gap-2 px-1">
            <code class="text-xs bg-pc-sidebar px-2 py-0.5 rounded border border-pc-border text-pc-text select-all">
              {{ syncConfig?.workspaceId || "—" }}
            </code>
            <PcButton size="sm" variant="ghost" @click="copyWorkspaceId">
              {{ copiedWorkspaceId ? "✓ Copiado" : "📋 Copiar" }}
            </PcButton>
            <span class="text-[11px] text-pc-faint">Comparte este ID para vincular otros dispositivos</span>
          </div>
        </PropertyRow>

        <PropertyRow icon="☁️" label="Proveedor de nube">
          <div class="inline-flex bg-pc-bg p-0.5 rounded-[7px] border border-pc-border">
            <button
              type="button"
              @click="selectSyncProvider('s3')"
              class="px-2.5 py-1 rounded-[5px] text-xs font-medium transition-colors cursor-pointer"
              :class="syncProviderInput === 's3' ? 'bg-pc-active text-pc-text' : 'text-pc-muted hover:text-pc-text'"
            >
              🪣 Bucket S3 (Directo)
            </button>
            <button
              type="button"
              @click="selectSyncProvider('gateway')"
              class="px-2.5 py-1 rounded-[5px] text-xs font-medium transition-colors cursor-pointer"
              :class="syncProviderInput === 'gateway' ? 'bg-pc-active text-pc-text' : 'text-pc-muted hover:text-pc-text'"
            >
              🖥️ Servidor Gateway
            </button>
          </div>
        </PropertyRow>

        <template v-if="syncProviderInput === 's3'">
          <PropertyRow icon="🌐" label="Endpoint del Bucket">
            <PcInlineInput
              :model-value="cloudEndpointInput"
              placeholder="https://<cuenta>.r2.cloudflarestorage.com o https://s3.us-east-1.amazonaws.com"
              @update:model-value="cloudEndpointInput = $event"
            />
          </PropertyRow>

          <PropertyRow icon="🪣" label="Nombre del Bucket">
            <PcInlineInput
              :model-value="s3BucketInput"
              placeholder="Ej. mi-bucket-erp"
              @update:model-value="s3BucketInput = $event"
            />
          </PropertyRow>

          <PropertyRow icon="📁" label="Carpeta de sincronización">
            <div class="flex flex-col gap-1 w-full">
              <PcInlineInput
                :model-value="s3PrefixInput"
                placeholder="pingu-sync"
                @update:model-value="s3PrefixInput = $event"
              />
              <span class="text-[11px] text-pc-faint px-1 break-all">
                Ruta en bucket: <code>s3://{{ s3BucketInput.trim() || "&lt;tu-bucket&gt;" }}/{{ normalizedPrefixPreview }}/workspaces/{{ syncConfig?.workspaceId || "..." }}/</code>
              </span>
            </div>
          </PropertyRow>

          <PropertyRow icon="🗺️" label="Región">
            <PcInlineInput
              :model-value="s3RegionInput"
              placeholder="auto (R2) o us-east-1"
              @update:model-value="s3RegionInput = $event"
            />
          </PropertyRow>

          <PropertyRow icon="🔑" label="Clave de acceso">
            <PcInlineInput
              :model-value="s3AccessKeyInput"
              placeholder="Access Key ID"
              @update:model-value="s3AccessKeyInput = $event"
            />
          </PropertyRow>

          <PropertyRow icon="🔐" label="Clave secreta">
            <div class="flex items-center gap-2 w-full">
              <div class="flex-1 min-w-0">
                <PcInlineInput
                  :model-value="s3SecretKeyInput"
                  type="password"
                  :placeholder="syncConfig?.hasS3SecretKey ? 'Clave secreta configurada (escribe para reemplazar)' : 'Secret Access Key'"
                  @update:model-value="s3SecretKeyInput = $event"
                />
              </div>
              <PcBadge v-if="syncConfig?.hasS3SecretKey" tone="green">Configurada</PcBadge>
            </div>
          </PropertyRow>
        </template>

        <template v-else>
          <PropertyRow icon="🌐" label="Servidor (sync-gateway)">
            <PcInlineInput
              :model-value="cloudEndpointInput"
              placeholder="http://127.0.0.1:8787"
              @update:model-value="cloudEndpointInput = $event"
            />
          </PropertyRow>

          <PropertyRow icon="🛡️" label="Token Bearer">
            <div class="flex items-center gap-2 w-full">
              <div class="flex-1 min-w-0">
                <PcInlineInput
                  :model-value="cloudTokenInput"
                  type="password"
                  :placeholder="syncConfig?.hasToken ? 'Token configurado (escribe para reemplazar)' : 'Opcional si el servidor no usa token'"
                  @update:model-value="cloudTokenInput = $event"
                />
              </div>
              <PcBadge v-if="syncConfig?.hasToken" tone="green">Configurado</PcBadge>
            </div>
          </PropertyRow>
        </template>

        <PropertyRow icon="⏱️" label="Intervalo auto (seg)">
          <input
            type="number"
            min="10"
            max="3600"
            :value="cloudIntervalInput"
            @input="cloudIntervalInput = Number(($event.target as HTMLInputElement).value) || 30"
            class="w-24 px-2 py-1 text-sm bg-transparent rounded-[6px] outline-none hover:bg-pc-hover/70 focus:bg-pc-bg tabular-nums"
          />
        </PropertyRow>
      </div>

      <div class="flex flex-wrap items-center gap-2 pt-1">
        <PcButton size="sm" variant="soft" :disabled="syncBusy" @click="saveSyncSettings">
          💾 Guardar config. nube
        </PcButton>
        <PcButton size="sm" variant="ghost" :disabled="syncBusy" @click="testCloudConnection">
          🔌 Probar conexión
        </PcButton>
        <PcButton
          size="sm"
          variant="ink"
          :disabled="syncBusy || (syncMode !== 'hybrid_cloud' && cloudEndpointInput.trim().length === 0)"
          @click="triggerSyncNow"
        >
          🔄 Sincronizar ahora
        </PcButton>
        <PcButton size="sm" variant="soft" :disabled="syncBusy" @click="triggerFullUpload">
          📤 Subir espacio inicial
        </PcButton>
        <PcButton size="sm" variant="ghost" @click="showJoinForm = !showJoinForm">
          🔗 Unirse a otro espacio
        </PcButton>
        <PcButton
          size="sm"
          :variant="confirmResetDb ? 'danger' : 'ghost'"
          :disabled="syncBusy"
          @click="resetLocalDatabase"
        >
          {{ confirmResetDb ? "⚠️ Confirmar reinicio de BD local" : "🔄 Reiniciar BD local (Inicio rápido)" }}
        </PcButton>
      </div>

      <Callout v-if="syncFeedback" :icon="syncFeedback.tone === 'green' ? '✅' : '⚠️'" :tone="syncFeedback.tone === 'green' ? 'green' : 'amber'">
        <div class="text-xs text-pc-text">{{ syncFeedback.text }}</div>
      </Callout>

      <!-- Join existing workspace box -->
      <div
        v-if="showJoinForm"
        class="rounded-[8px] border border-pc-border bg-pc-sidebar/60 p-3 flex flex-col gap-2.5"
      >
        <div class="text-xs font-semibold text-pc-text">
          🔗 Vincular este dispositivo ({{ deviceNameInput || syncConfig?.currentDevice.name }}) a un espacio existente
        </div>
        <p class="text-[11px] text-pc-muted">
          Reemplazará los datos locales actuales de prueba por los datos descargados desde la nube y asignará automáticamente un código único de dispositivo (ej. D02) para evitar colisiones de folios.
        </p>
        <div class="flex flex-wrap items-center gap-2">
          <div class="flex-1 min-w-[220px] bg-pc-bg border border-pc-border rounded-[6px] px-1">
            <PcInlineInput
              :model-value="joinWorkspaceIdInput"
              placeholder="Pega aquí el Workspace ID del equipo principal..."
              @update:model-value="joinWorkspaceIdInput = $event"
            />
          </div>
          <PcButton
            v-if="syncProviderInput === 's3'"
            size="sm"
            variant="soft"
            :disabled="syncBusy"
            @click="searchS3WorkspacesForJoin"
          >
            🔍 Buscar espacios
          </PcButton>
          <PcButton
            size="sm"
            variant="ink"
            :disabled="syncBusy || !joinWorkspaceIdInput.trim()"
            @click="joinExistingWorkspace"
          >
            Vincular y descargar
          </PcButton>
        </div>

        <div v-if="syncProviderInput === 's3' && discoveredS3Workspaces.length > 0" class="flex flex-col gap-1">
          <button
            v-for="ws in discoveredS3Workspaces"
            :key="ws.workspaceId"
            type="button"
            @click="joinWorkspaceIdInput = ws.workspaceId"
            class="text-left px-2.5 py-1.5 rounded-[6px] border text-xs flex items-center justify-between gap-2 cursor-pointer transition-colors"
            :class="
              joinWorkspaceIdInput.trim() === ws.workspaceId
                ? 'bg-pc-accent-soft border-pc-accent text-pc-text'
                : 'bg-pc-bg border-pc-border hover:bg-pc-hover/70'
            "
          >
            <span class="font-medium truncate">{{ ws.name }} · <code class="text-[11px]">{{ ws.workspaceId }}</code></span>
            <span class="text-[11px] text-pc-muted shrink-0">{{ ws.deviceCount }} equipo{{ ws.deviceCount === 1 ? "" : "s" }}</span>
          </button>
        </div>
      </div>

      <!-- Connected named devices table -->
      <div v-if="syncConfig && syncConfig.devices.length > 0" class="flex flex-col gap-1.5 pt-1">
        <div class="flex items-center justify-between">
          <h3 class="text-xs font-semibold uppercase tracking-wider text-pc-faint">
            Dispositivos en este espacio ({{ syncConfig.devices.length }})
          </h3>
          <span v-if="syncStatus" class="text-[11px] text-pc-muted">
            Pendientes: {{ syncStatus.pendingCount }}
            <template v-if="syncStatus.lastSuccessfulSyncAt">
              · Última sync: {{ formatDateShort(syncStatus.lastSuccessfulSyncAt) }}
            </template>
          </span>
        </div>

        <div class="border border-pc-border rounded-[8px] overflow-x-auto">
          <table class="w-full min-w-[440px] text-xs border-collapse">
            <thead>
              <tr class="bg-pc-sidebar border-b border-pc-border text-pc-muted">
                <th class="py-1.5 px-3 text-left font-medium">Dispositivo</th>
                <th class="py-1.5 px-3 text-left font-medium">Código</th>
                <th class="py-1.5 px-3 text-left font-medium">Plataforma</th>
                <th class="py-1.5 px-3 text-right font-medium">Última actividad</th>
              </tr>
            </thead>
            <tbody>
              <tr
                v-for="dev in syncConfig.devices"
                :key="dev.id"
                class="border-b last:border-b-0 border-pc-border/60"
              >
                <td class="py-2 px-3 font-medium text-pc-text flex items-center gap-2">
                  <span>{{ dev.platform === "android" ? "📱" : dev.platform === "linux" ? "🐧" : "🖥️" }}</span>
                  <span>{{ dev.name }}</span>
                  <PcBadge v-if="dev.isCurrent" tone="blue">Este equipo</PcBadge>
                </td>
                <td class="py-2 px-3 font-mono text-pc-muted">{{ dev.shortCode }}</td>
                <td class="py-2 px-3 text-pc-muted">{{ dev.platform }}</td>
                <td class="py-2 px-3 text-right text-pc-faint">{{ formatDateShort(dev.lastSeenAt) }}</td>
              </tr>
            </tbody>
          </table>
        </div>
      </div>

      <!-- Open Sync Conflicts -->
      <div v-if="syncConflicts.length > 0" class="flex flex-col gap-2 pt-1">
        <h3 class="text-xs font-semibold uppercase tracking-wider text-pc-danger">
          ⚠️ Conflictos de sincronización abiertos ({{ syncConflicts.length }})
        </h3>
        <div
          v-for="c in syncConflicts"
          :key="c.id"
          class="border border-pc-danger/40 bg-pc-danger-bg/35 rounded-[8px] p-3 flex flex-col gap-2"
        >
          <div class="flex flex-wrap items-center justify-between gap-2">
            <div class="text-xs font-semibold text-pc-text">
              {{ c.tableName }} · <code>{{ c.recordId }}</code>
            </div>
            <span class="text-[11px] text-pc-danger">{{ c.conflictReason }}</span>
          </div>
          <div class="flex flex-wrap gap-2">
            <PcButton size="sm" variant="soft" :disabled="syncBusy" @click="resolveConflict(c.id, 'local')">
              Conservar mi versión
            </PcButton>
            <PcButton size="sm" variant="ink" :disabled="syncBusy" @click="resolveConflict(c.id, 'remote')">
              Usar versión de la nube
            </PcButton>
          </div>
        </div>
      </div>
    </section>
  </DocumentPageTemplate>
</template>

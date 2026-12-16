<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import {
  api,
  formatDateShort,
  type RemoteWorkspaceSummaryDto,
  type SyncProvider,
} from "@pingu/core-contracts";
import { Callout, PcBadge, PcButton, PcInlineInput, PropertyRow } from "@pingu/design-system";

const emit = defineEmits<{
  (e: "completed"): void;
}>();

type QuickStartTab = "cloud" | "local";

const activeTab = ref<QuickStartTab>("cloud");
const busy = ref(false);
const searchingWorkspaces = ref(false);
const feedback = ref<{ tone: "green" | "amber"; text: string } | null>(null);

// Shared device name
const deviceNameInput = ref("");

// Cloud connect state
const syncProviderInput = ref<SyncProvider>("s3");
const cloudEndpointInput = ref("");
const cloudTokenInput = ref("");
const s3BucketInput = ref("");
const s3RegionInput = ref("auto");
const s3PrefixInput = ref("pingu-sync");
const s3AccessKeyInput = ref("");
const s3SecretKeyInput = ref("");
const discoveredWorkspaces = ref<RemoteWorkspaceSummaryDto[]>([]);
const targetWorkspaceIdInput = ref("");

// Local new DB state
const businessNameInput = ref("Mi Negocio");
const startClean = ref(false);

const normalizedPrefixPreview = computed(() => {
  const clean = (s3PrefixInput.value || "")
    .trim()
    .replace(/\\/g, "/")
    .replace(/^\/+|\/+$/g, "");
  return clean || "pingu-sync";
});

onMounted(async () => {
  try {
    const cfg = await api.sync.getConfig();
    deviceNameInput.value = cfg.currentDevice.name;
    if (cfg.cloudEndpoint) {
      cloudEndpointInput.value = cfg.cloudEndpoint;
    }
    if (cfg.s3Bucket) {
      s3BucketInput.value = cfg.s3Bucket;
      syncProviderInput.value = "s3";
    }
    if (cfg.s3Region) s3RegionInput.value = cfg.s3Region;
    if (cfg.s3Prefix) s3PrefixInput.value = cfg.s3Prefix;
    if (cfg.s3AccessKey) s3AccessKeyInput.value = cfg.s3AccessKey;
  } catch (e) {
    console.error("No se pudo pre-cargar configuración inicial:", e);
  }
});

function selectProvider(provider: SyncProvider) {
  syncProviderInput.value = provider;
  feedback.value = null;
  if (provider === "gateway" && !cloudEndpointInput.value.trim()) {
    cloudEndpointInput.value = "http://127.0.0.1:8787";
  } else if (provider === "s3" && cloudEndpointInput.value.trim() === "http://127.0.0.1:8787") {
    cloudEndpointInput.value = "";
  }
}

async function testAndDiscoverS3() {
  if (busy.value || searchingWorkspaces.value) return;
  searchingWorkspaces.value = true;
  feedback.value = null;
  try {
    const payload = {
      syncProvider: syncProviderInput.value,
      cloudEndpoint: cloudEndpointInput.value.trim() || null,
      syncToken: cloudTokenInput.value.trim() || null,
      s3Bucket: s3BucketInput.value.trim() || null,
      s3Region: s3RegionInput.value.trim() || "auto",
      s3Prefix: normalizedPrefixPreview.value,
      s3AccessKey: s3AccessKeyInput.value.trim() || null,
      s3SecretKey: s3SecretKeyInput.value.trim() || null,
    };

    if (syncProviderInput.value === "s3") {
      const list = await api.sync.listS3Workspaces(payload);
      discoveredWorkspaces.value = list;
      if (list.length === 1 && !targetWorkspaceIdInput.value.trim()) {
        targetWorkspaceIdInput.value = list[0].workspaceId;
      }
      feedback.value =
        list.length > 0
          ? {
              tone: "green",
              text: `Conexión exitosa. Se encontraron ${list.length} espacio${list.length === 1 ? "" : "s"} en ${s3BucketInput.value.trim()}/${normalizedPrefixPreview.value}/.`,
            }
          : {
              tone: "amber",
              text: `Conexión exitosa con el bucket, pero aún no hay espacios en "${normalizedPrefixPreview.value}/". Sube primero desde tu otro equipo o inicia una nueva BD local.`,
            };
    } else {
      await api.sync.testConnection(payload);
      feedback.value = {
        tone: "green",
        text: "Conexión exitosa con el servidor Gateway. Pega el Workspace ID para vincularte.",
      };
    }
  } catch (e) {
    feedback.value = { tone: "amber", text: `Error de conexión: ${String(e)}` };
  } finally {
    searchingWorkspaces.value = false;
  }
}

async function connectAndJoin() {
  const wsId = targetWorkspaceIdInput.value.trim();
  const ep = cloudEndpointInput.value.trim();
  if (!ep) {
    feedback.value = { tone: "amber", text: "Ingresa el Endpoint o URL del servidor." };
    return;
  }
  if (!wsId) {
    feedback.value = {
      tone: "amber",
      text:
        syncProviderInput.value === "s3"
          ? "Selecciona un espacio encontrado o pega el Workspace ID del equipo principal."
          : "Pega el Workspace ID del equipo principal.",
    };
    return;
  }
  if (busy.value) return;
  busy.value = true;
  feedback.value = null;

  try {
    const devName = deviceNameInput.value.trim();
    if (devName) {
      await api.sync.renameDevice(devName);
    }

    await api.sync.joinWorkspace({
      targetWorkspaceId: wsId,
      syncProvider: syncProviderInput.value,
      cloudEndpoint: ep,
      syncToken: cloudTokenInput.value.trim() || null,
      s3Bucket: s3BucketInput.value.trim() || null,
      s3Region: s3RegionInput.value.trim() || "auto",
      s3Prefix: normalizedPrefixPreview.value,
      s3AccessKey: s3AccessKeyInput.value.trim() || null,
      s3SecretKey: s3SecretKeyInput.value.trim() || null,
      autoSyncIntervalSecs: 30,
    });
    emit("completed");
  } catch (e) {
    feedback.value = {
      tone: "amber",
      text: `No se pudo vincular el espacio: ${String(e)}`,
    };
  } finally {
    busy.value = false;
  }
}

async function startLocalDatabase() {
  if (busy.value) return;
  busy.value = true;
  feedback.value = null;
  try {
    await api.app.completeOnboarding({
      businessName: businessNameInput.value.trim() || "Mi Negocio",
      deviceName: deviceNameInput.value.trim() || null,
      startClean: startClean.value,
    });
    emit("completed");
  } catch (e) {
    feedback.value = {
      tone: "amber",
      text: `No se pudo iniciar la base local: ${String(e)}`,
    };
  } finally {
    busy.value = false;
  }
}
</script>

<template>
  <div class="min-h-screen w-full bg-pc-bg text-pc-text flex flex-col items-center justify-start sm:justify-center p-4 sm:p-8 overflow-y-auto">
    <div class="w-full max-w-2xl flex flex-col gap-5">
      <!-- Header -->
      <div class="flex flex-col gap-1.5 text-center sm:text-left">
        <div class="inline-flex items-center justify-center sm:justify-start gap-2.5">
          <span class="text-3xl leading-none">🐧</span>
          <h1 class="text-2xl font-bold tracking-tight text-pc-text">Inicio rápido · PinguCotization</h1>
        </div>
        <p class="text-sm text-pc-muted">
          Antes de entrar, elige si quieres conectarte a una base ya sincronizada en la nube o crear una nueva base de datos local.
        </p>
      </div>

      <!-- Mode Cards -->
      <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
        <button
          type="button"
          @click="activeTab = 'cloud'; feedback = null"
          class="text-left p-4 rounded-[10px] border transition-all cursor-pointer flex flex-col gap-1"
          :class="
            activeTab === 'cloud'
              ? 'bg-pc-accent-soft/60 border-pc-accent ring-1 ring-pc-accent/30'
              : 'bg-pc-sidebar/60 border-pc-border hover:bg-pc-hover/70'
          "
        >
          <div class="flex items-center justify-between gap-2">
            <span class="text-sm font-semibold text-pc-text">☁️ Conectar a espacio en la nube</span>
            <PcBadge v-if="activeTab === 'cloud'" tone="blue">Activo</PcBadge>
          </div>
          <p class="text-xs text-pc-muted">
            Ingresa tus credenciales de Bucket S3 o Gateway para descargar tus cotizaciones, ventas y catálogo.
          </p>
        </button>

        <button
          type="button"
          @click="activeTab = 'local'; feedback = null"
          class="text-left p-4 rounded-[10px] border transition-all cursor-pointer flex flex-col gap-1"
          :class="
            activeTab === 'local'
              ? 'bg-pc-accent-soft/60 border-pc-accent ring-1 ring-pc-accent/30'
              : 'bg-pc-sidebar/60 border-pc-border hover:bg-pc-hover/70'
          "
        >
          <div class="flex items-center justify-between gap-2">
            <span class="text-sm font-semibold text-pc-text">🆕 Nueva base de datos local</span>
            <PcBadge v-if="activeTab === 'local'" tone="blue">Activo</PcBadge>
          </div>
          <p class="text-xs text-pc-muted">
            Inicia un espacio 100% offline en este dispositivo. Podrás activar la nube después desde Configuración.
          </p>
        </button>
      </div>

      <!-- Cloud Connect Form -->
      <div
        v-if="activeTab === 'cloud'"
        class="rounded-[12px] border border-pc-border bg-pc-sidebar/40 p-4 sm:p-5 flex flex-col gap-3"
      >
        <PropertyRow icon="💻" label="Nombre de este equipo">
          <PcInlineInput
            :model-value="deviceNameInput"
            placeholder="Ej. Celular Taller, Laptop Oficina..."
            @update:model-value="deviceNameInput = $event"
          />
        </PropertyRow>

        <PropertyRow icon="☁️" label="Proveedor de nube">
          <div class="inline-flex bg-pc-bg p-0.5 rounded-[7px] border border-pc-border">
            <button
              type="button"
              @click="selectProvider('s3')"
              class="px-2.5 py-1 rounded-[5px] text-xs font-medium transition-colors cursor-pointer"
              :class="syncProviderInput === 's3' ? 'bg-pc-active text-pc-text' : 'text-pc-muted hover:text-pc-text'"
            >
              🪣 Bucket S3 (Directo)
            </button>
            <button
              type="button"
              @click="selectProvider('gateway')"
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
                Ruta: <code>s3://{{ s3BucketInput.trim() || "&lt;tu-bucket&gt;" }}/{{ normalizedPrefixPreview }}/workspaces/</code>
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
            <PcInlineInput
              :model-value="s3SecretKeyInput"
              type="password"
              placeholder="Secret Access Key"
              @update:model-value="s3SecretKeyInput = $event"
            />
          </PropertyRow>
        </template>

        <template v-else>
          <PropertyRow icon="🌐" label="Servidor (sync-gateway)">
            <PcInlineInput
              :model-value="cloudEndpointInput"
              placeholder="http://192.168.1.10:8787"
              @update:model-value="cloudEndpointInput = $event"
            />
          </PropertyRow>

          <PropertyRow icon="🛡️" label="Token Bearer">
            <PcInlineInput
              :model-value="cloudTokenInput"
              type="password"
              placeholder="Opcional si el servidor no usa token"
              @update:model-value="cloudTokenInput = $event"
            />
          </PropertyRow>
        </template>

        <div class="flex flex-wrap items-center gap-2 pt-1">
          <PcButton
            size="sm"
            variant="soft"
            :disabled="busy || searchingWorkspaces"
            @click="testAndDiscoverS3"
          >
            {{
              searchingWorkspaces
                ? "Conectando..."
                : syncProviderInput === "s3"
                  ? "🔍 Probar y buscar espacios"
                  : "🔌 Probar conexión"
            }}
          </PcButton>
        </div>

        <!-- Discovered S3 Workspaces picker -->
        <div v-if="syncProviderInput === 's3' && discoveredWorkspaces.length > 0" class="flex flex-col gap-1.5">
          <span class="text-xs font-medium text-pc-muted">Espacios disponibles en el bucket:</span>
          <div class="flex flex-col gap-1.5">
            <button
              v-for="ws in discoveredWorkspaces"
              :key="ws.workspaceId"
              type="button"
              @click="targetWorkspaceIdInput = ws.workspaceId"
              class="text-left px-3 py-2 rounded-[8px] border transition-colors cursor-pointer flex items-center justify-between gap-2"
              :class="
                targetWorkspaceIdInput.trim() === ws.workspaceId
                  ? 'bg-pc-accent-soft border-pc-accent text-pc-text'
                  : 'bg-pc-bg border-pc-border hover:bg-pc-hover/70'
              "
            >
              <div class="min-w-0">
                <div class="text-xs font-semibold truncate">{{ ws.name }}</div>
                <div class="text-[11px] text-pc-faint font-mono truncate">{{ ws.workspaceId }}</div>
              </div>
              <div class="flex items-center gap-2 shrink-0 text-[11px] text-pc-muted">
                <span>{{ ws.deviceCount }} equipo{{ ws.deviceCount === 1 ? "" : "s" }}</span>
                <span v-if="ws.updatedAt > 0">· {{ formatDateShort(ws.updatedAt) }}</span>
              </div>
            </button>
          </div>
        </div>

        <PropertyRow icon="🔑" label="Workspace ID">
          <PcInlineInput
            :model-value="targetWorkspaceIdInput"
            placeholder="Selecciona arriba o pega el Workspace ID..."
            @update:model-value="targetWorkspaceIdInput = $event"
          />
        </PropertyRow>

        <Callout v-if="feedback" :icon="feedback.tone === 'green' ? '✅' : '⚠️'" :tone="feedback.tone">
          <div class="text-xs text-pc-text">{{ feedback.text }}</div>
        </Callout>

        <div class="flex flex-wrap items-center justify-end gap-2 pt-2 border-t border-pc-border/60">
          <PcButton size="md" variant="ink" :disabled="busy" @click="connectAndJoin">
            {{ busy ? "Descargando espacio..." : "🚀 Vincular y descargar espacio" }}
          </PcButton>
        </div>
      </div>

      <!-- Local Fresh DB Form -->
      <div
        v-else
        class="rounded-[12px] border border-pc-border bg-pc-sidebar/40 p-4 sm:p-5 flex flex-col gap-3"
      >
        <PropertyRow icon="🏢" label="Nombre del negocio">
          <PcInlineInput
            :model-value="businessNameInput"
            placeholder="Mi Negocio"
            @update:model-value="businessNameInput = $event"
          />
        </PropertyRow>

        <PropertyRow icon="💻" label="Nombre de este equipo">
          <PcInlineInput
            :model-value="deviceNameInput"
            placeholder="Ej. Celular Taller, PC Principal..."
            @update:model-value="deviceNameInput = $event"
          />
        </PropertyRow>

        <PropertyRow icon="🗄️" label="Contenido inicial">
          <div class="flex flex-wrap gap-2 py-0.5">
            <button
              type="button"
              @click="startClean = false"
              class="px-3 py-1.5 rounded-[7px] border text-xs font-medium cursor-pointer transition-colors"
              :class="
                !startClean
                  ? 'bg-pc-accent-soft border-pc-accent text-pc-accent-strong'
                  : 'bg-pc-bg border-pc-border text-pc-muted hover:text-pc-text'
              "
            >
              📦 Con datos de ejemplo
            </button>
            <button
              type="button"
              @click="startClean = true"
              class="px-3 py-1.5 rounded-[7px] border text-xs font-medium cursor-pointer transition-colors"
              :class="
                startClean
                  ? 'bg-pc-accent-soft border-pc-accent text-pc-accent-strong'
                  : 'bg-pc-bg border-pc-border text-pc-muted hover:text-pc-text'
              "
            >
              ✨ Base vacía (desde cero)
            </button>
          </div>
        </PropertyRow>

        <Callout v-if="feedback" :icon="feedback.tone === 'green' ? '✅' : '⚠️'" :tone="feedback.tone">
          <div class="text-xs text-pc-text">{{ feedback.text }}</div>
        </Callout>

        <div class="flex flex-wrap items-center justify-end gap-2 pt-2 border-t border-pc-border/60">
          <PcButton size="md" variant="ink" :disabled="busy" @click="startLocalDatabase">
            {{ busy ? "Preparando base de datos..." : "✅ Iniciar PinguCotization" }}
          </PcButton>
        </div>
      </div>
    </div>
  </div>
</template>

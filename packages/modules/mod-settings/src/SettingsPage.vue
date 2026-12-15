<script setup lang="ts">
import { onMounted, ref } from "vue";
import { api, type UpdateSettingsInput } from "@pingu/core-contracts";
import {
  Callout,
  DocumentPageTemplate,
  MoneyInput,
  PcInlineInput,
  PercentInput,
  PropertyRow,
  RoundingControl,
  usePageShell,
  useTheme,
  type ThemeColorMode,
} from "@pingu/design-system";

const { setPageMeta, setSaveStatus } = usePageShell();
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
    setSaveStatus("saved");
  } catch (e) {
    console.error(e);
    setSaveStatus("idle");
  } finally {
    saving.value = false;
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

    <!-- Almacenamiento Local -->
    <section class="flex flex-col gap-2">
      <h2 class="text-base font-semibold text-pc-text border-b border-pc-border pb-1.5">
        Datos Locales y Sincronización
      </h2>
      <Callout icon="💾" tone="green">
        <div class="text-sm font-medium text-pc-text">
          Modo activo: 100% Local ({{ syncMode === "local_only" ? "Sin nube configurada" : "Híbrido" }})
        </div>
        <div class="text-xs text-pc-muted mt-1 break-all">
          Base de datos SQLite: <code class="bg-pc-bg px-1.5 py-0.5 rounded border border-pc-border">{{ dbPath }}</code>
        </div>
        <div class="text-xs text-pc-faint mt-1">
          Todas las mutaciones se registran en la cola local <code>sync_outbox</code> para futura sincronización opcional.
        </div>
      </Callout>
    </section>
  </DocumentPageTemplate>
</template>

<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import { useRoute, useRouter } from "vue-router";
import {
  api,
  type BillingMode,
  type DocumentMode,
  type LaborRateDto,
  type RateKind,
} from "@pingu/core-contracts";
import {
  DocumentPageTemplate,
  MoneyInput,
  MoneyText,
  PcBadge,
  PcInlineInput,
  PropertyRow,
  SelectPill,
  usePageShell,
  type PillOption,
} from "@pingu/design-system";

const route = useRoute();
const router = useRouter();
const { setPageMeta, setSaveStatus, refreshSidebar } = usePageShell();

const isNew = computed(() => route.name === "catalog-rate-new" || !route.params.id);
const mode = ref<DocumentMode>("view");
const saving = ref(false);
const isEdit = computed(() => mode.value === "edit");

const rate = ref<LaborRateDto | null>(null);
const loading = ref(true);

const KIND_OPTIONS: PillOption[] = [
  { value: "labor", label: "Mano de obra", tone: "blue" },
  { value: "post_process", label: "Post-procesado", tone: "amber" },
  { value: "service_task", label: "Actividad de servicio", tone: "green" },
];

const BILLING_OPTIONS: PillOption[] = [
  { value: "hourly", label: "Por hora", tone: "blue" },
  { value: "fixed", label: "Tarifa fija", tone: "neutral" },
];

function pillLabel(options: PillOption[], val: string) {
  return options.find((o) => o.value === val)?.label ?? val;
}
function pillTone(options: PillOption[], val: string) {
  return options.find((o) => o.value === val)?.tone ?? "neutral";
}

function createBlankRate(): LaborRateDto {
  const now = Date.now();
  return {
    id: "",
    rateKind: "labor",
    icon: "🔧",
    name: "",
    billingMode: "hourly",
    rateCostScaled: 1000000,
    defaultPriceScaled: 2000000,
    notes: null,
    isActive: true,
    version: 1,
    createdAt: now,
    updatedAt: now,
  };
}

function syncMeta() {
  if (!rate.value) return;
  setPageMeta({
    breadcrumbs: [
      { icon: "📦", label: "Catálogo", to: "/catalogo" },
      {
        icon: rate.value.icon,
        label: rate.value.name || (isNew.value ? "Nueva tarifa" : "Sin nombre"),
      },
    ],
    saveStatus: "idle",
    menuActions: isNew.value
      ? []
      : [
          {
            label: "Enviar a papelera",
            icon: "🗑️",
            danger: true,
            onClick: async () => {
              if (!rate.value) return;
              await api.catalog.deleteRate(rate.value.id);
              refreshSidebar();
              await router.push("/catalogo");
            },
          },
        ],
  });
}

async function loadFromRoute() {
  loading.value = true;
  if (isNew.value) {
    mode.value = "edit";
    const fromId =
      typeof route.query.from === "string" && route.query.from
        ? route.query.from
        : null;
    if (fromId) {
      const src = await api.catalog.getRate(fromId);
      rate.value = { ...src, id: "", name: `${src.name} (copia)` };
    } else {
      rate.value = createBlankRate();
    }
  } else {
    rate.value = await api.catalog.getRate(String(route.params.id));
    mode.value = route.query.mode === "edit" ? "edit" : "view";
  }
  loading.value = false;
  syncMeta();
}

async function handleSave() {
  if (!rate.value || saving.value) return;
  saving.value = true;
  setSaveStatus("saving");
  const current = rate.value;
  try {
    if (isNew.value) {
      const created = await api.catalog.createRate({
        rateKind: current.rateKind,
        icon: current.icon,
        name: current.name.trim() || "Sin nombre",
        billingMode: current.billingMode,
        rateCostScaled: current.rateCostScaled,
        defaultPriceScaled: current.defaultPriceScaled,
        notes: current.notes ?? null,
      });
      refreshSidebar();
      setSaveStatus("saved");
      mode.value = "view";
      await router.replace({
        path: `/catalogo/tarifa/${created.id}`,
        query: { mode: "view" },
      });
    } else {
      const updated = await api.catalog.updateRate(current.id, {
        rateKind: current.rateKind,
        icon: current.icon,
        name: current.name.trim() || "Sin nombre",
        billingMode: current.billingMode,
        rateCostScaled: current.rateCostScaled,
        defaultPriceScaled: current.defaultPriceScaled,
        notes: current.notes ?? null,
        isActive: current.isActive,
      });
      rate.value = updated;
      refreshSidebar();
      setSaveStatus("saved");
      mode.value = "view";
      if (route.query.mode === "edit") {
        await router.replace({
          path: `/catalogo/tarifa/${updated.id}`,
          query: { mode: "view" },
        });
      }
      syncMeta();
    }
  } finally {
    saving.value = false;
  }
}

async function handleCancel() {
  if (isNew.value) {
    await router.push("/catalogo");
    return;
  }
  mode.value = "view";
  if (route.query.mode === "edit" && rate.value) {
    await router.replace({
      path: `/catalogo/tarifa/${rate.value.id}`,
      query: { mode: "view" },
    });
  }
  await loadFromRoute();
}

onMounted(() => loadFromRoute());
watch(
  () => [route.name, route.params.id, route.query.mode, route.query.from],
  () => loadFromRoute(),
);
</script>

<template>
  <div v-if="loading || !rate" class="p-10 text-sm text-pc-muted">Cargando tarifa...</div>

  <DocumentPageTemplate
    v-else
    v-model:mode="mode"
    :is-new="isNew"
    :icon="rate.icon"
    :title="rate.name"
    :subtitle="
      isNew
        ? 'Nueva tarifa · Aún no guardada'
        : 'Tarifa reutilizable para mano de obra, post-procesado o servicios'
    "
    :saving="saving"
    :doc-ref="
      isNew
        ? undefined
        : {
            module: 'catalog',
            kind: 'rate',
            id: rate.id,
            icon: rate.icon,
            title: rate.name,
            subtitle: rate.rateKind,
            updatedAt: rate.updatedAt,
          }
    "
    @update:icon="rate.icon = $event"
    @update:title="rate.name = $event"
    @save="handleSave"
    @cancel="handleCancel"
  >
    <template #properties>
      <PropertyRow icon="🏷️" label="Tipo">
        <SelectPill
          v-if="isEdit"
          :model-value="rate.rateKind"
          :options="KIND_OPTIONS"
          @update:model-value="rate.rateKind = $event as RateKind"
        />
        <div v-else class="px-2">
          <PcBadge :tone="pillTone(KIND_OPTIONS, rate.rateKind)">
            {{ pillLabel(KIND_OPTIONS, rate.rateKind) }}
          </PcBadge>
        </div>
      </PropertyRow>

      <PropertyRow icon="⏱️" label="Modalidad">
        <SelectPill
          v-if="isEdit"
          :model-value="rate.billingMode"
          :options="BILLING_OPTIONS"
          @update:model-value="rate.billingMode = $event as BillingMode"
        />
        <div v-else class="px-2">
          <PcBadge :tone="pillTone(BILLING_OPTIONS, rate.billingMode)">
            {{ pillLabel(BILLING_OPTIONS, rate.billingMode) }}
          </PcBadge>
        </div>
      </PropertyRow>

      <PropertyRow icon="💵" :label="rate.billingMode === 'hourly' ? 'Costo / hora' : 'Costo fijo'">
        <div v-if="isEdit" class="w-32">
          <MoneyInput
            :model-value="rate.rateCostScaled"
            @update:model-value="rate.rateCostScaled = $event"
          />
        </div>
        <span v-else class="px-2 text-sm text-pc-text">
          <MoneyText :scaled="rate.rateCostScaled" />
        </span>
      </PropertyRow>

      <PropertyRow icon="🏷️" label="Precio sugerido">
        <div v-if="isEdit" class="w-32">
          <MoneyInput
            :model-value="rate.defaultPriceScaled"
            @update:model-value="rate.defaultPriceScaled = $event"
          />
        </div>
        <span v-else class="px-2 text-sm text-pc-text">
          <MoneyText :scaled="rate.defaultPriceScaled" />
        </span>
      </PropertyRow>

      <PropertyRow icon="📝" label="Notas">
        <PcInlineInput
          v-if="isEdit"
          :model-value="rate.notes ?? ''"
          placeholder="Notas..."
          @update:model-value="rate.notes = $event"
        />
        <span v-else class="px-2 text-sm text-pc-text">{{ rate.notes || "—" }}</span>
      </PropertyRow>
    </template>
  </DocumentPageTemplate>
</template>

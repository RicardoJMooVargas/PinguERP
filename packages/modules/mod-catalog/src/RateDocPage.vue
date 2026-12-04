<script setup lang="ts">
import { onMounted, ref, watch } from "vue";
import { useRoute, useRouter } from "vue-router";
import {
  api,
  type BillingMode,
  type LaborRateDto,
  type RateKind,
} from "@pingu/core-contracts";
import {
  DocumentPageTemplate,
  MoneyInput,
  PcInlineInput,
  PropertyRow,
  SelectPill,
  usePageShell,
  type PillOption,
} from "@pingu/design-system";

const route = useRoute();
const router = useRouter();
const { setPageMeta, setSaveStatus, refreshSidebar } = usePageShell();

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

let timer: ReturnType<typeof setTimeout> | null = null;

function syncMeta() {
  if (!rate.value) return;
  setPageMeta({
    breadcrumbs: [
      { icon: "📦", label: "Catálogo", to: "/catalogo" },
      { icon: rate.value.icon, label: rate.value.name || "Sin nombre" },
    ],
    saveStatus: "idle",
    menuActions: [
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

async function load(id: string) {
  loading.value = true;
  rate.value = await api.catalog.getRate(id);
  loading.value = false;
  syncMeta();
}

function scheduleSave() {
  if (!rate.value || loading.value) return;
  setSaveStatus("saving");
  if (timer) clearTimeout(timer);
  const current = rate.value;
  timer = setTimeout(async () => {
    try {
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
      syncMeta();
      setSaveStatus("saved");
      refreshSidebar();
    } catch (e) {
      console.error(e);
      setSaveStatus("idle");
    }
  }, 600);
}

onMounted(() => load(String(route.params.id)));
watch(
  () => route.params.id,
  (id) => {
    if (id) load(String(id));
  },
);
</script>

<template>
  <div v-if="loading || !rate" class="p-10 text-sm text-pc-muted">Cargando tarifa...</div>

  <DocumentPageTemplate
    v-else
    :icon="rate.icon"
    :title="rate.name"
    subtitle="Tarifa reutilizable para mano de obra, post-procesado o servicios"
    @update:icon="rate.icon = $event; scheduleSave()"
    @update:title="rate.name = $event; scheduleSave()"
  >
    <template #properties>
      <PropertyRow icon="🏷️" label="Tipo">
        <SelectPill
          :model-value="rate.rateKind"
          :options="KIND_OPTIONS"
          @update:model-value="rate.rateKind = $event as RateKind; scheduleSave()"
        />
      </PropertyRow>
      <PropertyRow icon="⏱️" label="Modalidad">
        <SelectPill
          :model-value="rate.billingMode"
          :options="BILLING_OPTIONS"
          @update:model-value="rate.billingMode = $event as BillingMode; scheduleSave()"
        />
      </PropertyRow>
      <PropertyRow icon="💵" :label="rate.billingMode === 'hourly' ? 'Costo / hora' : 'Costo fijo'">
        <div class="w-32">
          <MoneyInput
            :model-value="rate.rateCostScaled"
            @update:model-value="rate.rateCostScaled = $event; scheduleSave()"
          />
        </div>
      </PropertyRow>
      <PropertyRow icon="🏷️" label="Precio sugerido">
        <div class="w-32">
          <MoneyInput
            :model-value="rate.defaultPriceScaled"
            @update:model-value="rate.defaultPriceScaled = $event; scheduleSave()"
          />
        </div>
      </PropertyRow>
      <PropertyRow icon="📝" label="Notas">
        <PcInlineInput
          :model-value="rate.notes ?? ''"
          placeholder="Notas..."
          @update:model-value="rate.notes = $event; scheduleSave()"
        />
      </PropertyRow>
    </template>
  </DocumentPageTemplate>
</template>

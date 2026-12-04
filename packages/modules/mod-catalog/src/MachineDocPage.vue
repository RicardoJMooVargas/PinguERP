<script setup lang="ts">
import { onMounted, ref, watch } from "vue";
import { useRoute, useRouter } from "vue-router";
import { api, type MachineDto } from "@pingu/core-contracts";
import {
  DocumentPageTemplate,
  MoneyInput,
  PcInlineInput,
  PropertyRow,
  usePageShell,
} from "@pingu/design-system";

const route = useRoute();
const router = useRouter();
const { setPageMeta, setSaveStatus, refreshSidebar } = usePageShell();

const machine = ref<MachineDto | null>(null);
const loading = ref(true);

let timer: ReturnType<typeof setTimeout> | null = null;

function syncMeta() {
  if (!machine.value) return;
  setPageMeta({
    breadcrumbs: [
      { icon: "📦", label: "Catálogo", to: "/catalogo" },
      { icon: machine.value.icon, label: machine.value.name || "Sin nombre" },
    ],
    saveStatus: "idle",
    menuActions: [
      {
        label: "Enviar a papelera",
        icon: "🗑️",
        danger: true,
        onClick: async () => {
          if (!machine.value) return;
          await api.catalog.deleteMachine(machine.value.id);
          refreshSidebar();
          await router.push("/catalogo");
        },
      },
    ],
  });
}

async function load(id: string) {
  loading.value = true;
  machine.value = await api.catalog.getMachine(id);
  loading.value = false;
  syncMeta();
}

function scheduleSave() {
  if (!machine.value || loading.value) return;
  setSaveStatus("saving");
  if (timer) clearTimeout(timer);
  const current = machine.value;
  timer = setTimeout(async () => {
    try {
      const updated = await api.catalog.updateMachine(current.id, {
        icon: current.icon,
        name: current.name.trim() || "Sin nombre",
        model: current.model ?? null,
        powerWatts: Number(current.powerWatts) || 0,
        kwhCostOverrideScaled: current.kwhCostOverrideScaled ?? null,
        depreciationPerHourScaled: current.depreciationPerHourScaled,
        maintenancePerHourScaled: current.maintenancePerHourScaled,
        notes: current.notes ?? null,
        isActive: current.isActive,
      });
      machine.value = updated;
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
  <div v-if="loading || !machine" class="p-10 text-sm text-pc-muted">Cargando máquina...</div>

  <DocumentPageTemplate
    v-else
    :icon="machine.icon"
    :title="machine.name"
    subtitle="Parámetros de consumo eléctrico y desgaste por hora"
    @update:icon="machine.icon = $event; scheduleSave()"
    @update:title="machine.name = $event; scheduleSave()"
  >
    <template #properties>
      <PropertyRow icon="🏷️" label="Modelo">
        <PcInlineInput
          :model-value="machine.model ?? ''"
          placeholder="Opcional"
          @update:model-value="machine.model = $event; scheduleSave()"
        />
      </PropertyRow>
      <PropertyRow icon="⚡" label="Consumo (Watts)">
        <input
          type="number"
          min="0"
          :value="machine.powerWatts"
          @input="machine.powerWatts = Number(($event.target as HTMLInputElement).value) || 0; scheduleSave()"
          class="w-28 px-2 py-1 text-sm bg-transparent rounded-[6px] outline-none hover:bg-pc-hover/70 focus:bg-pc-bg focus:ring-1 focus:ring-pc-accent tabular-nums"
        />
      </PropertyRow>
      <PropertyRow icon="📉" label="Depreciación / hora">
        <div class="w-32">
          <MoneyInput
            :model-value="machine.depreciationPerHourScaled"
            @update:model-value="machine.depreciationPerHourScaled = $event; scheduleSave()"
          />
        </div>
      </PropertyRow>
      <PropertyRow icon="🔧" label="Mantenimiento / hora">
        <div class="w-32">
          <MoneyInput
            :model-value="machine.maintenancePerHourScaled"
            @update:model-value="machine.maintenancePerHourScaled = $event; scheduleSave()"
          />
        </div>
      </PropertyRow>
      <PropertyRow icon="📝" label="Notas">
        <PcInlineInput
          :model-value="machine.notes ?? ''"
          placeholder="Notas de operación..."
          @update:model-value="machine.notes = $event; scheduleSave()"
        />
      </PropertyRow>
    </template>
  </DocumentPageTemplate>
</template>

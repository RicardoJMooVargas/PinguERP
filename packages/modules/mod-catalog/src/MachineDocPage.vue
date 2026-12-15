<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import { useRoute, useRouter } from "vue-router";
import { api, type DocumentMode, type MachineDto } from "@pingu/core-contracts";
import {
  DocumentPageTemplate,
  MoneyInput,
  MoneyText,
  PcInlineInput,
  PropertyRow,
  usePageShell,
} from "@pingu/design-system";

const route = useRoute();
const router = useRouter();
const { setPageMeta, setSaveStatus, refreshSidebar } = usePageShell();

const isNew = computed(() => route.name === "catalog-machine-new" || !route.params.id);
const mode = ref<DocumentMode>("view");
const saving = ref(false);
const isEdit = computed(() => mode.value === "edit");

const machine = ref<MachineDto | null>(null);
const loading = ref(true);

function createBlankMachine(): MachineDto {
  const now = Date.now();
  return {
    id: "",
    icon: "🖨️",
    name: "",
    model: null,
    powerWatts: 150,
    kwhCostOverrideScaled: null,
    depreciationPerHourScaled: 0,
    maintenancePerHourScaled: 0,
    notes: null,
    isActive: true,
    version: 1,
    createdAt: now,
    updatedAt: now,
  };
}

function syncMeta() {
  if (!machine.value) return;
  setPageMeta({
    breadcrumbs: [
      { icon: "📦", label: "Catálogo", to: "/catalogo" },
      {
        icon: machine.value.icon,
        label: machine.value.name || (isNew.value ? "Nueva máquina" : "Sin nombre"),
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
              if (!machine.value) return;
              await api.catalog.deleteMachine(machine.value.id);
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
      const src = await api.catalog.getMachine(fromId);
      machine.value = { ...src, id: "", name: `${src.name} (copia)` };
    } else {
      machine.value = createBlankMachine();
    }
  } else {
    machine.value = await api.catalog.getMachine(String(route.params.id));
    mode.value = route.query.mode === "edit" ? "edit" : "view";
  }
  loading.value = false;
  syncMeta();
}

async function handleSave() {
  if (!machine.value || saving.value) return;
  saving.value = true;
  setSaveStatus("saving");
  const current = machine.value;
  try {
    if (isNew.value) {
      const created = await api.catalog.createMachine({
        icon: current.icon,
        name: current.name.trim() || "Sin nombre",
        model: current.model ?? null,
        powerWatts: Number(current.powerWatts) || 0,
        kwhCostOverrideScaled: current.kwhCostOverrideScaled ?? null,
        depreciationPerHourScaled: current.depreciationPerHourScaled,
        maintenancePerHourScaled: current.maintenancePerHourScaled,
        notes: current.notes ?? null,
      });
      refreshSidebar();
      setSaveStatus("saved");
      mode.value = "view";
      await router.replace({
        path: `/catalogo/maquina/${created.id}`,
        query: { mode: "view" },
      });
    } else {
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
      refreshSidebar();
      setSaveStatus("saved");
      mode.value = "view";
      if (route.query.mode === "edit") {
        await router.replace({
          path: `/catalogo/maquina/${updated.id}`,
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
  if (route.query.mode === "edit" && machine.value) {
    await router.replace({
      path: `/catalogo/maquina/${machine.value.id}`,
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
  <div v-if="loading || !machine" class="p-10 text-sm text-pc-muted">Cargando máquina...</div>

  <DocumentPageTemplate
    v-else
    v-model:mode="mode"
    :is-new="isNew"
    :icon="machine.icon"
    :title="machine.name"
    :subtitle="
      isNew
        ? 'Nueva máquina · Aún no guardada'
        : 'Parámetros de consumo eléctrico y desgaste por hora'
    "
    :saving="saving"
    :doc-ref="
      isNew
        ? undefined
        : {
            module: 'catalog',
            kind: 'machine',
            id: machine.id,
            icon: machine.icon,
            title: machine.name,
            subtitle: 'Máquina',
            updatedAt: machine.updatedAt,
          }
    "
    @update:icon="machine.icon = $event"
    @update:title="machine.name = $event"
    @save="handleSave"
    @cancel="handleCancel"
  >
    <template #properties>
      <PropertyRow icon="🏷️" label="Modelo">
        <PcInlineInput
          v-if="isEdit"
          :model-value="machine.model ?? ''"
          placeholder="Opcional"
          @update:model-value="machine.model = $event"
        />
        <span v-else class="px-2 text-sm text-pc-text">{{ machine.model || "—" }}</span>
      </PropertyRow>

      <PropertyRow icon="⚡" label="Consumo (Watts)">
        <input
          v-if="isEdit"
          type="number"
          min="0"
          :value="machine.powerWatts"
          @input="machine.powerWatts = Number(($event.target as HTMLInputElement).value) || 0"
          class="w-28 px-2 py-1 text-sm bg-transparent rounded-[6px] outline-none hover:bg-pc-hover/70 focus:bg-pc-bg focus:ring-1 focus:ring-pc-accent tabular-nums"
        />
        <span v-else class="px-2 text-sm text-pc-text tabular-nums">{{ machine.powerWatts }} W</span>
      </PropertyRow>

      <PropertyRow icon="📉" label="Depreciación / hora">
        <div v-if="isEdit" class="w-32">
          <MoneyInput
            :model-value="machine.depreciationPerHourScaled"
            @update:model-value="machine.depreciationPerHourScaled = $event"
          />
        </div>
        <span v-else class="px-2 text-sm text-pc-text">
          <MoneyText :scaled="machine.depreciationPerHourScaled" />
        </span>
      </PropertyRow>

      <PropertyRow icon="🔧" label="Mantenimiento / hora">
        <div v-if="isEdit" class="w-32">
          <MoneyInput
            :model-value="machine.maintenancePerHourScaled"
            @update:model-value="machine.maintenancePerHourScaled = $event"
          />
        </div>
        <span v-else class="px-2 text-sm text-pc-text">
          <MoneyText :scaled="machine.maintenancePerHourScaled" />
        </span>
      </PropertyRow>

      <PropertyRow icon="📝" label="Notas">
        <PcInlineInput
          v-if="isEdit"
          :model-value="machine.notes ?? ''"
          placeholder="Notas de operación..."
          @update:model-value="machine.notes = $event"
        />
        <span v-else class="px-2 text-sm text-pc-text">{{ machine.notes || "—" }}</span>
      </PropertyRow>
    </template>
  </DocumentPageTemplate>
</template>

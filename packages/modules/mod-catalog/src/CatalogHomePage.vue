<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { useRouter } from "vue-router";
import {
  api,
  formatMoney,
  type CatalogItemDto,
  type CatalogItemKind,
  type LaborRateDto,
  type MachineDto,
} from "@pingu/core-contracts";
import {
  ModuleHomeTemplate,
  PcBadge,
  PcButton,
  usePageShell,
  type ModuleHomeGroup,
} from "@pingu/design-system";

const router = useRouter();
const { setPageMeta, refreshSidebar } = usePageShell();

const items = ref<CatalogItemDto[]>([]);
const machines = ref<MachineDto[]>([]);
const rates = ref<LaborRateDto[]>([]);

const groups = computed<ModuleHomeGroup[]>(() => {
  const byKind = (kind: CatalogItemKind) =>
    items.value
      .filter((i) => i.itemKind === kind)
      .map((i) => ({
        id: i.id,
        icon: i.icon,
        title: i.name,
        meta:
          kind === "product"
            ? formatMoney(i.salePriceWithTaxScaled)
            : `${formatMoney(i.purchaseCostScaled)} / ${i.purchaseUnitId}`,
        to: `/catalogo/item/${i.id}`,
      }));

  return [
    { key: "products", title: "🛍️ Productos", items: byKind("product") },
    { key: "materials", title: "🧵 Materiales", items: byKind("material") },
    { key: "supplies", title: "📦 Insumos", items: byKind("supply") },
    { key: "services", title: "🛠️ Servicios", items: byKind("service") },
    {
      key: "machines",
      title: "🖨️ Máquinas",
      items: machines.value.map((m) => ({
        id: m.id,
        icon: m.icon,
        title: m.name,
        meta: `${m.powerWatts} W`,
        to: `/catalogo/maquina/${m.id}`,
      })),
    },
    {
      key: "rates",
      title: "🔧 Mano de obra y procesos",
      items: rates.value.map((r) => ({
        id: r.id,
        icon: r.icon,
        title: r.name,
        meta: `${formatMoney(r.rateCostScaled)}${r.billingMode === "hourly" ? "/h" : ""}`,
        to: `/catalogo/tarifa/${r.id}`,
      })),
    },
  ];
});

async function load() {
  const [it, ma, ra] = await Promise.all([
    api.catalog.listItems(),
    api.catalog.listMachines(),
    api.catalog.listRates(),
  ]);
  items.value = it;
  machines.value = ma;
  rates.value = ra;
}

async function createItem(kind: CatalogItemKind) {
  const created = await api.catalog.createItem({
    itemKind: kind,
    name:
      kind === "product"
        ? "Nuevo producto"
        : kind === "material"
          ? "Nuevo material"
          : kind === "supply"
            ? "Nuevo insumo"
            : "Nuevo servicio",
    purchaseUnitId: kind === "material" ? "kg" : "unit",
    purchasePackQtyScaled: 10000,
    purchaseCostScaled: 0,
    defaultUsageUnitId: kind === "material" ? "g" : "unit",
    pricingMode: "cost_plus_margin",
    defaultProfitMarginBps: 10000,
    taxRateBps: 1600,
    salePriceWithoutTaxScaled: 0,
  });
  refreshSidebar();
  await router.push(`/catalogo/item/${created.id}`);
}

async function createMachine() {
  const created = await api.catalog.createMachine({
    name: "Nueva máquina",
    powerWatts: 150,
    depreciationPerHourScaled: 0,
    maintenancePerHourScaled: 0,
  });
  refreshSidebar();
  await router.push(`/catalogo/maquina/${created.id}`);
}

async function createRate() {
  const created = await api.catalog.createRate({
    rateKind: "labor",
    name: "Nueva tarifa",
    billingMode: "hourly",
    rateCostScaled: 1000000,
    defaultPriceScaled: 2000000,
  });
  refreshSidebar();
  await router.push(`/catalogo/tarifa/${created.id}`);
}

onMounted(() => {
  setPageMeta({
    breadcrumbs: [{ icon: "📦", label: "Catálogo" }],
  });
  load();
});
</script>

<template>
  <ModuleHomeTemplate
    icon="📦"
    title="Catálogo de Recursos"
    description="Productos vendibles, materiales con conversión de unidades, insumos, máquinas y tarifas"
    :groups="groups"
  >
    <template #actions>
      <PcButton variant="soft" size="sm" @click="createItem('material')">+ Material</PcButton>
      <PcButton variant="soft" size="sm" @click="createMachine">+ Máquina</PcButton>
      <PcButton variant="soft" size="sm" @click="createRate">+ Tarifa</PcButton>
      <PcButton variant="ink" size="sm" @click="createItem('product')">+ Producto</PcButton>
    </template>

    <template #table>
      <div class="border border-pc-border rounded-[8px] overflow-hidden">
        <table class="w-full text-sm border-collapse">
          <thead>
            <tr class="bg-pc-sidebar border-b border-pc-border text-xs text-pc-muted">
              <th class="py-2 px-3 text-left font-medium">Nombre</th>
              <th class="py-2 px-3 text-left font-medium">Categoría</th>
              <th class="py-2 px-3 text-right font-medium">Costo compra / Base</th>
              <th class="py-2 px-3 text-right font-medium">Precio c/IVA</th>
            </tr>
          </thead>
          <tbody>
            <tr
              v-for="i in items"
              :key="i.id"
              @click="router.push(`/catalogo/item/${i.id}`)"
              class="border-b border-pc-border/60 hover:bg-pc-hover/50 cursor-pointer transition-colors"
            >
              <td class="py-2 px-3 font-medium text-pc-text">
                <span class="mr-2">{{ i.icon }}</span>{{ i.name }}
              </td>
              <td class="py-2 px-3">
                <PcBadge tone="blue">{{ i.itemKind }}</PcBadge>
              </td>
              <td class="py-2 px-3 text-right tabular-nums text-pc-muted">
                {{ formatMoney(i.purchaseCostScaled) }} / {{ i.purchaseUnitId }}
              </td>
              <td class="py-2 px-3 text-right tabular-nums font-medium">
                {{ i.itemKind === 'product' ? formatMoney(i.salePriceWithTaxScaled) : '—' }}
              </td>
            </tr>
            <tr
              v-for="m in machines"
              :key="m.id"
              @click="router.push(`/catalogo/maquina/${m.id}`)"
              class="border-b border-pc-border/60 hover:bg-pc-hover/50 cursor-pointer transition-colors"
            >
              <td class="py-2 px-3 font-medium text-pc-text">
                <span class="mr-2">{{ m.icon }}</span>{{ m.name }}
              </td>
              <td class="py-2 px-3"><PcBadge tone="neutral">máquina</PcBadge></td>
              <td class="py-2 px-3 text-right tabular-nums text-pc-muted">{{ m.powerWatts }} W</td>
              <td class="py-2 px-3 text-right text-pc-faint">—</td>
            </tr>
            <tr
              v-for="r in rates"
              :key="r.id"
              @click="router.push(`/catalogo/tarifa/${r.id}`)"
              class="border-b border-pc-border/60 hover:bg-pc-hover/50 cursor-pointer transition-colors"
            >
              <td class="py-2 px-3 font-medium text-pc-text">
                <span class="mr-2">{{ r.icon }}</span>{{ r.name }}
              </td>
              <td class="py-2 px-3"><PcBadge tone="amber">{{ r.rateKind }}</PcBadge></td>
              <td class="py-2 px-3 text-right tabular-nums text-pc-muted">
                {{ formatMoney(r.rateCostScaled) }}{{ r.billingMode === 'hourly' ? '/h' : '' }}
              </td>
              <td class="py-2 px-3 text-right tabular-nums">
                {{ formatMoney(r.defaultPriceScaled) }}
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </template>
  </ModuleHomeTemplate>
</template>

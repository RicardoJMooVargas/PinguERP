<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import { useRoute, useRouter } from "vue-router";
import {
  api,
  formatDateShort,
  formatMoney,
  type BillingMode,
  type CalcResult,
  type CatalogItemDto,
  type ContactDto,
  type LaborRateDto,
  type MachineDto,
  type QuotationDoc,
  type QuotationDraft,
  type QuotationStatus,
  type QuotationType,
  type UnitDto,
  type WorkspaceSettingsDto,
} from "@pingu/core-contracts";
import {
  DocRefChip,
  DocumentPageTemplate,
  InlineTable,
  InternalPanel,
  MoneyInput,
  MoneyText,
  PcButton,
  PcCheckbox,
  PcInlineInput,
  PercentInput,
  PropertyRow,
  QtyInput,
  RelationPicker,
  SelectPill,
  TotalsBreakdownCard,
  usePageShell,
  type CostBreakdownItem,
  type PillOption,
  type RelationOption,
} from "@pingu/design-system";

const route = useRoute();
const router = useRouter();
const { setPageMeta, setSaveStatus, refreshSidebar } = usePageShell();

const doc = ref<QuotationDoc | null>(null);
const preview = ref<CalcResult | null>(null);
const loading = ref(true);

const contacts = ref<ContactDto[]>([]);
const catalogItems = ref<CatalogItemDto[]>([]);
const machines = ref<MachineDto[]>([]);
const rates = ref<LaborRateDto[]>([]);
const units = ref<UnitDto[]>([]);
const settings = ref<WorkspaceSettingsDto | null>(null);

const showSuppliesOptional = ref(false);
const showMachinesOptional = ref(false);
const showExternalOptional = ref(false);

// Register Sale Modal
const saleModalOpen = ref(false);
const saleQtyScaled = ref(10000);
const saleContactId = ref<string | null>(null);
const creatingSale = ref(false);

const TYPE_OPTIONS: PillOption[] = [
  { value: "product_sale", label: "Productos", tone: "blue" },
  { value: "production", label: "Producción", tone: "green" },
  { value: "service", label: "Servicio", tone: "amber" },
];

const STATUS_OPTIONS: PillOption[] = [
  { value: "draft", label: "Borrador", tone: "neutral" },
  { value: "ready", label: "Lista", tone: "blue" },
  { value: "sent", label: "Enviada", tone: "green" },
  { value: "archived", label: "Archivada", tone: "amber" },
];

const contactOptions = computed<RelationOption[]>(() =>
  contacts.value.map((c) => ({
    id: c.id,
    icon: c.icon,
    title: c.displayName,
    subtitle: c.phone,
  })),
);

const productOptions = computed<RelationOption[]>(() =>
  catalogItems.value
    .filter((i) => i.itemKind === "product")
    .map((i) => ({
      id: i.id,
      icon: i.icon,
      title: i.name,
      subtitle: formatMoney(i.salePriceWithTaxScaled),
    })),
);

const materialOptions = computed<RelationOption[]>(() =>
  catalogItems.value
    .filter((i) => i.itemKind === "material")
    .map((i) => ({
      id: i.id,
      icon: i.icon,
      title: i.name,
      subtitle: `${formatMoney(i.purchaseCostScaled)} / ${i.purchaseUnitId}`,
    })),
);

const supplyOptions = computed<RelationOption[]>(() =>
  catalogItems.value
    .filter((i) => i.itemKind === "supply" || i.itemKind === "material")
    .map((i) => ({
      id: i.id,
      icon: i.icon,
      title: i.name,
      subtitle: `${formatMoney(i.purchaseCostScaled)} / ${i.purchaseUnitId}`,
    })),
);

const machineOptions = computed<RelationOption[]>(() =>
  machines.value.map((m) => ({
    id: m.id,
    icon: m.icon,
    title: m.name,
    subtitle: `${m.powerWatts} W`,
  })),
);

const laborRateOptions = computed<RelationOption[]>(() =>
  rates.value.map((r) => ({
    id: r.id,
    icon: r.icon,
    title: r.name,
    subtitle: formatMoney(r.rateCostScaled),
  })),
);

const linkedContactRef = computed(() => {
  if (!doc.value?.contactId) return null;
  const c = contacts.value.find((x) => x.id === doc.value?.contactId);
  if (!c) return null;
  return {
    module: "contacts",
    kind: c.contactType,
    id: c.id,
    icon: c.icon,
    title: c.displayName,
    updatedAt: c.updatedAt,
  };
});

const publishedProductRef = computed(() => {
  if (!doc.value?.publishedCatalogItemId) return null;
  return {
    module: "catalog",
    kind: "item",
    id: doc.value.publishedCatalogItemId,
    icon: "🛍️",
    title: doc.value.publishedProductName || doc.value.title,
    updatedAt: doc.value.updatedAt,
  };
});

function buildDraft(d: QuotationDoc): QuotationDraft {
  return {
    id: d.id,
    quotationType: d.quotationType,
    icon: d.icon,
    title: d.title.trim() || "Sin título",
    description: d.description ?? null,
    contactId: d.contactId ?? null,
    isTemplate: d.isTemplate,
    status: d.status,
    batchQtyScaled: d.batchQtyScaled,
    batchUnitLabel: d.batchUnitLabel || "pieza",
    profitMarginBps: d.profitMarginBps,
    taxRateBps: d.taxRateBps,
    roundingMode: d.roundingMode,
    roundingStepScaled: d.roundingStepScaled,
    roundingTarget: d.roundingTarget,
    validUntil: d.validUntil ?? null,
    termsAndNotes: d.termsAndNotes ?? null,
    internalNotes: d.internalNotes ?? null,
    productLines: d.productLines.map((l) => ({
      id: l.id || null,
      catalogItemId: l.catalogItemId ?? null,
      description: l.description,
      qtyScaled: l.qtyScaled,
      unitCostSnapshot: l.unitCostSnapshot,
      taxRateBps: l.taxRateBps,
      unitPriceWithoutTaxScaled: l.unitPriceWithoutTaxScaled,
      discountBps: l.discountBps,
    })),
    materials: d.materials.map((m) => ({
      id: m.id || null,
      catalogItemId: m.catalogItemId ?? null,
      nameSnapshot: m.nameSnapshot,
      usageUnitId: m.usageUnitId,
      qtyUsedScaled: m.qtyUsedScaled,
      wasteBps: m.wasteBps,
      unitCostInUsageUnitScaled: m.unitCostInUsageUnitScaled,
    })),
    supplies: d.supplies.map((s) => ({
      id: s.id || null,
      catalogItemId: s.catalogItemId ?? null,
      nameSnapshot: s.nameSnapshot,
      usageUnitId: s.usageUnitId,
      qtyUsedScaled: s.qtyUsedScaled,
      unitCostScaled: s.unitCostScaled,
    })),
    laborLines: d.laborLines.map((l) => ({
      id: l.id || null,
      rateId: l.rateId ?? null,
      description: l.description,
      billingMode: l.billingMode,
      durationMinutes: l.durationMinutes,
      qtyScaled: l.qtyScaled,
      unitRateScaled: l.unitRateScaled,
    })),
    machineLines: d.machineLines.map((m) => ({
      id: m.id || null,
      machineId: m.machineId ?? null,
      machineNameSnapshot: m.machineNameSnapshot,
      usageMinutes: m.usageMinutes,
      powerWattsSnapshot: m.powerWattsSnapshot,
      kwhCostSnapshotScaled: m.kwhCostSnapshotScaled,
      depreciationPerHourScaled: m.depreciationPerHourScaled,
      maintenancePerHourScaled: m.maintenancePerHourScaled,
    })),
    externalServices: d.externalServices.map((e) => ({
      id: e.id || null,
      rateId: e.rateId ?? null,
      supplierContactId: e.supplierContactId ?? null,
      description: e.description,
      qtyScaled: e.qtyScaled,
      unitCostScaled: e.unitCostScaled,
    })),
  };
}

let saveTimer: ReturnType<typeof setTimeout> | null = null;

function syncPageMeta() {
  if (!doc.value) return;
  const d = doc.value;
  const actions = [
    {
      label: "Duplicar cotización",
      icon: "📋",
      onClick: async () => {
        const dup = await api.quotations.duplicate(d.id);
        refreshSidebar();
        await router.push(`/cotizaciones/${dup.id}`);
      },
    },
  ];
  if (d.quotationType === "production") {
    actions.push({
      label: "Publicar como producto",
      icon: "🛍️",
      onClick: async () => {
        const updated = await api.quotations.publishAsProduct(d.id);
        doc.value = updated;
        catalogItems.value = await api.catalog.listItems();
        refreshSidebar();
      },
    });
  }
  actions.push({
    label: "Enviar a papelera",
    icon: "🗑️",
    onClick: async () => {
      await api.quotations.delete(d.id);
      refreshSidebar();
      await router.push("/cotizaciones");
    },
  });

  setPageMeta({
    breadcrumbs: [
      { icon: "📄", label: "Cotizaciones", to: "/cotizaciones" },
      { icon: d.icon, label: `${d.folio} · ${d.title}` },
    ],
    saveStatus: "idle",
    menuActions: actions,
  });
}

async function load(id: string) {
  loading.value = true;
  const [q, ct, items, mach, rt, un, st] = await Promise.all([
    api.quotations.get(id),
    api.contacts.list(),
    api.catalog.listItems(),
    api.catalog.listMachines(),
    api.catalog.listRates(),
    api.settings.listUnits(),
    api.settings.get(),
  ]);
  doc.value = q;
  contacts.value = ct;
  catalogItems.value = items;
  machines.value = mach;
  rates.value = rt;
  units.value = un;
  settings.value = st;

  showSuppliesOptional.value = q.supplies.length > 0;
  showMachinesOptional.value = q.machineLines.length > 0;
  showExternalOptional.value = q.externalServices.length > 0;

  preview.value = await api.quotations.calc(buildDraft(q));
  loading.value = false;
  syncPageMeta();
}

async function onChanged() {
  if (!doc.value || loading.value) return;
  const draft = buildDraft(doc.value);
  preview.value = await api.quotations.calc(draft);

  setSaveStatus("saving");
  if (saveTimer) clearTimeout(saveTimer);
  saveTimer = setTimeout(async () => {
    try {
      const saved = await api.quotations.save(buildDraft(doc.value!));
      // Preserve live user edits only if nothing else changed; sync IDs cleanly
      doc.value = saved;
      preview.value = await api.quotations.calc(buildDraft(saved));
      syncPageMeta();
      setSaveStatus("saved");
      refreshSidebar();
    } catch (e) {
      console.error(e);
      setSaveStatus("idle");
    }
  }, 600);
}

// Totals read strictly from Rust `preview` (or saved doc)
const totals = computed(() => {
  const p = preview.value;
  const d = doc.value;
  return {
    directCostTotalScaled: p?.directCostTotalScaled ?? d?.directCostTotalScaled ?? 0,
    profitAmountScaled: p?.profitAmountScaled ?? d?.profitAmountScaled ?? 0,
    effectiveMarginBps: p?.effectiveMarginBps ?? d?.effectiveMarginBps ?? 0,
    roundingAdjustmentScaled: p?.roundingAdjustmentScaled ?? d?.roundingAdjustmentScaled ?? 0,
    subtotalWithoutTaxScaled: p?.subtotalWithoutTaxScaled ?? d?.subtotalWithoutTaxScaled ?? 0,
    taxTotalScaled: p?.taxTotalScaled ?? d?.taxTotalScaled ?? 0,
    totalWithTaxScaled: p?.totalWithTaxScaled ?? d?.totalWithTaxScaled ?? 0,
    unitPriceWithoutTaxScaled: p?.unitPriceWithoutTaxScaled ?? d?.unitPriceWithoutTaxScaled ?? 0,
    unitPriceWithTaxScaled: p?.unitPriceWithTaxScaled ?? d?.unitPriceWithTaxScaled ?? 0,
    materialsCostScaled: p?.materialsCostScaled ?? d?.materialsCostScaled ?? 0,
    suppliesCostScaled: p?.suppliesCostScaled ?? d?.suppliesCostScaled ?? 0,
    laborCostScaled: p?.laborCostScaled ?? d?.laborCostScaled ?? 0,
    machineEnergyCostScaled: p?.machineEnergyCostScaled ?? d?.machineEnergyCostScaled ?? 0,
    machineWearCostScaled: p?.machineWearCostScaled ?? d?.machineWearCostScaled ?? 0,
    externalServicesCostScaled: p?.externalServicesCostScaled ?? d?.externalServicesCostScaled ?? 0,
  };
});

const breakdownItems = computed<CostBreakdownItem[]>(() => {
  if (!doc.value) return [];
  if (doc.value.quotationType === "product_sale") {
    return [{ label: "Costo de productos", amountScaled: totals.value.directCostTotalScaled }];
  }
  return [
    { label: "Materiales", amountScaled: totals.value.materialsCostScaled },
    { label: "Insumos", amountScaled: totals.value.suppliesCostScaled },
    { label: "Mano de obra", amountScaled: totals.value.laborCostScaled },
    {
      label: "Electricidad máq.",
      amountScaled: totals.value.machineEnergyCostScaled,
    },
    { label: "Desgaste máq.", amountScaled: totals.value.machineWearCostScaled },
    { label: "Post-procesado", amountScaled: totals.value.externalServicesCostScaled },
  ].filter((x) => x.amountScaled > 0 || doc.value?.quotationType === "production");
});

// Add & pick line helpers
function addProductLine() {
  if (!doc.value) return;
  doc.value.productLines.push({
    id: "",
    lineOrder: doc.value.productLines.length + 1,
    catalogItemId: null,
    description: "Producto o concepto",
    qtyScaled: 10000,
    unitCostSnapshot: 0,
    taxRateBps: settings.value?.defaultTaxRateBps ?? 1600,
    unitPriceWithoutTaxScaled: 0,
    unitPriceWithTaxScaled: 0,
    discountBps: 0,
    lineSubtotalWithoutTaxScaled: 0,
    lineTaxScaled: 0,
    lineTotalWithTaxScaled: 0,
  });
  onChanged();
}

function pickProductForLine(idx: number, itemId: string | null) {
  if (!doc.value || !itemId) return;
  const line = doc.value.productLines[idx];
  const item = catalogItems.value.find((i) => i.id === itemId);
  if (!line || !item) return;
  line.catalogItemId = item.id;
  line.description = item.name;
  line.unitCostSnapshot = item.purchaseCostScaled;
  line.taxRateBps = item.taxRateBps;
  line.unitPriceWithoutTaxScaled = item.salePriceWithoutTaxScaled;
  onChanged();
}

function addMaterialLine() {
  if (!doc.value) return;
  doc.value.materials.push({
    id: "",
    lineOrder: doc.value.materials.length + 1,
    catalogItemId: null,
    nameSnapshot: "Material",
    usageUnitId: "g",
    qtyUsedScaled: 10000,
    wasteBps: settings.value?.defaultWasteBps ?? 500,
    unitCostInUsageUnitScaled: 0,
    lineCostTotalScaled: 0,
  });
  onChanged();
}

async function pickMaterial(idx: number, itemId: string | null) {
  if (!doc.value || !itemId) return;
  const row = doc.value.materials[idx];
  const item = catalogItems.value.find((i) => i.id === itemId);
  if (!row || !item) return;
  row.catalogItemId = item.id;
  row.nameSnapshot = item.name;
  row.usageUnitId = item.defaultUsageUnitId;
  try {
    row.unitCostInUsageUnitScaled = await api.catalog.unitCost(
      item.id,
      row.usageUnitId,
    );
  } catch (e) {
    console.error(e);
  }
  onChanged();
}

async function changeMaterialUnit(idx: number, unitId: string) {
  if (!doc.value) return;
  const row = doc.value.materials[idx];
  if (!row) return;
  row.usageUnitId = unitId;
  if (row.catalogItemId) {
    try {
      row.unitCostInUsageUnitScaled = await api.catalog.unitCost(
        row.catalogItemId,
        unitId,
      );
    } catch {
      // Incompatible dimension: leave user-editable unit cost intact
    }
  }
  onChanged();
}

function addSupplyLine() {
  if (!doc.value) return;
  showSuppliesOptional.value = true;
  doc.value.supplies.push({
    id: "",
    lineOrder: doc.value.supplies.length + 1,
    catalogItemId: null,
    nameSnapshot: "Insumo / Refacción",
    usageUnitId: "unit",
    qtyUsedScaled: 10000,
    unitCostScaled: 0,
    lineCostTotalScaled: 0,
  });
  onChanged();
}

async function pickSupply(idx: number, itemId: string | null) {
  if (!doc.value || !itemId) return;
  const row = doc.value.supplies[idx];
  const item = catalogItems.value.find((i) => i.id === itemId);
  if (!row || !item) return;
  row.catalogItemId = item.id;
  row.nameSnapshot = item.name;
  row.usageUnitId = item.defaultUsageUnitId;
  try {
    row.unitCostScaled = await api.catalog.unitCost(item.id, row.usageUnitId);
  } catch {
    row.unitCostScaled = item.purchaseCostScaled;
  }
  onChanged();
}

function addLaborLine() {
  if (!doc.value) return;
  doc.value.laborLines.push({
    id: "",
    lineOrder: doc.value.laborLines.length + 1,
    rateId: null,
    description: doc.value.quotationType === "service" ? "Actividad de servicio" : "Mano de obra",
    billingMode: "hourly",
    durationMinutes: 30,
    qtyScaled: 10000,
    unitRateScaled: 1000000,
    lineTotalScaled: 0,
  });
  onChanged();
}

function pickLaborRate(idx: number, rateId: string | null) {
  if (!doc.value || !rateId) return;
  const row = doc.value.laborLines[idx];
  const r = rates.value.find((x) => x.id === rateId);
  if (!row || !r) return;
  row.rateId = r.id;
  row.description = r.name;
  row.billingMode = r.billingMode;
  row.unitRateScaled = r.rateCostScaled;
  onChanged();
}

function addMachineLine() {
  if (!doc.value) return;
  showMachinesOptional.value = true;
  doc.value.machineLines.push({
    id: "",
    lineOrder: doc.value.machineLines.length + 1,
    machineId: null,
    machineNameSnapshot: "Máquina",
    usageMinutes: 60,
    powerWattsSnapshot: 150,
    kwhCostSnapshotScaled: settings.value?.electricityKwhCostScaled ?? 30000,
    depreciationPerHourScaled: 0,
    maintenancePerHourScaled: 0,
    energyCostScaled: 0,
    wearCostScaled: 0,
    lineCostTotalScaled: 0,
  });
  onChanged();
}

function pickMachine(idx: number, machineId: string | null) {
  if (!doc.value || !machineId) return;
  const row = doc.value.machineLines[idx];
  const m = machines.value.find((x) => x.id === machineId);
  if (!row || !m) return;
  row.machineId = m.id;
  row.machineNameSnapshot = m.name;
  row.powerWattsSnapshot = m.powerWatts;
  row.kwhCostSnapshotScaled =
    m.kwhCostOverrideScaled ?? settings.value?.electricityKwhCostScaled ?? 30000;
  row.depreciationPerHourScaled = m.depreciationPerHourScaled;
  row.maintenancePerHourScaled = m.maintenancePerHourScaled;
  onChanged();
}

function addExternalLine() {
  if (!doc.value) return;
  showExternalOptional.value = true;
  doc.value.externalServices.push({
    id: "",
    lineOrder: doc.value.externalServices.length + 1,
    rateId: null,
    supplierContactId: null,
    description: "Post-procesado / Servicio externo",
    qtyScaled: 10000,
    unitCostScaled: 0,
    lineCostTotalScaled: 0,
  });
  onChanged();
}

function pickExternalRate(idx: number, rateId: string | null) {
  if (!doc.value || !rateId) return;
  const row = doc.value.externalServices[idx];
  const r = rates.value.find((x) => x.id === rateId);
  if (!row || !r) return;
  row.rateId = r.id;
  row.description = r.name;
  row.unitCostScaled = r.rateCostScaled;
  onChanged();
}

function openSaleModal() {
  if (!doc.value) return;
  saleQtyScaled.value = 10000;
  saleContactId.value = doc.value.contactId ?? null;
  saleModalOpen.value = true;
}

async function confirmCreateSale() {
  if (!doc.value || creatingSale.value) return;
  creatingSale.value = true;
  try {
    // Ensure latest changes are saved before creating sale
    const saved = await api.quotations.save(buildDraft(doc.value));
    doc.value = saved;
    const sale = await api.sales.createFromQuotation(
      saved.id,
      saleQtyScaled.value,
      saleContactId.value,
    );
    saleModalOpen.value = false;
    refreshSidebar();
    await router.push(`/ventas/${sale.id}`);
  } finally {
    creatingSale.value = false;
  }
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
  <div v-if="loading || !doc" class="p-10 text-sm text-pc-muted">Cargando cotización...</div>

  <DocumentPageTemplate
    v-else
    :icon="doc.icon"
    :title="doc.title"
    :subtitle="`Folio ${doc.folio} · Actualizado ${formatDateShort(doc.updatedAt)}`"
    @update:icon="doc.icon = $event; onChanged()"
    @update:title="doc.title = $event; onChanged()"
  >
    <template #properties>
      <PropertyRow icon="🔢" label="Folio">
        <span class="text-sm font-mono text-pc-muted px-2">{{ doc.folio }}</span>
      </PropertyRow>

      <PropertyRow icon="🧩" label="Tipo de cotización">
        <SelectPill
          :model-value="doc.quotationType"
          :options="TYPE_OPTIONS"
          @update:model-value="doc.quotationType = $event as QuotationType; onChanged()"
        />
      </PropertyRow>

      <PropertyRow icon="🚦" label="Estado">
        <SelectPill
          :model-value="doc.status"
          :options="STATUS_OPTIONS"
          @update:model-value="doc.status = $event as QuotationStatus; onChanged()"
        />
      </PropertyRow>

      <PropertyRow icon="👤" label="Cliente (opcional)">
        <div class="flex items-center gap-2 w-full">
          <div class="flex-1 min-w-0">
            <RelationPicker
              :model-value="doc.contactId"
              :options="contactOptions"
              placeholder="Sin cliente (reutilizable)"
              @update:model-value="doc.contactId = $event; onChanged()"
            />
          </div>
          <DocRefChip v-if="linkedContactRef" :doc-ref="linkedContactRef" />
        </div>
      </PropertyRow>

      <PropertyRow icon="📌" label="Plantilla">
        <div class="px-2">
          <PcCheckbox
            :model-value="doc.isTemplate"
            label="Destacar como plantilla / receta reutilizable"
            @update:model-value="doc.isTemplate = $event; onChanged()"
          />
        </div>
      </PropertyRow>

      <PropertyRow v-if="doc.quotationType === 'production'" icon="📦" label="Lote a producir">
        <div class="flex items-center gap-2">
          <div class="w-28">
            <QtyInput
              :model-value="doc.batchQtyScaled"
              @update:model-value="doc.batchQtyScaled = $event; onChanged()"
            />
          </div>
          <div class="w-32">
            <PcInlineInput
              :model-value="doc.batchUnitLabel"
              placeholder="pieza"
              @update:model-value="doc.batchUnitLabel = $event; onChanged()"
            />
          </div>
        </div>
      </PropertyRow>

      <PropertyRow v-if="publishedProductRef" icon="🛍️" label="Producto publicado">
        <DocRefChip :doc-ref="publishedProductRef" />
      </PropertyRow>

      <PropertyRow icon="📝" label="Descripción">
        <PcInlineInput
          :model-value="doc.description ?? ''"
          placeholder="Notas visibles o alcance..."
          @update:model-value="doc.description = $event; onChanged()"
        />
      </PropertyRow>
    </template>

    <!-- TIPO 1: PRODUCTOS -->
    <section v-if="doc.quotationType === 'product_sale'" class="flex flex-col gap-2">
      <h2 class="text-base font-semibold text-pc-text border-b border-pc-border pb-1.5">
        🛒 Productos a la venta
      </h2>
      <InlineTable
        :columns="[
          { key: 'desc', label: 'Producto' },
          { key: 'qty', label: 'Cant.', align: 'right', width: '88px' },
          { key: 'price', label: 'Precio s/IVA', align: 'right', width: '115px' },
          { key: 'tax', label: 'IVA %', align: 'right', width: '78px' },
          { key: 'disc', label: 'Desc %', align: 'right', width: '78px' },
          { key: 'sub', label: 'Subt. s/IVA', align: 'right', width: '105px' },
          { key: 'tot', label: 'Total c/IVA', align: 'right', width: '105px' },
        ]"
        :rows="doc.productLines"
        add-label="+ Agregar producto"
        @add="addProductLine"
        @remove="doc.productLines.splice($event, 1); onChanged()"
      >
        <template #row="{ row, index }">
          <td class="py-1 px-1.5 min-w-[200px]">
            <div class="flex items-center gap-1">
              <div class="w-36 shrink-0">
                <RelationPicker
                  :model-value="row.catalogItemId"
                  :options="productOptions"
                  placeholder="Elegir..."
                  @update:model-value="pickProductForLine(index, $event)"
                />
              </div>
              <PcInlineInput
                :model-value="row.description"
                size="sm"
                @update:model-value="row.description = $event; onChanged()"
              />
            </div>
          </td>
          <td class="py-1 px-1.5">
            <QtyInput
              :model-value="row.qtyScaled"
              size="sm"
              @update:model-value="row.qtyScaled = $event; onChanged()"
            />
          </td>
          <td class="py-1 px-1.5">
            <MoneyInput
              :model-value="row.unitPriceWithoutTaxScaled"
              size="sm"
              @update:model-value="row.unitPriceWithoutTaxScaled = $event; onChanged()"
            />
          </td>
          <td class="py-1 px-1.5">
            <PercentInput
              :model-value="row.taxRateBps"
              size="sm"
              @update:model-value="row.taxRateBps = $event; onChanged()"
            />
          </td>
          <td class="py-1 px-1.5">
            <PercentInput
              :model-value="row.discountBps"
              size="sm"
              @update:model-value="row.discountBps = $event; onChanged()"
            />
          </td>
          <td class="py-1 px-2 text-right text-xs text-pc-muted">
            <MoneyText :scaled="preview?.productLines[index]?.lineSubtotalWithoutTaxScaled ?? row.lineSubtotalWithoutTaxScaled" />
          </td>
          <td class="py-1 px-2 text-right text-xs font-medium">
            <MoneyText :scaled="preview?.productLines[index]?.lineTotalWithTaxScaled ?? row.lineTotalWithTaxScaled" />
          </td>
        </template>
      </InlineTable>
    </section>

    <!-- TIPO 2: MATERIALES -->
    <section v-if="doc.quotationType === 'production'" class="flex flex-col gap-2">
      <h2 class="text-base font-semibold text-pc-text border-b border-pc-border pb-1.5">
        🧵 Materiales (al costo puro + merma)
      </h2>
      <InlineTable
        :columns="[
          { key: 'mat', label: 'Material' },
          { key: 'qty', label: 'Cantidad', align: 'right', width: '140px' },
          { key: 'waste', label: 'Merma %', align: 'right', width: '82px' },
          { key: 'cost', label: 'Costo / u', align: 'right', width: '105px' },
          { key: 'total', label: 'Costo total', align: 'right', width: '105px' },
        ]"
        :rows="doc.materials"
        add-label="+ Agregar material"
        @add="addMaterialLine"
        @remove="doc.materials.splice($event, 1); onChanged()"
      >
        <template #row="{ row, index }">
          <td class="py-1 px-1.5 min-w-[200px]">
            <div class="flex items-center gap-1">
              <div class="w-40 shrink-0">
                <RelationPicker
                  :model-value="row.catalogItemId"
                  :options="materialOptions"
                  placeholder="Del catálogo..."
                  @update:model-value="pickMaterial(index, $event)"
                />
              </div>
              <PcInlineInput
                :model-value="row.nameSnapshot"
                size="sm"
                @update:model-value="row.nameSnapshot = $event; onChanged()"
              />
            </div>
          </td>
          <td class="py-1 px-1.5">
            <QtyInput
              :model-value="row.qtyUsedScaled"
              :unit-id="row.usageUnitId"
              :units="units"
              size="sm"
              @update:model-value="row.qtyUsedScaled = $event; onChanged()"
              @update:unit-id="changeMaterialUnit(index, $event)"
            />
          </td>
          <td class="py-1 px-1.5">
            <PercentInput
              :model-value="row.wasteBps"
              size="sm"
              @update:model-value="row.wasteBps = $event; onChanged()"
            />
          </td>
          <td class="py-1 px-1.5">
            <MoneyInput
              :model-value="row.unitCostInUsageUnitScaled"
              size="sm"
              @update:model-value="row.unitCostInUsageUnitScaled = $event; onChanged()"
            />
          </td>
          <td class="py-1 px-2 text-right text-xs font-medium">
            <MoneyText :scaled="preview?.materialLineCosts[index] ?? row.lineCostTotalScaled" />
          </td>
        </template>
      </InlineTable>
    </section>

    <!-- INSUMOS (Producción opcional / Servicio Refacciones) -->
    <section
      v-if="doc.quotationType === 'service' || showSuppliesOptional || doc.supplies.length > 0"
      class="flex flex-col gap-2"
    >
      <h2 class="text-base font-semibold text-pc-text border-b border-pc-border pb-1.5">
        {{ doc.quotationType === 'service' ? '🔩 Refacciones y materiales' : '📦 Insumos auxiliares' }}
      </h2>
      <InlineTable
        :columns="[
          { key: 'sup', label: 'Insumo' },
          { key: 'qty', label: 'Cantidad', align: 'right', width: '140px' },
          { key: 'cost', label: 'Costo / u', align: 'right', width: '110px' },
          { key: 'total', label: 'Costo total', align: 'right', width: '110px' },
        ]"
        :rows="doc.supplies"
        add-label="+ Agregar insumo"
        @add="addSupplyLine"
        @remove="doc.supplies.splice($event, 1); onChanged()"
      >
        <template #row="{ row, index }">
          <td class="py-1 px-1.5 min-w-[200px]">
            <div class="flex items-center gap-1">
              <div class="w-40 shrink-0">
                <RelationPicker
                  :model-value="row.catalogItemId"
                  :options="supplyOptions"
                  placeholder="Del catálogo..."
                  @update:model-value="pickSupply(index, $event)"
                />
              </div>
              <PcInlineInput
                :model-value="row.nameSnapshot"
                size="sm"
                @update:model-value="row.nameSnapshot = $event; onChanged()"
              />
            </div>
          </td>
          <td class="py-1 px-1.5">
            <QtyInput
              :model-value="row.qtyUsedScaled"
              :unit-id="row.usageUnitId"
              :units="units"
              size="sm"
              @update:model-value="row.qtyUsedScaled = $event; onChanged()"
              @update:unit-id="row.usageUnitId = $event; onChanged()"
            />
          </td>
          <td class="py-1 px-1.5">
            <MoneyInput
              :model-value="row.unitCostScaled"
              size="sm"
              @update:model-value="row.unitCostScaled = $event; onChanged()"
            />
          </td>
          <td class="py-1 px-2 text-right text-xs font-medium">
            <MoneyText :scaled="preview?.supplyLineCosts[index] ?? row.lineCostTotalScaled" />
          </td>
        </template>
      </InlineTable>
    </section>

    <!-- MANO DE OBRA / ACTIVIDADES (Producción y Servicio) -->
    <section
      v-if="doc.quotationType === 'production' || doc.quotationType === 'service'"
      class="flex flex-col gap-2"
    >
      <h2 class="text-base font-semibold text-pc-text border-b border-pc-border pb-1.5">
        {{ doc.quotationType === 'service' ? '🛠️ Actividades del servicio' : '🔧 Mano de obra y procesado' }}
      </h2>
      <InlineTable
        :columns="[
          { key: 'desc', label: 'Actividad' },
          { key: 'mode', label: 'Modo', width: '96px' },
          { key: 'time', label: 'Min / Cant.', align: 'right', width: '96px' },
          { key: 'rate', label: 'Tarifa', align: 'right', width: '110px' },
          { key: 'total', label: 'Costo total', align: 'right', width: '110px' },
        ]"
        :rows="doc.laborLines"
        add-label="+ Agregar actividad"
        @add="addLaborLine"
        @remove="doc.laborLines.splice($event, 1); onChanged()"
      >
        <template #row="{ row, index }">
          <td class="py-1 px-1.5 min-w-[200px]">
            <div class="flex items-center gap-1">
              <div class="w-36 shrink-0">
                <RelationPicker
                  :model-value="row.rateId"
                  :options="laborRateOptions"
                  placeholder="Tarifa..."
                  @update:model-value="pickLaborRate(index, $event)"
                />
              </div>
              <PcInlineInput
                :model-value="row.description"
                size="sm"
                @update:model-value="row.description = $event; onChanged()"
              />
            </div>
          </td>
          <td class="py-1 px-1.5">
            <select
              :value="row.billingMode"
              @change="row.billingMode = ($event.target as HTMLSelectElement).value as BillingMode; onChanged()"
              class="bg-pc-sidebar border border-pc-border rounded-[5px] text-xs px-1.5 py-1 outline-none cursor-pointer"
            >
              <option value="hourly">Por hora</option>
              <option value="fixed">Fijo</option>
            </select>
          </td>
          <td class="py-1 px-1.5">
            <input
              v-if="row.billingMode === 'hourly'"
              type="number"
              min="0"
              :value="row.durationMinutes"
              @input="row.durationMinutes = Number(($event.target as HTMLInputElement).value) || 0; onChanged()"
              class="w-full px-1.5 py-1 text-xs text-right tabular-nums bg-transparent rounded-[6px] outline-none hover:bg-pc-hover/70 focus:bg-pc-bg focus:ring-1 focus:ring-pc-accent"
            />
            <QtyInput
              v-else
              :model-value="row.qtyScaled"
              size="sm"
              @update:model-value="row.qtyScaled = $event; onChanged()"
            />
          </td>
          <td class="py-1 px-1.5">
            <MoneyInput
              :model-value="row.unitRateScaled"
              size="sm"
              @update:model-value="row.unitRateScaled = $event; onChanged()"
            />
          </td>
          <td class="py-1 px-2 text-right text-xs font-medium">
            <MoneyText :scaled="preview?.laborLineTotals[index] ?? row.lineTotalScaled" />
          </td>
        </template>
      </InlineTable>
    </section>

    <!-- MÁQUINAS Y ELECTRICIDAD -->
    <section
      v-if="doc.quotationType === 'production' || (doc.quotationType === 'service' && (showMachinesOptional || doc.machineLines.length > 0))"
      class="flex flex-col gap-2"
    >
      <h2 class="text-base font-semibold text-pc-text border-b border-pc-border pb-1.5">
        🖨️ Máquinas y consumo eléctrico
      </h2>
      <InlineTable
        :columns="[
          { key: 'mach', label: 'Máquina' },
          { key: 'min', label: 'Minutos', align: 'right', width: '82px' },
          { key: 'watts', label: 'Watts', align: 'right', width: '74px' },
          { key: 'kwh', label: '$/kWh', align: 'right', width: '92px' },
          { key: 'energy', label: 'Electricidad', align: 'right', width: '96px' },
          { key: 'wear', label: 'Desgaste', align: 'right', width: '92px' },
          { key: 'total', label: 'Total', align: 'right', width: '96px' },
        ]"
        :rows="doc.machineLines"
        add-label="+ Agregar máquina"
        @add="addMachineLine"
        @remove="doc.machineLines.splice($event, 1); onChanged()"
      >
        <template #row="{ row, index }">
          <td class="py-1 px-1.5 min-w-[180px]">
            <div class="flex items-center gap-1">
              <div class="w-36 shrink-0">
                <RelationPicker
                  :model-value="row.machineId"
                  :options="machineOptions"
                  placeholder="Equipo..."
                  @update:model-value="pickMachine(index, $event)"
                />
              </div>
              <PcInlineInput
                :model-value="row.machineNameSnapshot"
                size="sm"
                @update:model-value="row.machineNameSnapshot = $event; onChanged()"
              />
            </div>
          </td>
          <td class="py-1 px-1.5">
            <input
              type="number"
              min="0"
              :value="row.usageMinutes"
              @input="row.usageMinutes = Number(($event.target as HTMLInputElement).value) || 0; onChanged()"
              class="w-full px-1.5 py-1 text-xs text-right tabular-nums bg-transparent rounded-[6px] outline-none hover:bg-pc-hover/70 focus:bg-pc-bg focus:ring-1 focus:ring-pc-accent"
            />
          </td>
          <td class="py-1 px-1.5">
            <input
              type="number"
              min="0"
              :value="row.powerWattsSnapshot"
              @input="row.powerWattsSnapshot = Number(($event.target as HTMLInputElement).value) || 0; onChanged()"
              class="w-full px-1.5 py-1 text-xs text-right tabular-nums bg-transparent rounded-[6px] outline-none hover:bg-pc-hover/70 focus:bg-pc-bg focus:ring-1 focus:ring-pc-accent"
            />
          </td>
          <td class="py-1 px-1.5">
            <MoneyInput
              :model-value="row.kwhCostSnapshotScaled"
              size="sm"
              @update:model-value="row.kwhCostSnapshotScaled = $event; onChanged()"
            />
          </td>
          <td class="py-1 px-2 text-right text-xs text-pc-muted">
            <MoneyText :scaled="preview?.machineLines[index]?.energyCostScaled ?? row.energyCostScaled" />
          </td>
          <td class="py-1 px-2 text-right text-xs text-pc-muted">
            <MoneyText :scaled="preview?.machineLines[index]?.wearCostScaled ?? row.wearCostScaled" />
          </td>
          <td class="py-1 px-2 text-right text-xs font-medium">
            <MoneyText :scaled="preview?.machineLines[index]?.lineCostTotalScaled ?? row.lineCostTotalScaled" />
          </td>
        </template>
      </InlineTable>
    </section>

    <!-- POST-PROCESADO / SERVICIOS EXTERNOS -->
    <section
      v-if="doc.quotationType !== 'product_sale' && (showExternalOptional || doc.externalServices.length > 0)"
      class="flex flex-col gap-2"
    >
      <h2 class="text-base font-semibold text-pc-text border-b border-pc-border pb-1.5">
        🎨 Post-procesado y servicios externos
      </h2>
      <InlineTable
        :columns="[
          { key: 'desc', label: 'Servicio / Post-procesado' },
          { key: 'qty', label: 'Cant.', align: 'right', width: '90px' },
          { key: 'cost', label: 'Costo unit.', align: 'right', width: '110px' },
          { key: 'total', label: 'Costo total', align: 'right', width: '110px' },
        ]"
        :rows="doc.externalServices"
        add-label="+ Agregar servicio externo"
        @add="addExternalLine"
        @remove="doc.externalServices.splice($event, 1); onChanged()"
      >
        <template #row="{ row, index }">
          <td class="py-1 px-1.5 min-w-[200px]">
            <div class="flex items-center gap-1">
              <div class="w-36 shrink-0">
                <RelationPicker
                  :model-value="row.rateId"
                  :options="laborRateOptions"
                  placeholder="Tarifa..."
                  @update:model-value="pickExternalRate(index, $event)"
                />
              </div>
              <PcInlineInput
                :model-value="row.description"
                size="sm"
                @update:model-value="row.description = $event; onChanged()"
              />
            </div>
          </td>
          <td class="py-1 px-1.5">
            <QtyInput
              :model-value="row.qtyScaled"
              size="sm"
              @update:model-value="row.qtyScaled = $event; onChanged()"
            />
          </td>
          <td class="py-1 px-1.5">
            <MoneyInput
              :model-value="row.unitCostScaled"
              size="sm"
              @update:model-value="row.unitCostScaled = $event; onChanged()"
            />
          </td>
          <td class="py-1 px-2 text-right text-xs font-medium">
            <MoneyText :scaled="preview?.externalServiceCosts[index] ?? row.lineCostTotalScaled" />
          </td>
        </template>
      </InlineTable>
    </section>

    <!-- + Agregar bloque opcional -->
    <div
      v-if="doc.quotationType !== 'product_sale'"
      class="flex flex-wrap items-center gap-2 -mt-2"
    >
      <span class="text-xs text-pc-faint">+ Agregar bloque:</span>
      <PcButton
        v-if="doc.quotationType === 'production' && !showSuppliesOptional && doc.supplies.length === 0"
        size="sm"
        variant="ghost"
        @click="addSupplyLine"
      >
        📦 Insumos auxiliares
      </PcButton>
      <PcButton
        v-if="doc.quotationType === 'service' && !showMachinesOptional && doc.machineLines.length === 0"
        size="sm"
        variant="ghost"
        @click="addMachineLine"
      >
        🖨️ Máquinas
      </PcButton>
      <PcButton
        v-if="!showExternalOptional && doc.externalServices.length === 0"
        size="sm"
        variant="ghost"
        @click="addExternalLine"
      >
        🎨 Post-procesado / Externo
      </PcButton>
    </div>

    <!-- DESGLOSE CLIENTE (SIN / CON IVA + REDONDEO) -->
    <TotalsBreakdownCard
      :subtotal-without-tax-scaled="totals.subtotalWithoutTaxScaled"
      :tax-total-scaled="totals.taxTotalScaled"
      :tax-rate-bps="doc.taxRateBps"
      :total-with-tax-scaled="totals.totalWithTaxScaled"
      :rounding-adjustment-scaled="totals.roundingAdjustmentScaled"
      :unit-price-without-tax-scaled="totals.unitPriceWithoutTaxScaled"
      :unit-price-with-tax-scaled="totals.unitPriceWithTaxScaled"
      :batch-qty-scaled="doc.batchQtyScaled"
      :batch-unit-label="doc.batchUnitLabel"
      :rounding-mode="doc.roundingMode"
      :rounding-step-scaled="doc.roundingStepScaled"
      :rounding-target="doc.roundingTarget"
      :show-unit-targets="doc.quotationType === 'production'"
      @update:rounding-mode="doc.roundingMode = $event; onChanged()"
      @update:rounding-step-scaled="doc.roundingStepScaled = $event; onChanged()"
      @update:rounding-target="doc.roundingTarget = $event; onChanged()"
    />

    <!-- PANEL INTERNO (OCULTO AL CLIENTE) -->
    <InternalPanel
      :direct-cost-total-scaled="totals.directCostTotalScaled"
      :breakdown-items="breakdownItems"
      :profit-margin-bps="doc.profitMarginBps"
      :effective-margin-bps="totals.effectiveMarginBps"
      :profit-amount-scaled="totals.profitAmountScaled"
      :editable-margin="doc.quotationType !== 'product_sale'"
      :tax-rate-bps="doc.taxRateBps"
      @update:profit-margin-bps="doc.profitMarginBps = $event; onChanged()"
      @update:tax-rate-bps="doc.taxRateBps = $event; onChanged()"
    />

    <!-- TRANSACCIONES (VENTAS GENERADAS DESDE ESTA COTIZACIÓN) -->
    <section class="flex flex-col gap-2">
      <div class="flex items-center justify-between border-b border-pc-border pb-1.5">
        <h2 class="text-base font-semibold text-pc-text">
          🧾 Transacciones y Ventas generadas
        </h2>
        <PcButton variant="ink" size="sm" @click="openSaleModal">
          + Registrar venta
        </PcButton>
      </div>

      <div v-if="doc.sales.length === 0" class="text-xs text-pc-faint py-2">
        Esta cotización aún no se ha vendido. Puedes usarla para generar múltiples ventas en cualquier momento.
      </div>
      <div v-else class="flex flex-wrap gap-2 py-1">
        <DocRefChip
          v-for="s in doc.sales"
          :key="s.id"
          :doc-ref="s"
          :show-subtitle="true"
        />
      </div>
    </section>

    <!-- MODAL REGISTRAR VENTA -->
    <Teleport to="body">
      <div
        v-if="saleModalOpen"
        class="fixed inset-0 z-50 bg-black/25 flex items-center justify-center px-4"
        @click.self="saleModalOpen = false"
      >
        <div class="w-full max-w-[420px] bg-pc-bg border border-pc-border rounded-[10px] shadow-xl p-5 flex flex-col gap-4">
          <div class="flex items-center justify-between">
            <h3 class="text-base font-semibold text-pc-text">🧾 Registrar nueva venta</h3>
            <button
              type="button"
              @click="saleModalOpen = false"
              class="text-pc-muted hover:text-pc-text cursor-pointer"
            >
              ✕
            </button>
          </div>

          <div class="flex flex-col gap-3">
            <div>
              <label class="block text-xs text-pc-muted mb-1">
                Cantidad ({{ doc.quotationType === 'production' ? doc.batchUnitLabel : 'unidades' }})
              </label>
              <div class="border border-pc-border rounded-[6px] px-1">
                <QtyInput :model-value="saleQtyScaled" @update:model-value="saleQtyScaled = $event" />
              </div>
            </div>

            <div>
              <label class="block text-xs text-pc-muted mb-1">Cliente (opcional)</label>
              <div class="border border-pc-border rounded-[6px]">
                <RelationPicker
                  :model-value="saleContactId"
                  :options="contactOptions"
                  placeholder="Público en general"
                  @update:model-value="saleContactId = $event"
                />
              </div>
            </div>
          </div>

          <div class="flex justify-end gap-2 pt-2">
            <PcButton variant="ghost" @click="saleModalOpen = false">Cancelar</PcButton>
            <PcButton variant="ink" :disabled="creatingSale" @click="confirmCreateSale">
              {{ creatingSale ? "Creando nota..." : "Crear Nota de Venta" }}
            </PcButton>
          </div>
        </div>
      </div>
    </Teleport>
  </DocumentPageTemplate>
</template>

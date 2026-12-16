<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import { useRoute, useRouter } from "vue-router";
import {
  api,
  formatDateShort,
  formatMoney,
  formatPercent,
  formatQty,
  type BillingMode,
  type CalcResult,
  type CatalogItemDto,
  type CategoryDto,
  type ContactDto,
  type DocumentFileDto,
  type DocumentMode,
  type DocumentSpecialAction,
  type LaborRateDto,
  type MachineDto,
  type PrintAudience,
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
  ImageAttachmentField,
  InlineTable,
  InternalPanel,
  MoneyInput,
  MoneyText,
  PcBadge,
  PcButton,
  PcCheckbox,
  PcInlineInput,
  PcRichTextEditor,
  PercentInput,
  ProjectFilesTree,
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

const isNew = computed(() => route.name === "quotation-new" || !route.params.id);
const mode = ref<DocumentMode>("view");
const printAudience = ref<PrintAudience>("client");
const saving = ref(false);

const doc = ref<QuotationDoc | null>(null);
const preview = ref<CalcResult | null>(null);
const loading = ref(true);

const contacts = ref<ContactDto[]>([]);
const categories = ref<CategoryDto[]>([]);
const catalogItems = ref<CatalogItemDto[]>([]);
const machines = ref<MachineDto[]>([]);
const rates = ref<LaborRateDto[]>([]);
const units = ref<UnitDto[]>([]);
const settings = ref<WorkspaceSettingsDto | null>(null);

const creatingCategory = ref(false);
const newCategoryName = ref("");
const categoryBusy = ref(false);

const projectFiles = ref<DocumentFileDto[]>([]);
const fileInputEl = ref<HTMLInputElement | null>(null);
const folderInputEl = ref<HTMLInputElement | null>(null);
const uploadProgress = ref<{ done: number; total: number; currentName: string } | null>(null);
const fileError = ref<string | null>(null);
const isDraggingFiles = ref(false);
const syncCloudActive = ref(false);

type CostSectionId = "materials" | "supplies" | "labor" | "machines" | "external";
const activeCostSection = ref<CostSectionId>("materials");

const showSuppliesOptional = ref(false);
const showMachinesOptional = ref(false);
const showExternalOptional = ref(false);

// Register Sale Modal (special method)
const saleModalOpen = ref(false);
const saleQtyScaled = ref(10000);
const saleContactId = ref<string | null>(null);
const creatingSale = ref(false);

const isEdit = computed(() => mode.value === "edit");
const showCostDetails = computed(
  () => isEdit.value || printAudience.value === "internal",
);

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

const TYPE_ICON: Record<QuotationType, string> = {
  product_sale: "🛒",
  production: "🏭",
  service: "🛠️",
};

const contactOptions = computed<RelationOption[]>(() =>
  contacts.value.map((c) => ({
    id: c.id,
    icon: c.icon,
    title: c.displayName,
    subtitle: c.phone,
  })),
);

const categoryOptions = computed<RelationOption[]>(() =>
  categories.value.map((c) => ({
    id: c.id,
    icon: "🏷️",
    title: c.name,
  })),
);

const pendingUploadCount = computed(
  () => projectFiles.value.filter((f) => f.transferStatus === "pending_upload").length,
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

const specialActions = computed<DocumentSpecialAction[]>(() => {
  if (!doc.value || isNew.value) return [];
  const list: DocumentSpecialAction[] = [
    {
      id: "register-sale",
      label: "Registrar venta",
      icon: "🧾",
      onSelect: () => openSaleModal(),
    },
  ];
  if (doc.value.quotationType === "production") {
    list.push({
      id: "publish-product",
      label: "Publicar como producto",
      icon: "🛍️",
      onSelect: async () => {
        if (!doc.value) return;
        const updated = await api.quotations.publishAsProduct(doc.value.id);
        doc.value = updated;
        catalogItems.value = await api.catalog.listItems();
        refreshSidebar();
      },
    });
  }
  return list;
});

function createBlankDoc(
  qType: QuotationType,
  contactId: string | null,
  st: WorkspaceSettingsDto,
): QuotationDoc {
  const now = Date.now();
  return {
    id: "",
    folio: "Sin folio (nuevo)",
    quotationType: qType,
    icon: TYPE_ICON[qType] ?? "📄",
    title: "",
    description: null,
    categoryId: null,
    categoryName: null,
    contactId,
    contactName: null,
    isTemplate: false,
    publishedCatalogItemId: null,
    publishedProductName: null,
    status: "draft",
    batchQtyScaled: 10000,
    batchUnitLabel: "pieza",
    productsSubtotalScaled: 0,
    materialsCostScaled: 0,
    suppliesCostScaled: 0,
    laborCostScaled: 0,
    machineEnergyCostScaled: 0,
    machineWearCostScaled: 0,
    externalServicesCostScaled: 0,
    directCostTotalScaled: 0,
    profitMarginBps: st.defaultProfitMarginBps,
    profitAmountScaled: 0,
    effectiveMarginBps: st.defaultProfitMarginBps,
    subtotalBeforeDiscScaled: 0,
    discountTotalScaled: 0,
    taxRateBps: st.defaultTaxRateBps,
    roundingMode: st.defaultRoundingMode,
    roundingStepScaled: st.defaultRoundingStepScaled,
    roundingTarget: st.defaultRoundingTarget,
    calculatedTotalWithTaxScaled: 0,
    roundingAdjustmentScaled: 0,
    subtotalWithoutTaxScaled: 0,
    taxTotalScaled: 0,
    totalWithTaxScaled: 0,
    unitCostScaled: 0,
    unitPriceWithoutTaxScaled: 0,
    unitPriceWithTaxScaled: 0,
    validUntil: null,
    termsAndNotes: null,
    internalNotes: null,
    imagePath: null,
    version: 1,
    createdAt: now,
    updatedAt: now,
    productLines: [],
    materials: [],
    supplies: [],
    laborLines: [],
    machineLines: [],
    externalServices: [],
    sales: [],
  };
}

function buildDraft(d: QuotationDoc, overrideId?: string): QuotationDraft {
  return {
    id: overrideId ?? d.id,
    quotationType: d.quotationType,
    icon: d.icon,
    title: d.title.trim() || "Sin título",
    description: d.description ?? null,
    categoryId: d.categoryId ?? null,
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
    imagePath: d.imagePath ?? null,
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

function syncPageMeta() {
  if (!doc.value) return;
  const d = doc.value;
  setPageMeta({
    breadcrumbs: [
      { icon: "📄", label: "Cotizaciones", to: "/cotizaciones" },
      {
        icon: d.icon,
        label: isNew.value
          ? d.title.trim() || "Nueva cotización"
          : `${d.folio} · ${d.title}`,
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
              await api.quotations.delete(d.id);
              refreshSidebar();
              await router.push("/cotizaciones");
            },
          },
        ],
  });
}

async function loadFromRoute() {
  loading.value = true;
  fileError.value = null;
  const [ct, cats, items, mach, rt, un, st, syncCfg] = await Promise.all([
    api.contacts.list(),
    api.quotations.listCategories(),
    api.catalog.listItems(),
    api.catalog.listMachines(),
    api.catalog.listRates(),
    api.settings.listUnits(),
    api.settings.get(),
    api.sync.getConfig().catch(() => null),
  ]);
  contacts.value = ct;
  categories.value = cats;
  catalogItems.value = items;
  machines.value = mach;
  rates.value = rt;
  units.value = un;
  settings.value = st;
  syncCloudActive.value = syncCfg?.syncMode === "hybrid_cloud";

  let loaded: QuotationDoc;

  if (isNew.value) {
    mode.value = "edit";
    const fromId =
      typeof route.query.from === "string" && route.query.from
        ? route.query.from
        : null;
    if (fromId) {
      const src = await api.quotations.get(fromId);
      loaded = {
        ...src,
        id: "",
        folio: "Sin folio (copia sin guardar)",
        title: `${src.title} (copia)`,
        status: "draft",
        publishedCatalogItemId: null,
        publishedProductName: null,
        sales: [],
        productLines: src.productLines.map((l) => ({ ...l, id: "" })),
        materials: src.materials.map((m) => ({ ...m, id: "" })),
        supplies: src.supplies.map((s) => ({ ...s, id: "" })),
        laborLines: src.laborLines.map((l) => ({ ...l, id: "" })),
        machineLines: src.machineLines.map((m) => ({ ...m, id: "" })),
        externalServices: src.externalServices.map((e) => ({ ...e, id: "" })),
      };
    } else {
      const rawType = route.query.type;
      const qType: QuotationType =
        rawType === "product_sale" || rawType === "production" || rawType === "service"
          ? rawType
          : "production";
      const contactId =
        typeof route.query.contactId === "string" && route.query.contactId
          ? route.query.contactId
          : null;
      loaded = createBlankDoc(qType, contactId, st);
    }
  } else {
    loaded = await api.quotations.get(String(route.params.id));
    mode.value = route.query.mode === "edit" ? "edit" : "view";
  }

  doc.value = loaded;
  if (!isNew.value && loaded.id) {
    projectFiles.value = await api.files.list({
      moduleCode: "quotations",
      documentId: loaded.id,
    });
  } else {
    projectFiles.value = [];
  }
  showSuppliesOptional.value = loaded.supplies.length > 0;
  showMachinesOptional.value = loaded.machineLines.length > 0;
  showExternalOptional.value = loaded.externalServices.length > 0;
  activeCostSection.value = loaded.quotationType === "service" ? "labor" : "materials";

  preview.value = await api.quotations.calc(buildDraft(loaded));
  loading.value = false;
  syncPageMeta();
}

async function saveSectionSilently() {
  if (!doc.value || isNew.value || saving.value) return;
  saving.value = true;
  setSaveStatus("saving");
  try {
    const saved = await api.quotations.save(buildDraft(doc.value));
    doc.value = saved;
    preview.value = await api.quotations.calc(buildDraft(saved));
    refreshSidebar();
    setSaveStatus("saved");
    syncPageMeta();
  } catch (e) {
    console.error("Error guardando sección:", e);
    setSaveStatus("idle");
  } finally {
    saving.value = false;
  }
}

async function selectCostSection(section: CostSectionId) {
  if (activeCostSection.value === section) return;
  if (isEdit.value && doc.value) {
    await recalculate();
    if (!isNew.value) {
      await saveSectionSilently();
    }
  }
  activeCostSection.value = section;
}

function lineCountLabel(n: number) {
  return n === 1 ? "1 línea" : `${n} líneas`;
}

async function recalculate() {
  if (!doc.value || loading.value) return;
  preview.value = await api.quotations.calc(buildDraft(doc.value));
}

async function handleSave() {
  if (!doc.value || saving.value) return;
  saving.value = true;
  setSaveStatus("saving");
  try {
    if (isNew.value) {
      const created = await api.quotations.create(
        doc.value.quotationType,
        doc.value.contactId ?? null,
      );
      const saved = await api.quotations.save(buildDraft(doc.value, created.id));
      doc.value = saved;
      preview.value = await api.quotations.calc(buildDraft(saved));
      refreshSidebar();
      setSaveStatus("saved");
      mode.value = "view";
      await router.replace({
        path: `/cotizaciones/${saved.id}`,
        query: { mode: "view" },
      });
    } else {
      const saved = await api.quotations.save(buildDraft(doc.value));
      doc.value = saved;
      preview.value = await api.quotations.calc(buildDraft(saved));
      refreshSidebar();
      setSaveStatus("saved");
      mode.value = "view";
      if (route.query.mode === "edit") {
        await router.replace({
          path: `/cotizaciones/${saved.id}`,
          query: { mode: "view" },
        });
      }
      syncPageMeta();
    }
  } finally {
    saving.value = false;
  }
}

async function handleCancel() {
  if (isNew.value) {
    await router.push("/cotizaciones");
    return;
  }
  mode.value = "view";
  if (route.query.mode === "edit" && doc.value) {
    await router.replace({
      path: `/cotizaciones/${doc.value.id}`,
      query: { mode: "view" },
    });
  }
  await loadFromRoute();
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

function pillLabel(options: PillOption[], val: string) {
  return options.find((o) => o.value === val)?.label ?? val;
}
function pillTone(options: PillOption[], val: string) {
  return options.find((o) => o.value === val)?.tone ?? "neutral";
}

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
  recalculate();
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
  recalculate();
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
  recalculate();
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
  recalculate();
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
  recalculate();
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
  activeCostSection.value = "supplies";
  recalculate();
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
  recalculate();
}

function addLaborLine() {
  if (!doc.value) return;
  doc.value.laborLines.push({
    id: "",
    lineOrder: doc.value.laborLines.length + 1,
    rateId: null,
    description:
      doc.value.quotationType === "service"
        ? "Actividad de servicio"
        : "Mano de obra",
    billingMode: "hourly",
    durationMinutes: 30,
    qtyScaled: 10000,
    unitRateScaled: 1000000,
    lineTotalScaled: 0,
  });
  recalculate();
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
  recalculate();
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
  activeCostSection.value = "machines";
  recalculate();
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
  recalculate();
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
  activeCostSection.value = "external";
  recalculate();
}

function pickExternalRate(idx: number, rateId: string | null) {
  if (!doc.value || !rateId) return;
  const row = doc.value.externalServices[idx];
  const r = rates.value.find((x) => x.id === rateId);
  if (!row || !r) return;
  row.rateId = r.id;
  row.description = r.name;
  row.unitCostScaled = r.rateCostScaled;
  recalculate();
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
    const sale = await api.sales.createFromQuotation(
      doc.value.id,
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

function pickCategory(catId: string | null) {
  if (!doc.value) return;
  doc.value.categoryId = catId;
  doc.value.categoryName = catId
    ? (categories.value.find((c) => c.id === catId)?.name ?? null)
    : null;
}

async function handleQuickCreateCategory() {
  const name = newCategoryName.value.trim();
  if (!name || categoryBusy.value || !doc.value) return;
  categoryBusy.value = true;
  try {
    const created = await api.quotations.createCategory(name, "quotation");
    if (!categories.value.some((c) => c.id === created.id)) {
      categories.value.push(created);
      categories.value.sort((a, b) => a.name.localeCompare(b.name));
    }
    doc.value.categoryId = created.id;
    doc.value.categoryName = created.name;
    newCategoryName.value = "";
    creatingCategory.value = false;
  } finally {
    categoryBusy.value = false;
  }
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

async function reloadProjectFiles() {
  if (!doc.value?.id) return;
  projectFiles.value = await api.files.list({
    moduleCode: "quotations",
    documentId: doc.value.id,
  });
}

async function attachFileEntries(entries: { file: File; relativeFolder: string }[]) {
  if (!doc.value?.id || entries.length === 0) return;
  fileError.value = null;
  uploadProgress.value = { done: 0, total: entries.length, currentName: entries[0].file.name };
  try {
    for (let i = 0; i < entries.length; i++) {
      const { file, relativeFolder } = entries[i];
      uploadProgress.value = { done: i, total: entries.length, currentName: file.name };
      const bytesBase64 = await fileToBase64(file);
      const saved = await api.files.save({
        moduleCode: "quotations",
        documentId: doc.value.id,
        relativeFolder,
        fileName: file.name,
        mimeType: file.type || null,
        bytesBase64,
      });
      if (syncCloudActive.value) {
        try {
          await api.files.upload(saved.id);
        } catch {
          // Si falla la nube queda marcado pending_upload para el siguiente ciclo de sync
        }
      }
      uploadProgress.value = { done: i + 1, total: entries.length, currentName: file.name };
    }
    await reloadProjectFiles();
  } catch (e) {
    fileError.value = String(e);
  } finally {
    uploadProgress.value = null;
  }
}

async function onFilesSelected(event: Event) {
  const input = event.target as HTMLInputElement;
  const list = Array.from(input.files ?? []);
  input.value = "";
  if (list.length === 0) return;
  await attachFileEntries(list.map((file) => ({ file, relativeFolder: "" })));
}

async function onFolderSelected(event: Event) {
  const input = event.target as HTMLInputElement;
  const list = Array.from(input.files ?? []);
  input.value = "";
  if (list.length === 0) return;
  const entries = list.map((file) => {
    const rel = (file as File & { webkitRelativePath?: string }).webkitRelativePath || "";
    const parts = rel.split("/").filter(Boolean);
    const relativeFolder = parts.length > 1 ? parts.slice(0, -1).join("/") : "";
    return { file, relativeFolder };
  });
  await attachFileEntries(entries);
}

interface DropEntryLike {
  isFile: boolean;
  isDirectory: boolean;
  name: string;
  file?: (cb: (f: File) => void, err?: (e: unknown) => void) => void;
  createReader?: () => {
    readEntries: (cb: (entries: DropEntryLike[]) => void, err?: (e: unknown) => void) => void;
  };
}

async function readDropEntryRecursive(
  entry: DropEntryLike,
  parentFolder: string,
): Promise<{ file: File; relativeFolder: string }[]> {
  if (entry.isFile && entry.file) {
    const f = await new Promise<File>((resolve, reject) =>
      entry.file!(resolve, reject),
    );
    return [{ file: f, relativeFolder: parentFolder }];
  }
  if (entry.isDirectory && entry.createReader) {
    const nextFolder = parentFolder ? `${parentFolder}/${entry.name}` : entry.name;
    const reader = entry.createReader();
    const allChildren: DropEntryLike[] = [];
    // readEntries puede devolver lotes de hasta 100 entradas
    while (true) {
      const batch = await new Promise<DropEntryLike[]>((resolve, reject) =>
        reader.readEntries(resolve, reject),
      );
      if (batch.length === 0) break;
      allChildren.push(...batch);
    }
    const collected: { file: File; relativeFolder: string }[] = [];
    for (const child of allChildren) {
      const sub = await readDropEntryRecursive(child, nextFolder);
      collected.push(...sub);
    }
    return collected;
  }
  return [];
}

async function onDropFiles(event: DragEvent) {
  isDraggingFiles.value = false;
  if (!doc.value?.id) return;
  const items = Array.from(event.dataTransfer?.items ?? []);
  const webkitEntries = items
    .map((it) => {
      const raw = (
        it as DataTransferItem & { webkitGetAsEntry?: () => unknown }
      ).webkitGetAsEntry?.();
      return (raw ?? null) as DropEntryLike | null;
    })
    .filter((x): x is DropEntryLike => x !== null);

  if (webkitEntries.length > 0) {
    const collected: { file: File; relativeFolder: string }[] = [];
    for (const entry of webkitEntries) {
      const itemsFromEntry = await readDropEntryRecursive(entry, "");
      collected.push(...itemsFromEntry);
    }
    if (collected.length > 0) {
      await attachFileEntries(collected);
      return;
    }
  }

  const files = Array.from(event.dataTransfer?.files ?? []);
  if (files.length > 0) {
    await attachFileEntries(files.map((file) => ({ file, relativeFolder: "" })));
  }
}

async function handleUploadSingleFile(id: string) {
  fileError.value = null;
  try {
    await api.files.upload(id);
    await reloadProjectFiles();
  } catch (e) {
    fileError.value = String(e);
  }
}

async function handleUploadPendingFiles() {
  const pending = projectFiles.value.filter((f) => f.transferStatus === "pending_upload");
  if (pending.length === 0) return;
  fileError.value = null;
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
    await reloadProjectFiles();
  } catch (e) {
    fileError.value = String(e);
  } finally {
    uploadProgress.value = null;
  }
}

async function handleDownloadFile(id: string) {
  fileError.value = null;
  try {
    await api.files.download(id);
    await reloadProjectFiles();
  } catch (e) {
    fileError.value = String(e);
  }
}

async function handleOpenFile(id: string) {
  fileError.value = null;
  try {
    await api.files.open(id);
  } catch (e) {
    fileError.value = String(e);
  }
}

async function handleOpenLocalFolder() {
  if (!doc.value?.id) return;
  fileError.value = null;
  try {
    await api.files.openFolder("quotations", doc.value.id);
  } catch (e) {
    fileError.value = String(e);
  }
}

async function handleDeleteFile(id: string) {
  fileError.value = null;
  try {
    await api.files.delete(id);
    await reloadProjectFiles();
  } catch (e) {
    fileError.value = String(e);
  }
}

onMounted(() => loadFromRoute());
watch(
  () => [
    route.name,
    route.params.id,
    route.query.mode,
    route.query.from,
    route.query.type,
    route.query.contactId,
  ],
  () => loadFromRoute(),
);
</script>

<template>
  <div v-if="loading || !doc" class="p-10 text-sm text-pc-muted">
    Cargando cotización...
  </div>

  <DocumentPageTemplate
    v-else
    v-model:mode="mode"
    v-model:print-audience="printAudience"
    :is-new="isNew"
    :icon="doc.icon"
    :title="doc.title"
    :subtitle="
      isNew
        ? 'Borrador en memoria · Aún no guardado en base de datos'
        : `Folio ${doc.folio} · Actualizado ${formatDateShort(doc.updatedAt)}`
    "
    :supports-client-print="true"
    :saving="saving"
    :special-actions="specialActions"
    :doc-ref="
      isNew
        ? undefined
        : {
            module: 'quotations',
            kind: doc.quotationType,
            id: doc.id,
            icon: doc.icon,
            title: doc.title,
            subtitle: doc.folio,
            updatedAt: doc.updatedAt,
          }
    "
    @update:icon="doc.icon = $event"
    @update:title="doc.title = $event"
    @save="handleSave"
    @cancel="handleCancel"
  >
    <template #properties>
      <PropertyRow icon="🔢" label="Folio">
        <span class="text-sm font-mono text-pc-muted px-2">{{ doc.folio }}</span>
      </PropertyRow>

      <PropertyRow icon="🧩" label="Tipo de cotización">
        <SelectPill
          v-if="isEdit"
          :model-value="doc.quotationType"
          :options="TYPE_OPTIONS"
          @update:model-value="
            doc.quotationType = $event as QuotationType;
            activeCostSection = doc.quotationType === 'service' ? 'labor' : 'materials';
            recalculate();
          "
        />
        <div v-else class="px-2">
          <PcBadge :tone="pillTone(TYPE_OPTIONS, doc.quotationType)">
            {{ pillLabel(TYPE_OPTIONS, doc.quotationType) }}
          </PcBadge>
        </div>
      </PropertyRow>

      <PropertyRow icon="🏷️" label="Categoría">
        <div v-if="isEdit" class="flex flex-wrap items-center gap-2 w-full">
          <div class="flex-1 min-w-[180px]">
            <RelationPicker
              :model-value="doc.categoryId ?? null"
              :options="categoryOptions"
              placeholder="Sin categoría..."
              @update:model-value="pickCategory($event)"
            />
          </div>
          <form
            v-if="creatingCategory"
            @submit.prevent="handleQuickCreateCategory"
            class="flex items-center gap-1"
          >
            <input
              v-model="newCategoryName"
              type="text"
              placeholder="Nombre..."
              autofocus
              class="w-32 px-2 py-1 text-xs bg-pc-bg border border-pc-accent-strong rounded-md text-pc-text outline-none"
            />
            <PcButton size="sm" variant="ink" type="submit" :disabled="categoryBusy">
              Crear
            </PcButton>
            <PcButton
              size="sm"
              variant="ghost"
              type="button"
              @click="creatingCategory = false; newCategoryName = ''"
            >
              ×
            </PcButton>
          </form>
          <PcButton
            v-else
            size="sm"
            variant="ghost"
            @click="creatingCategory = true"
          >
            + Nueva
          </PcButton>
        </div>
        <div v-else class="px-2">
          <PcBadge v-if="doc.categoryName" tone="blue">{{ doc.categoryName }}</PcBadge>
          <span v-else class="text-sm text-pc-muted">Sin categoría</span>
        </div>
      </PropertyRow>

      <PropertyRow icon="🚦" label="Estado">
        <SelectPill
          v-if="isEdit"
          :model-value="doc.status"
          :options="STATUS_OPTIONS"
          @update:model-value="doc.status = $event as QuotationStatus"
        />
        <div v-else class="px-2">
          <PcBadge :tone="pillTone(STATUS_OPTIONS, doc.status)">
            {{ pillLabel(STATUS_OPTIONS, doc.status) }}
          </PcBadge>
        </div>
      </PropertyRow>

      <PropertyRow icon="👤" label="Cliente">
        <div v-if="isEdit" class="flex items-center gap-2 w-full">
          <div class="flex-1 min-w-0">
            <RelationPicker
              :model-value="doc.contactId"
              :options="contactOptions"
              placeholder="Sin cliente (reutilizable)"
              @update:model-value="doc.contactId = $event"
            />
          </div>
          <DocRefChip v-if="linkedContactRef" :doc-ref="linkedContactRef" />
        </div>
        <div v-else class="px-2 text-sm text-pc-text">
          <DocRefChip v-if="linkedContactRef" :doc-ref="linkedContactRef" />
          <span v-else class="text-pc-muted">Público en general / Reutilizable</span>
        </div>
      </PropertyRow>

      <PropertyRow v-if="showCostDetails" icon="📌" label="Plantilla">
        <div class="px-2">
          <PcCheckbox
            v-if="isEdit"
            :model-value="doc.isTemplate"
            label="Destacar como plantilla / receta reutilizable"
            @update:model-value="doc.isTemplate = $event"
          />
          <span v-else class="text-sm text-pc-muted">
            {{ doc.isTemplate ? "Sí · Plantilla reutilizable" : "No" }}
          </span>
        </div>
      </PropertyRow>

      <PropertyRow v-if="doc.quotationType === 'production'" icon="📦" label="Lote a producir">
        <div v-if="isEdit" class="flex items-center gap-2">
          <div class="w-28">
            <QtyInput
              :model-value="doc.batchQtyScaled"
              @update:model-value="doc.batchQtyScaled = $event; recalculate()"
            />
          </div>
          <div class="w-32">
            <PcInlineInput
              :model-value="doc.batchUnitLabel"
              placeholder="pieza"
              @update:model-value="doc.batchUnitLabel = $event"
            />
          </div>
        </div>
        <span v-else class="px-2 text-sm text-pc-text tabular-nums">
          {{ formatQty(doc.batchQtyScaled) }} {{ doc.batchUnitLabel }}
        </span>
      </PropertyRow>

      <PropertyRow v-if="publishedProductRef && showCostDetails" icon="🛍️" label="Producto publicado">
        <DocRefChip :doc-ref="publishedProductRef" />
      </PropertyRow>

      <PropertyRow icon="📝" label="Descripción">
        <PcRichTextEditor
          variant="compact"
          :model-value="doc.description"
          :readonly="!isEdit"
          label="Descripción de la cotización"
          placeholder="Notas visibles o alcance..."
          @update:model-value="doc.description = $event"
        />
      </PropertyRow>

      <PropertyRow v-if="isEdit || doc.imagePath" icon="🖼️" label="Imagen">
        <ImageAttachmentField
          :model-value="doc.imagePath"
          :readonly="!isEdit"
          @update:model-value="doc.imagePath = $event"
        />
      </PropertyRow>
    </template>

    <!-- TIPO 1: PRODUCTOS (visible al cliente y en edición) -->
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
        :readonly="!isEdit"
        add-label="+ Agregar producto"
        @add="addProductLine"
        @remove="doc.productLines.splice($event, 1); recalculate()"
      >
        <template #row="{ row, index }">
          <td class="py-1.5 px-1.5 min-w-[200px]">
            <div v-if="isEdit" class="flex items-center gap-1">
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
                @update:model-value="row.description = $event"
              />
            </div>
            <span v-else class="px-1 font-medium text-pc-text">{{ row.description }}</span>
          </td>
          <td class="py-1.5 px-1.5 text-right tabular-nums">
            <QtyInput
              v-if="isEdit"
              :model-value="row.qtyScaled"
              size="sm"
              @update:model-value="row.qtyScaled = $event; recalculate()"
            />
            <span v-else class="px-1 text-xs">{{ formatQty(row.qtyScaled) }}</span>
          </td>
          <td class="py-1.5 px-1.5 text-right">
            <MoneyInput
              v-if="isEdit"
              :model-value="row.unitPriceWithoutTaxScaled"
              size="sm"
              @update:model-value="row.unitPriceWithoutTaxScaled = $event; recalculate()"
            />
            <MoneyText v-else :scaled="row.unitPriceWithoutTaxScaled" class="text-xs" />
          </td>
          <td class="py-1.5 px-1.5 text-right">
            <PercentInput
              v-if="isEdit"
              :model-value="row.taxRateBps"
              size="sm"
              @update:model-value="row.taxRateBps = $event; recalculate()"
            />
            <span v-else class="text-xs text-pc-muted">{{ formatPercent(row.taxRateBps) }}</span>
          </td>
          <td class="py-1.5 px-1.5 text-right">
            <PercentInput
              v-if="isEdit"
              :model-value="row.discountBps"
              size="sm"
              @update:model-value="row.discountBps = $event; recalculate()"
            />
            <span v-else class="text-xs text-pc-muted">{{ formatPercent(row.discountBps) }}</span>
          </td>
          <td class="py-1.5 px-2 text-right text-xs text-pc-muted">
            <MoneyText
              :scaled="
                preview?.productLines[index]?.lineSubtotalWithoutTaxScaled ??
                row.lineSubtotalWithoutTaxScaled
              "
            />
          </td>
          <td class="py-1.5 px-2 text-right text-xs font-medium">
            <MoneyText
              :scaled="
                preview?.productLines[index]?.lineTotalWithTaxScaled ??
                row.lineTotalWithTaxScaled
              "
            />
          </td>
        </template>
      </InlineTable>
    </section>

    <!-- COSTOS DE PRODUCCIÓN / SERVICIO EN ACORDEÓN EXCLUSIVO (ocultos al cliente en Versión Cliente) -->
    <div
      v-if="showCostDetails && doc.quotationType !== 'product_sale'"
      class="flex flex-col gap-2.5"
    >
      <!-- TIPO 2: MATERIALES -->
      <section
        v-if="doc.quotationType === 'production'"
        class="rounded-[10px] border transition-all overflow-hidden"
        :class="
          activeCostSection === 'materials'
            ? 'border-pc-accent bg-pc-bg shadow-xs'
            : 'border-pc-border bg-pc-sidebar/45'
        "
      >
        <button
          type="button"
          @click="selectCostSection('materials')"
          class="w-full flex items-center justify-between gap-3 px-4 py-2.5 text-left transition-colors cursor-pointer"
          :class="
            activeCostSection === 'materials'
              ? 'bg-pc-accent-soft/55 border-b border-pc-border/70'
              : 'hover:bg-pc-hover/60'
          "
        >
          <span class="flex items-center gap-2 min-w-0">
            <span class="text-xs text-pc-muted w-3 text-center">
              {{ activeCostSection === 'materials' ? '▾' : '▸' }}
            </span>
            <span class="text-sm font-semibold text-pc-text truncate">
              🧵 Materiales (al costo puro + merma)
            </span>
            <PcBadge :tone="activeCostSection === 'materials' ? 'blue' : 'neutral'">
              {{ lineCountLabel(doc.materials.length) }}
            </PcBadge>
          </span>
          <span class="text-sm font-semibold tabular-nums text-pc-text shrink-0">
            <MoneyText :scaled="totals.materialsCostScaled" />
          </span>
        </button>

        <div
          v-show="activeCostSection === 'materials'"
          :class="doc.materials.length > 0 ? 'print:block' : ''"
          class="p-3.5"
        >
          <InlineTable
            :columns="[
              { key: 'mat', label: 'Material' },
              { key: 'qty', label: 'Cantidad', align: 'right', width: '140px' },
              { key: 'waste', label: 'Merma %', align: 'right', width: '82px' },
              { key: 'cost', label: 'Costo / u', align: 'right', width: '105px' },
              { key: 'total', label: 'Costo total', align: 'right', width: '105px' },
            ]"
            :rows="doc.materials"
            :readonly="!isEdit"
            add-label="+ Agregar material"
            @add="addMaterialLine"
            @remove="doc.materials.splice($event, 1); recalculate()"
          >
            <template #row="{ row, index }">
              <td class="py-1.5 px-1.5 min-w-[200px]">
                <div v-if="isEdit" class="flex items-center gap-1">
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
                    @update:model-value="row.nameSnapshot = $event"
                  />
                </div>
                <span v-else class="px-1 font-medium text-pc-text">{{ row.nameSnapshot }}</span>
              </td>
              <td class="py-1.5 px-1.5 text-right">
                <QtyInput
                  v-if="isEdit"
                  :model-value="row.qtyUsedScaled"
                  :unit-id="row.usageUnitId"
                  :units="units"
                  size="sm"
                  @update:model-value="row.qtyUsedScaled = $event; recalculate()"
                  @update:unit-id="changeMaterialUnit(index, $event)"
                />
                <span v-else class="text-xs tabular-nums">
                  {{ formatQty(row.qtyUsedScaled) }} {{ row.usageUnitId }}
                </span>
              </td>
              <td class="py-1.5 px-1.5 text-right">
                <PercentInput
                  v-if="isEdit"
                  :model-value="row.wasteBps"
                  size="sm"
                  @update:model-value="row.wasteBps = $event; recalculate()"
                />
                <span v-else class="text-xs text-pc-muted">{{ formatPercent(row.wasteBps) }}</span>
              </td>
              <td class="py-1.5 px-1.5 text-right">
                <MoneyInput
                  v-if="isEdit"
                  :model-value="row.unitCostInUsageUnitScaled"
                  size="sm"
                  @update:model-value="row.unitCostInUsageUnitScaled = $event; recalculate()"
                />
                <MoneyText v-else :scaled="row.unitCostInUsageUnitScaled" class="text-xs" />
              </td>
              <td class="py-1.5 px-2 text-right text-xs font-medium">
                <MoneyText :scaled="preview?.materialLineCosts[index] ?? row.lineCostTotalScaled" />
              </td>
            </template>
          </InlineTable>
        </div>
      </section>

      <!-- MANO DE OBRA / ACTIVIDADES -->
      <section
        class="rounded-[10px] border transition-all overflow-hidden"
        :class="
          activeCostSection === 'labor'
            ? 'border-pc-accent bg-pc-bg shadow-xs'
            : 'border-pc-border bg-pc-sidebar/45'
        "
      >
        <button
          type="button"
          @click="selectCostSection('labor')"
          class="w-full flex items-center justify-between gap-3 px-4 py-2.5 text-left transition-colors cursor-pointer"
          :class="
            activeCostSection === 'labor'
              ? 'bg-pc-accent-soft/55 border-b border-pc-border/70'
              : 'hover:bg-pc-hover/60'
          "
        >
          <span class="flex items-center gap-2 min-w-0">
            <span class="text-xs text-pc-muted w-3 text-center">
              {{ activeCostSection === 'labor' ? '▾' : '▸' }}
            </span>
            <span class="text-sm font-semibold text-pc-text truncate">
              {{ doc.quotationType === 'service' ? '🛠️ Actividades del servicio' : '🔧 Mano de obra y procesado' }}
            </span>
            <PcBadge :tone="activeCostSection === 'labor' ? 'blue' : 'neutral'">
              {{ lineCountLabel(doc.laborLines.length) }}
            </PcBadge>
          </span>
          <span class="text-sm font-semibold tabular-nums text-pc-text shrink-0">
            <MoneyText :scaled="totals.laborCostScaled" />
          </span>
        </button>

        <div
          v-show="activeCostSection === 'labor'"
          :class="doc.laborLines.length > 0 ? 'print:block' : ''"
          class="p-3.5"
        >
          <InlineTable
            :columns="[
              { key: 'desc', label: 'Actividad' },
              { key: 'mode', label: 'Modo', width: '96px' },
              { key: 'time', label: 'Min / Cant.', align: 'right', width: '96px' },
              { key: 'rate', label: 'Tarifa', align: 'right', width: '110px' },
              { key: 'total', label: 'Costo total', align: 'right', width: '110px' },
            ]"
            :rows="doc.laborLines"
            :readonly="!isEdit"
            add-label="+ Agregar actividad"
            @add="addLaborLine"
            @remove="doc.laborLines.splice($event, 1); recalculate()"
          >
            <template #row="{ row, index }">
              <td class="py-1.5 px-1.5 min-w-[200px]">
                <div v-if="isEdit" class="flex items-center gap-1">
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
                    @update:model-value="row.description = $event"
                  />
                </div>
                <span v-else class="px-1 font-medium text-pc-text">{{ row.description }}</span>
              </td>
              <td class="py-1.5 px-1.5">
                <select
                  v-if="isEdit"
                  :value="row.billingMode"
                  @change="row.billingMode = ($event.target as HTMLSelectElement).value as BillingMode; recalculate()"
                  class="bg-pc-sidebar border border-pc-border rounded-[5px] text-xs px-1.5 py-1 outline-none cursor-pointer"
                >
                  <option value="hourly">Por hora</option>
                  <option value="fixed">Fijo</option>
                </select>
                <span v-else class="text-xs text-pc-muted">
                  {{ row.billingMode === 'hourly' ? 'Por hora' : 'Fijo' }}
                </span>
              </td>
              <td class="py-1.5 px-1.5 text-right">
                <template v-if="isEdit">
                  <input
                    v-if="row.billingMode === 'hourly'"
                    type="number"
                    min="0"
                    :value="row.durationMinutes"
                    @input="row.durationMinutes = Number(($event.target as HTMLInputElement).value) || 0; recalculate()"
                    class="w-full px-1.5 py-1 text-xs text-right tabular-nums bg-transparent rounded-[6px] outline-none hover:bg-pc-hover/70 focus:bg-pc-bg"
                  />
                  <QtyInput
                    v-else
                    :model-value="row.qtyScaled"
                    size="sm"
                    @update:model-value="row.qtyScaled = $event; recalculate()"
                  />
                </template>
                <span v-else class="text-xs tabular-nums">
                  {{ row.billingMode === 'hourly' ? `${row.durationMinutes} min` : formatQty(row.qtyScaled) }}
                </span>
              </td>
              <td class="py-1.5 px-1.5 text-right">
                <MoneyInput
                  v-if="isEdit"
                  :model-value="row.unitRateScaled"
                  size="sm"
                  @update:model-value="row.unitRateScaled = $event; recalculate()"
                />
                <MoneyText v-else :scaled="row.unitRateScaled" class="text-xs" />
              </td>
              <td class="py-1.5 px-2 text-right text-xs font-medium">
                <MoneyText :scaled="preview?.laborLineTotals[index] ?? row.lineTotalScaled" />
              </td>
            </template>
          </InlineTable>
        </div>
      </section>

      <!-- MÁQUINAS Y ELECTRICIDAD -->
      <section
        v-if="
          doc.quotationType === 'production' ||
          (doc.quotationType === 'service' && (showMachinesOptional || doc.machineLines.length > 0))
        "
        class="rounded-[10px] border transition-all overflow-hidden"
        :class="
          activeCostSection === 'machines'
            ? 'border-pc-accent bg-pc-bg shadow-xs'
            : 'border-pc-border bg-pc-sidebar/45'
        "
      >
        <button
          type="button"
          @click="selectCostSection('machines')"
          class="w-full flex items-center justify-between gap-3 px-4 py-2.5 text-left transition-colors cursor-pointer"
          :class="
            activeCostSection === 'machines'
              ? 'bg-pc-accent-soft/55 border-b border-pc-border/70'
              : 'hover:bg-pc-hover/60'
          "
        >
          <span class="flex items-center gap-2 min-w-0">
            <span class="text-xs text-pc-muted w-3 text-center">
              {{ activeCostSection === 'machines' ? '▾' : '▸' }}
            </span>
            <span class="text-sm font-semibold text-pc-text truncate">
              🖨️ Máquinas y consumo eléctrico
            </span>
            <PcBadge :tone="activeCostSection === 'machines' ? 'blue' : 'neutral'">
              {{ lineCountLabel(doc.machineLines.length) }}
            </PcBadge>
          </span>
          <span class="text-sm font-semibold tabular-nums text-pc-text shrink-0">
            <MoneyText :scaled="totals.machineEnergyCostScaled + totals.machineWearCostScaled" />
          </span>
        </button>

        <div
          v-show="activeCostSection === 'machines'"
          :class="doc.machineLines.length > 0 ? 'print:block' : ''"
          class="p-3.5"
        >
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
            :readonly="!isEdit"
            add-label="+ Agregar máquina"
            @add="addMachineLine"
            @remove="doc.machineLines.splice($event, 1); recalculate()"
          >
            <template #row="{ row, index }">
              <td class="py-1.5 px-1.5 min-w-[180px]">
                <div v-if="isEdit" class="flex items-center gap-1">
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
                    @update:model-value="row.machineNameSnapshot = $event"
                  />
                </div>
                <span v-else class="px-1 font-medium text-pc-text">{{ row.machineNameSnapshot }}</span>
              </td>
              <td class="py-1.5 px-1.5 text-right">
                <input
                  v-if="isEdit"
                  type="number"
                  min="0"
                  :value="row.usageMinutes"
                  @input="row.usageMinutes = Number(($event.target as HTMLInputElement).value) || 0; recalculate()"
                  class="w-full px-1.5 py-1 text-xs text-right tabular-nums bg-transparent rounded-[6px] outline-none hover:bg-pc-hover/70 focus:bg-pc-bg"
                />
                <span v-else class="text-xs tabular-nums">{{ row.usageMinutes }}</span>
              </td>
              <td class="py-1.5 px-1.5 text-right">
                <input
                  v-if="isEdit"
                  type="number"
                  min="0"
                  :value="row.powerWattsSnapshot"
                  @input="row.powerWattsSnapshot = Number(($event.target as HTMLInputElement).value) || 0; recalculate()"
                  class="w-full px-1.5 py-1 text-xs text-right tabular-nums bg-transparent rounded-[6px] outline-none hover:bg-pc-hover/70 focus:bg-pc-bg"
                />
                <span v-else class="text-xs tabular-nums">{{ row.powerWattsSnapshot }} W</span>
              </td>
              <td class="py-1.5 px-1.5 text-right">
                <MoneyInput
                  v-if="isEdit"
                  :model-value="row.kwhCostSnapshotScaled"
                  size="sm"
                  @update:model-value="row.kwhCostSnapshotScaled = $event; recalculate()"
                />
                <MoneyText v-else :scaled="row.kwhCostSnapshotScaled" class="text-xs" />
              </td>
              <td class="py-1.5 px-2 text-right text-xs text-pc-muted">
                <MoneyText
                  :scaled="preview?.machineLines[index]?.energyCostScaled ?? row.energyCostScaled"
                />
              </td>
              <td class="py-1.5 px-2 text-right text-xs text-pc-muted">
                <MoneyText
                  :scaled="preview?.machineLines[index]?.wearCostScaled ?? row.wearCostScaled"
                />
              </td>
              <td class="py-1.5 px-2 text-right text-xs font-medium">
                <MoneyText
                  :scaled="preview?.machineLines[index]?.lineCostTotalScaled ?? row.lineCostTotalScaled"
                />
              </td>
            </template>
          </InlineTable>
        </div>
      </section>

      <!-- INSUMOS -->
      <section
        v-if="doc.quotationType === 'service' || showSuppliesOptional || doc.supplies.length > 0"
        class="rounded-[10px] border transition-all overflow-hidden"
        :class="
          activeCostSection === 'supplies'
            ? 'border-pc-accent bg-pc-bg shadow-xs'
            : 'border-pc-border bg-pc-sidebar/45'
        "
      >
        <button
          type="button"
          @click="selectCostSection('supplies')"
          class="w-full flex items-center justify-between gap-3 px-4 py-2.5 text-left transition-colors cursor-pointer"
          :class="
            activeCostSection === 'supplies'
              ? 'bg-pc-accent-soft/55 border-b border-pc-border/70'
              : 'hover:bg-pc-hover/60'
          "
        >
          <span class="flex items-center gap-2 min-w-0">
            <span class="text-xs text-pc-muted w-3 text-center">
              {{ activeCostSection === 'supplies' ? '▾' : '▸' }}
            </span>
            <span class="text-sm font-semibold text-pc-text truncate">
              {{ doc.quotationType === 'service' ? '🔩 Refacciones y materiales' : '📦 Insumos auxiliares' }}
            </span>
            <PcBadge :tone="activeCostSection === 'supplies' ? 'blue' : 'neutral'">
              {{ lineCountLabel(doc.supplies.length) }}
            </PcBadge>
          </span>
          <span class="text-sm font-semibold tabular-nums text-pc-text shrink-0">
            <MoneyText :scaled="totals.suppliesCostScaled" />
          </span>
        </button>

        <div
          v-show="activeCostSection === 'supplies'"
          :class="doc.supplies.length > 0 ? 'print:block' : ''"
          class="p-3.5"
        >
          <InlineTable
            :columns="[
              { key: 'sup', label: 'Insumo' },
              { key: 'qty', label: 'Cantidad', align: 'right', width: '140px' },
              { key: 'cost', label: 'Costo / u', align: 'right', width: '110px' },
              { key: 'total', label: 'Costo total', align: 'right', width: '110px' },
            ]"
            :rows="doc.supplies"
            :readonly="!isEdit"
            add-label="+ Agregar insumo"
            @add="addSupplyLine"
            @remove="doc.supplies.splice($event, 1); recalculate()"
          >
            <template #row="{ row, index }">
              <td class="py-1.5 px-1.5 min-w-[200px]">
                <div v-if="isEdit" class="flex items-center gap-1">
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
                    @update:model-value="row.nameSnapshot = $event"
                  />
                </div>
                <span v-else class="px-1 font-medium text-pc-text">{{ row.nameSnapshot }}</span>
              </td>
              <td class="py-1.5 px-1.5 text-right">
                <QtyInput
                  v-if="isEdit"
                  :model-value="row.qtyUsedScaled"
                  :unit-id="row.usageUnitId"
                  :units="units"
                  size="sm"
                  @update:model-value="row.qtyUsedScaled = $event; recalculate()"
                  @update:unit-id="row.usageUnitId = $event; recalculate()"
                />
                <span v-else class="text-xs tabular-nums">
                  {{ formatQty(row.qtyUsedScaled) }} {{ row.usageUnitId }}
                </span>
              </td>
              <td class="py-1.5 px-1.5 text-right">
                <MoneyInput
                  v-if="isEdit"
                  :model-value="row.unitCostScaled"
                  size="sm"
                  @update:model-value="row.unitCostScaled = $event; recalculate()"
                />
                <MoneyText v-else :scaled="row.unitCostScaled" class="text-xs" />
              </td>
              <td class="py-1.5 px-2 text-right text-xs font-medium">
                <MoneyText :scaled="preview?.supplyLineCosts[index] ?? row.lineCostTotalScaled" />
              </td>
            </template>
          </InlineTable>
        </div>
      </section>

      <!-- POST-PROCESADO / SERVICIOS EXTERNOS -->
      <section
        v-if="showExternalOptional || doc.externalServices.length > 0"
        class="rounded-[10px] border transition-all overflow-hidden"
        :class="
          activeCostSection === 'external'
            ? 'border-pc-accent bg-pc-bg shadow-xs'
            : 'border-pc-border bg-pc-sidebar/45'
        "
      >
        <button
          type="button"
          @click="selectCostSection('external')"
          class="w-full flex items-center justify-between gap-3 px-4 py-2.5 text-left transition-colors cursor-pointer"
          :class="
            activeCostSection === 'external'
              ? 'bg-pc-accent-soft/55 border-b border-pc-border/70'
              : 'hover:bg-pc-hover/60'
          "
        >
          <span class="flex items-center gap-2 min-w-0">
            <span class="text-xs text-pc-muted w-3 text-center">
              {{ activeCostSection === 'external' ? '▾' : '▸' }}
            </span>
            <span class="text-sm font-semibold text-pc-text truncate">
              🎨 Post-procesado y servicios externos
            </span>
            <PcBadge :tone="activeCostSection === 'external' ? 'blue' : 'neutral'">
              {{ lineCountLabel(doc.externalServices.length) }}
            </PcBadge>
          </span>
          <span class="text-sm font-semibold tabular-nums text-pc-text shrink-0">
            <MoneyText :scaled="totals.externalServicesCostScaled" />
          </span>
        </button>

        <div
          v-show="activeCostSection === 'external'"
          :class="doc.externalServices.length > 0 ? 'print:block' : ''"
          class="p-3.5"
        >
          <InlineTable
            :columns="[
              { key: 'desc', label: 'Servicio / Post-procesado' },
              { key: 'qty', label: 'Cant.', align: 'right', width: '90px' },
              { key: 'cost', label: 'Costo unit.', align: 'right', width: '110px' },
              { key: 'total', label: 'Costo total', align: 'right', width: '110px' },
            ]"
            :rows="doc.externalServices"
            :readonly="!isEdit"
            add-label="+ Agregar servicio externo"
            @add="addExternalLine"
            @remove="doc.externalServices.splice($event, 1); recalculate()"
          >
            <template #row="{ row, index }">
              <td class="py-1.5 px-1.5 min-w-[200px]">
                <div v-if="isEdit" class="flex items-center gap-1">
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
                    @update:model-value="row.description = $event"
                  />
                </div>
                <span v-else class="px-1 font-medium text-pc-text">{{ row.description }}</span>
              </td>
              <td class="py-1.5 px-1.5 text-right">
                <QtyInput
                  v-if="isEdit"
                  :model-value="row.qtyScaled"
                  size="sm"
                  @update:model-value="row.qtyScaled = $event; recalculate()"
                />
                <span v-else class="text-xs tabular-nums">{{ formatQty(row.qtyScaled) }}</span>
              </td>
              <td class="py-1.5 px-1.5 text-right">
                <MoneyInput
                  v-if="isEdit"
                  :model-value="row.unitCostScaled"
                  size="sm"
                  @update:model-value="row.unitCostScaled = $event; recalculate()"
                />
                <MoneyText v-else :scaled="row.unitCostScaled" class="text-xs" />
              </td>
              <td class="py-1.5 px-2 text-right text-xs font-medium">
                <MoneyText
                  :scaled="preview?.externalServiceCosts[index] ?? row.lineCostTotalScaled"
                />
              </td>
            </template>
          </InlineTable>
        </div>
      </section>

      <!-- + Agregar bloque opcional (solo en modo edición) -->
      <div
        v-if="isEdit"
        class="pc-no-print flex flex-wrap items-center gap-2 pt-0.5"
      >
        <span class="text-xs text-pc-faint">+ Agregar bloque:</span>
        <PcButton
          v-if="
            doc.quotationType === 'production' &&
            !showSuppliesOptional &&
            doc.supplies.length === 0
          "
          size="sm"
          variant="ghost"
          @click="addSupplyLine"
        >
          📦 Insumos auxiliares
        </PcButton>
        <PcButton
          v-if="
            doc.quotationType === 'service' &&
            !showMachinesOptional &&
            doc.machineLines.length === 0
          "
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
      :show-rounding-controls="isEdit"
      @update:rounding-mode="doc.roundingMode = $event; recalculate()"
      @update:rounding-step-scaled="doc.roundingStepScaled = $event; recalculate()"
      @update:rounding-target="doc.roundingTarget = $event; recalculate()"
    />

    <!-- ARCHIVOS DEL PROYECTO (Local + Nube S3/Gateway) -->
    <section class="pc-no-print flex flex-col gap-3 rounded-[10px] border border-pc-border bg-pc-bg p-4">
      <div class="flex flex-wrap items-center justify-between gap-2 border-b border-pc-border pb-2">
        <div class="flex items-center gap-2">
          <h2 class="text-base font-semibold text-pc-text">📁 Archivos del proyecto</h2>
          <PcBadge tone="neutral">{{ projectFiles.length }}</PcBadge>
        </div>

        <div v-if="!isNew" class="flex flex-wrap items-center gap-1.5">
          <input
            ref="fileInputEl"
            type="file"
            multiple
            class="hidden"
            @change="onFilesSelected"
          />
          <input
            ref="folderInputEl"
            type="file"
            webkitdirectory
            multiple
            class="hidden"
            @change="onFolderSelected"
          />
          <PcButton size="sm" variant="soft" @click="fileInputEl?.click()">
            📄 Adjuntar archivos
          </PcButton>
          <PcButton size="sm" variant="soft" @click="folderInputEl?.click()">
            📂 Adjuntar carpeta
          </PcButton>
          <PcButton
            v-if="pendingUploadCount > 0"
            size="sm"
            variant="ink"
            @click="handleUploadPendingFiles"
          >
            ☁️ Subir pendientes ({{ pendingUploadCount }})
          </PcButton>
          <PcButton size="sm" variant="ghost" @click="handleOpenLocalFolder">
            🗂️ Abrir carpeta local
          </PcButton>
          <PcButton
            size="sm"
            variant="ghost"
            @click="router.push({ path: '/archivos', query: { doc: doc.id } })"
          >
            📁 Ver en Archivos
          </PcButton>
        </div>
      </div>

      <div v-if="isNew" class="text-xs text-pc-muted py-2">
        Guarda la cotización primero para adjuntar archivos o carpetas completas del proyecto (ej. modelos STL, renders, diseños o instrucciones).
      </div>

      <template v-else>
        <!-- Zona drag & drop -->
        <div
          @dragover.prevent="isDraggingFiles = true"
          @dragleave.prevent="isDraggingFiles = false"
          @drop.prevent="onDropFiles"
          class="rounded-[8px] border border-dashed px-4 py-3 text-center text-xs transition-colors"
          :class="
            isDraggingFiles
              ? 'border-pc-accent-strong bg-pc-accent-soft/45 text-pc-text'
              : 'border-pc-border text-pc-muted bg-pc-sidebar/30'
          "
        >
          Arrastra aquí archivos o carpetas completas del proyecto (se guardan en tu equipo y se organizan en la nube por tipo, categoría y cliente).
        </div>

        <div v-if="uploadProgress" class="text-xs text-pc-accent-strong font-medium">
          Guardando archivo {{ uploadProgress.done }} de {{ uploadProgress.total }}:
          <span class="font-mono">{{ uploadProgress.currentName }}</span>
        </div>

        <div v-if="fileError" class="text-xs text-red-500">
          {{ fileError }}
        </div>

        <div v-if="projectFiles.length === 0" class="text-xs text-pc-faint py-1">
          Aún no hay archivos adjuntos en esta cotización.
        </div>

        <ProjectFilesTree
          v-else
          :files="projectFiles"
          @open="handleOpenFile"
          @upload="handleUploadSingleFile"
          @download="handleDownloadFile"
          @delete="handleDeleteFile"
        />
      </template>
    </section>

    <!-- PANEL INTERNO (oculto automáticamente en Versión Cliente) -->
    <template #internal>
      <InternalPanel
        :direct-cost-total-scaled="totals.directCostTotalScaled"
        :breakdown-items="breakdownItems"
        :profit-margin-bps="doc.profitMarginBps"
        :effective-margin-bps="totals.effectiveMarginBps"
        :profit-amount-scaled="totals.profitAmountScaled"
        :editable-margin="isEdit && doc.quotationType !== 'product_sale'"
        :tax-rate-bps="doc.taxRateBps"
        @update:profit-margin-bps="doc.profitMarginBps = $event; recalculate()"
        @update:tax-rate-bps="doc.taxRateBps = $event; recalculate()"
      />

      <!-- TRANSACCIONES (VENTAS GENERADAS DESDE ESTA COTIZACIÓN) -->
      <section v-if="!isNew" class="pc-no-print flex flex-col gap-2">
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
    </template>

    <!-- MODAL REGISTRAR VENTA -->
    <Teleport to="body">
      <div
        v-if="saleModalOpen"
        class="pc-no-print fixed inset-0 z-50 bg-black/25 flex items-center justify-center px-4"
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

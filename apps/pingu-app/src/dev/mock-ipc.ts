import type {
  CatalogItemDetailDto,
  CategoryDto,
  ContactDetailDto,
  DocRef,
  DocumentFileDto,
  FileFilterInput,
  FilesSummaryDto,
  IpcTransport,
  LaborRateDto,
  MachineDto,
  ProductionTaskDto,
  QuotationDoc,
  QuotationDraft,
  SaleDoc,
  SaveDocumentFileInput,
  SyncConfigDto,
  TrashItemDto,
  UnitDto,
  WorkspaceSettingsDto,
} from "@pingu/core-contracts";

// Marker used in build verification to ensure mock fixtures are excluded from dist/
export const MOCK_MARKER = "__PINGU_DEV_MOCK_ONLY__";

const now = Date.now();
const mockAttachments = new Map<string, string>();
const mockDocFilePayloads = new Map<string, string>();

const categories: CategoryDto[] = [
  { id: "cat-1", name: "Impresión 3D", appliesTo: "quotation", updatedAt: now - 86400000 },
  { id: "cat-2", name: "Llaveros y souvenirs", appliesTo: "quotation", updatedAt: now - 72000000 },
  { id: "cat-3", name: "Diseño personalizado", appliesTo: "quotation", updatedAt: now - 36000000 },
];
let mockOnboardingCompleted =
  typeof window !== "undefined"
    ? !window.location.search.includes("onboarding=1")
    : true;

let mockSyncConfig: SyncConfigDto = {
  workspaceId: "ws-1",
  syncMode: "local_only",
  syncProvider: "s3",
  cloudEndpoint: null,
  hasToken: false,
  s3Bucket: null,
  s3Region: "auto",
  s3Prefix: "pingu-sync",
  s3AccessKey: null,
  hasS3SecretKey: false,
  autoSyncIntervalSecs: 30,
  currentDevice: {
    id: "dev-1",
    workspaceId: "ws-1",
    shortCode: "D01",
    name: "PC Windows (Mock)",
    platform: "windows",
    isCurrent: true,
    lastSeenAt: now,
    createdAt: now,
  },
  devices: [
    {
      id: "dev-1",
      workspaceId: "ws-1",
      shortCode: "D01",
      name: "PC Windows (Mock)",
      platform: "windows",
      isCurrent: true,
      lastSeenAt: now,
      createdAt: now,
    },
  ],
};

let settings: WorkspaceSettingsDto = {
  id: "ws-1",
  name: "Mi Negocio",
  businessDisplayName: "Mi Negocio 3D & Diseño",
  taxId: "",
  phone: "55 1234 5678",
  address: "Ciudad de México",
  baseCurrency: "MXN",
  electricityKwhCostScaled: 30000,
  defaultWasteBps: 500,
  defaultTaxRateBps: 1600,
  defaultProfitMarginBps: 10000,
  defaultRoundingMode: "ceil",
  defaultRoundingStepScaled: 50000,
  defaultRoundingTarget: "with_tax",
  noteFooterText: "Gracias por su preferencia.",
  syncMode: "local_only",
  version: 1,
  updatedAt: now,
};

const units: UnitDto[] = [
  { id: "g", code: "g", name: "Gramo", dimension: "mass", toBaseFactorScaled: 10000 },
  { id: "kg", code: "kg", name: "Kilogramo", dimension: "mass", toBaseFactorScaled: 10000000 },
  { id: "oz", code: "oz", name: "Onza", dimension: "mass", toBaseFactorScaled: 283495 },
  { id: "lb", code: "lb", name: "Libra", dimension: "mass", toBaseFactorScaled: 4535924 },
  { id: "ml", code: "ml", name: "Mililitro", dimension: "volume", toBaseFactorScaled: 10000 },
  { id: "l", code: "l", name: "Litro", dimension: "volume", toBaseFactorScaled: 10000000 },
  { id: "mm", code: "mm", name: "Milímetro", dimension: "length", toBaseFactorScaled: 10000 },
  { id: "cm", code: "cm", name: "Centímetro", dimension: "length", toBaseFactorScaled: 100000 },
  { id: "m", code: "m", name: "Metro", dimension: "length", toBaseFactorScaled: 10000000 },
  { id: "min", code: "min", name: "Minuto", dimension: "time", toBaseFactorScaled: 10000 },
  { id: "hr", code: "hr", name: "Hora", dimension: "time", toBaseFactorScaled: 600000 },
  { id: "unit", code: "unit", name: "Pieza / Unidad", dimension: "count", toBaseFactorScaled: 10000 },
];

const contacts: ContactDetailDto[] = [
  {
    id: "c-1",
    contactType: "customer",
    icon: "👤",
    displayName: "Cliente Mostrador",
    legalName: null,
    taxId: null,
    taxRegime: null,
    email: "cliente@ejemplo.com",
    phone: "55 9876 5432",
    address: "Centro, CDMX",
    notes: "Cliente frecuente",
    isActive: true,
    version: 1,
    createdAt: now - 86400000,
    updatedAt: now - 3600000,
    quotations: [
      {
        module: "quotations",
        kind: "production",
        id: "q-1",
        icon: "🐉",
        title: "Figura Dragón 15cm",
        subtitle: "COT-D01-000001",
        updatedAt: now - 1800000,
      },
    ],
    sales: [
      {
        module: "sales",
        kind: "partial_paid",
        id: "s-1",
        icon: "🧾",
        title: "NOTA-D01-000001",
        subtitle: "Cliente Mostrador",
        updatedAt: now - 900000,
      },
    ],
  },
];

const catalogItems: CatalogItemDetailDto[] = [
  {
    id: "item-mat-1",
    itemKind: "material",
    icon: "🧵",
    sku: "PLA-BLK-1KG",
    barcode: null,
    name: "Filamento PLA Negro 1kg",
    description: "Filamento 1.75mm",
    supplierContactId: null,
    purchaseUnitId: "kg",
    purchasePackQtyScaled: 10000,
    purchaseCostScaled: 2990000,
    defaultUsageUnitId: "g",
    pricingMode: "cost_plus_margin",
    defaultProfitMarginBps: 10000,
    taxRateBps: 1600,
    salePriceWithoutTaxScaled: 0,
    salePriceWithTaxScaled: 0,
    sourceQuotationId: null,
    trackInventory: false,
    minStockScaled: 0,
    isActive: true,
    version: 1,
    createdAt: now,
    updatedAt: now,
    usedIn: [
      {
        module: "quotations",
        kind: "production",
        id: "q-1",
        icon: "🐉",
        title: "Figura Dragón 15cm",
        subtitle: "COT-D01-000001",
        updatedAt: now - 1800000,
      },
    ],
  },
  {
    id: "item-sup-1",
    itemKind: "supply",
    icon: "📦",
    sku: null,
    barcode: null,
    name: "Caja de cartón chica",
    description: null,
    supplierContactId: null,
    purchaseUnitId: "unit",
    purchasePackQtyScaled: 10000,
    purchaseCostScaled: 80000,
    defaultUsageUnitId: "unit",
    pricingMode: "cost_plus_margin",
    defaultProfitMarginBps: 10000,
    taxRateBps: 1600,
    salePriceWithoutTaxScaled: 0,
    salePriceWithTaxScaled: 0,
    sourceQuotationId: null,
    trackInventory: false,
    minStockScaled: 0,
    isActive: true,
    version: 1,
    createdAt: now,
    updatedAt: now,
    usedIn: [],
  },
  {
    id: "item-prod-1",
    itemKind: "product",
    icon: "☕",
    sku: "TAZ-11",
    barcode: null,
    name: "Taza Blanca 11oz",
    description: "Taza sublimable lista para entrega",
    supplierContactId: null,
    purchaseUnitId: "unit",
    purchasePackQtyScaled: 10000,
    purchaseCostScaled: 350000,
    defaultUsageUnitId: "unit",
    pricingMode: "cost_plus_margin",
    defaultProfitMarginBps: 10000,
    taxRateBps: 1600,
    salePriceWithoutTaxScaled: 700000,
    salePriceWithTaxScaled: 812000,
    sourceQuotationId: null,
    trackInventory: false,
    minStockScaled: 0,
    isActive: true,
    version: 1,
    createdAt: now,
    updatedAt: now,
    usedIn: [],
  },
];

const machines: MachineDto[] = [
  {
    id: "m-1",
    icon: "🖨️",
    name: "Impresora 3D",
    model: "Bambu A1",
    powerWatts: 150,
    kwhCostOverrideScaled: null,
    depreciationPerHourScaled: 0,
    maintenancePerHourScaled: 0,
    notes: null,
    isActive: true,
    version: 1,
    createdAt: now,
    updatedAt: now,
  },
];

const rates: LaborRateDto[] = [
  {
    id: "r-1",
    rateKind: "labor",
    icon: "🔧",
    name: "Armado y lijado",
    billingMode: "hourly",
    rateCostScaled: 1000000,
    defaultPriceScaled: 2000000,
    notes: null,
    isActive: true,
    version: 1,
    createdAt: now,
    updatedAt: now,
  },
  {
    id: "r-2",
    rateKind: "post_process",
    icon: "🎨",
    name: "Pintado a mano",
    billingMode: "fixed",
    rateCostScaled: 1500000,
    defaultPriceScaled: 3000000,
    notes: null,
    isActive: true,
    version: 1,
    createdAt: now,
    updatedAt: now,
  },
];

const quotations: QuotationDoc[] = [
  {
    id: "q-1",
    folio: "COT-D01-000001",
    quotationType: "production",
    icon: "🐉",
    title: "Figura Dragón 15cm",
    description: "Impresión 3D en PLA con armado y lijado",
    categoryId: "cat-1",
    categoryName: "Impresión 3D",
    contactId: "c-1",
    contactName: "Cliente Mostrador",
    isTemplate: true,
    status: "ready",
    batchQtyScaled: 10000,
    batchUnitLabel: "pieza",
    productsSubtotalScaled: 0,
    materialsCostScaled: 266858,
    suppliesCostScaled: 0,
    laborCostScaled: 500000,
    machineEnergyCostScaled: 18000,
    machineWearCostScaled: 0,
    externalServicesCostScaled: 0,
    directCostTotalScaled: 784858,
    profitMarginBps: 10000,
    effectiveMarginBps: 10319,
    profitAmountScaled: 809970,
    subtotalBeforeDiscScaled: 1569716,
    discountTotalScaled: 0,
    taxRateBps: 1600,
    roundingMode: "ceil",
    roundingStepScaled: 50000,
    roundingTarget: "with_tax",
    calculatedTotalWithTaxScaled: 1820871,
    roundingAdjustmentScaled: 29129,
    subtotalWithoutTaxScaled: 1594828,
    taxTotalScaled: 255172,
    totalWithTaxScaled: 1850000,
    unitCostScaled: 784858,
    unitPriceWithoutTaxScaled: 1594828,
    unitPriceWithTaxScaled: 1850000,
    publishedCatalogItemId: null,
    publishedProductName: null,
    validUntil: null,
    termsAndNotes: null,
    internalNotes: null,
    version: 1,
    createdAt: now - 3600000,
    updatedAt: now - 1800000,
    productLines: [],
    materials: [
      {
        id: "qm-1",
        lineOrder: 1,
        catalogItemId: "item-mat-1",
        nameSnapshot: "Filamento PLA Negro 1kg",
        usageUnitId: "g",
        qtyUsedScaled: 850000,
        wasteBps: 500,
        unitCostInUsageUnitScaled: 2990,
        lineCostTotalScaled: 266858,
      },
    ],
    supplies: [],
    laborLines: [
      {
        id: "ql-1",
        lineOrder: 1,
        rateId: "r-1",
        description: "Armado y lijado",
        billingMode: "hourly",
        durationMinutes: 30,
        qtyScaled: 10000,
        unitRateScaled: 1000000,
        lineTotalScaled: 500000,
      },
    ],
    machineLines: [
      {
        id: "qma-1",
        lineOrder: 1,
        machineId: "m-1",
        machineNameSnapshot: "Impresora 3D",
        usageMinutes: 240,
        powerWattsSnapshot: 150,
        kwhCostSnapshotScaled: 30000,
        depreciationPerHourScaled: 0,
        maintenancePerHourScaled: 0,
        energyCostScaled: 18000,
        wearCostScaled: 0,
        lineCostTotalScaled: 18000,
      },
    ],
    externalServices: [],
    sales: [
      {
        module: "sales",
        kind: "partial_paid",
        id: "s-1",
        icon: "🧾",
        title: "NOTA-D01-000001",
        subtitle: "Cliente Mostrador",
        updatedAt: now - 900000,
      },
    ],
  },
];

const sales: SaleDoc[] = [
  {
    id: "s-1",
    saleNoteFolio: "NOTA-D01-000001",
    icon: "🧾",
    contactId: "c-1",
    customerNameSnapshot: "Cliente Mostrador",
    saleDate: now - 900000,
    status: "partial_paid",
    totalCostScaled: 1569716,
    subtotalWithoutTaxScaled: 3189656,
    discountTotalScaled: 0,
    taxTotalScaled: 510344,
    roundingAdjustmentScaled: 0,
    totalWithTaxScaled: 3700000,
    grossProfitScaled: 1619940,
    effectiveMarginBps: 10319,
    paidTotalScaled: 1000000,
    balanceDueScaled: 2700000,
    invoicingStatus: "not_invoiced",
    externalInvoiceRef: null,
    notesForCustomer: "Anticipo recibido en efectivo",
    internalNotes: null,
    version: 1,
    createdAt: now - 900000,
    updatedAt: now - 900000,
    items: [
      {
        id: "si-1",
        lineOrder: 1,
        sourceType: "quotation",
        quotationId: "q-1",
        quotationRef: {
          module: "quotations",
          kind: "production",
          id: "q-1",
          icon: "🐉",
          title: "Figura Dragón 15cm",
          subtitle: "COT-D01-000001",
          updatedAt: now - 1800000,
        },
        quotationTypeSnapshot: "production",
        catalogItemId: null,
        description: "Figura Dragón 15cm",
        qtyScaled: 20000,
        unitCostSnapshotScaled: 784858,
        taxRateBps: 1600,
        unitPriceWithoutTaxScaled: 1594828,
        unitPriceWithTaxScaled: 1850000,
        discountBps: 0,
        lineCostTotalScaled: 1569716,
        lineSubtotalWithoutTaxScaled: 3189656,
        lineTaxScaled: 510344,
        lineTotalWithTaxScaled: 3700000,
        lineProfitScaled: 1619940,
      },
    ],
    payments: [
      {
        id: "sp-1",
        paymentDirection: "in",
        paymentMethod: "cash",
        amountScaled: 1000000,
        referenceNumber: null,
        paidAt: now - 900000,
        notes: "Anticipo",
      },
    ],
  },
];

const trash: TrashItemDto[] = [];

const mockTasks: ProductionTaskDto[] = [
  {
    id: "task-1",
    icon: "🧾",
    title: "NOTA-D01-000001 · Figura Dragón 18cm",
    notes: "Pintado acrílico azul metálico",
    contactId: "c-1",
    contactName: "María López",
    clientOrdersCount: 3,
    quotationId: "q-1",
    saleId: "s-1",
    sourceType: "sale",
    isConvertedToSale: true,
    hasPayment: true,
    paymentState: "partial",
    paidTotalScaled: 1000000,
    totalWithTaxScaled: 3700000,
    dueDate: now + 18 * 3600 * 1000,
    dueUrgency: "urgent",
    productionStatus: "in_progress",
    isPinned: false,
    manualBoost: 0,
    priorityScore: 11630,
    version: 1,
    createdAt: now - 3600 * 1000,
    updatedAt: now,
  },
];

const mockDocFiles: DocumentFileDto[] = [
  {
    id: "df-1",
    moduleCode: "quotations",
    documentId: "q-1",
    documentFolio: "COT-D01-000001",
    documentTitle: "Figura Dragón 15cm",
    quotationType: "production",
    categoryId: "cat-1",
    categoryName: "Impresión 3D",
    contactId: "c-1",
    contactName: "Cliente Mostrador",
    relativeFolder: "modelos/stl",
    fileName: "dragon_15cm_cuerpo.stl",
    mimeType: "model/stl",
    sizeBytes: 2457600,
    sha256Hash: "mockhash1",
    localRelPath: "quotations/q-1/modelos/stl/dragon_15cm_cuerpo.stl",
    localExists: true,
    cloudKeyHint:
      "Cotizaciones/Produccion/Impresion_3D/Cliente_Mostrador/COT-D01-000001_Figura_Dragon_15cm/modelos/stl/dragon_15cm_cuerpo.stl",
    transferStatus: "synced",
    notes: null,
    createdAt: now - 3600 * 1000,
    updatedAt: now - 1800 * 1000,
  },
  {
    id: "df-2",
    moduleCode: "quotations",
    documentId: "q-1",
    documentFolio: "COT-D01-000001",
    documentTitle: "Figura Dragón 15cm",
    quotationType: "production",
    categoryId: "cat-1",
    categoryName: "Impresión 3D",
    contactId: "c-1",
    contactName: "Cliente Mostrador",
    relativeFolder: "",
    fileName: "referencia_acabado.txt",
    mimeType: "text/plain",
    sizeBytes: 1240,
    sha256Hash: "mockhash2",
    localRelPath: "quotations/q-1/referencia_acabado.txt",
    localExists: true,
    cloudKeyHint:
      "Cotizaciones/Produccion/Impresion_3D/Cliente_Mostrador/COT-D01-000001_Figura_Dragon_15cm/referencia_acabado.txt",
    transferStatus: "pending_upload",
    notes: null,
    createdAt: now - 1200 * 1000,
    updatedAt: now - 1200 * 1000,
  },
];

function sanitizeMockSeg(s: string): string {
  const cleaned = s
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .replace(/[^a-zA-Z0-9._-]+/g, "_")
    .replace(/^_+|_+$/g, "");
  return cleaned || "sin_nombre";
}

function enrichMockDocFile(f: DocumentFileDto): DocumentFileDto {
  if (f.moduleCode === "quotations") {
    const q = quotations.find((x) => x.id === f.documentId);
    if (q) {
      const typeSeg =
        q.quotationType === "production"
          ? "Produccion"
          : q.quotationType === "service"
            ? "Servicios"
            : "Productos";
      const catName = q.categoryId
        ? (categories.find((c) => c.id === q.categoryId)?.name ?? q.categoryName ?? null)
        : null;
      const cliName = q.contactId
        ? (contacts.find((c) => c.id === q.contactId)?.displayName ?? q.contactName ?? null)
        : null;
      const folderPart = f.relativeFolder ? `${f.relativeFolder}/` : "";
      return {
        ...f,
        documentFolio: q.folio,
        documentTitle: q.title,
        quotationType: q.quotationType,
        categoryId: q.categoryId ?? null,
        categoryName: catName,
        contactId: q.contactId ?? null,
        contactName: cliName,
        cloudKeyHint: `Cotizaciones/${typeSeg}/${sanitizeMockSeg(catName || "Sin_Categoria")}/${sanitizeMockSeg(cliName || "Sin_Cliente")}/${sanitizeMockSeg(`${q.folio}_${q.title}`)}/${folderPart}${f.fileName}`,
      };
    }
  }
  return f;
}

function filterMockDocFiles(filter?: FileFilterInput | null): DocumentFileDto[] {
  const f = filter ?? {};
  const q = (f.search ?? "").trim().toLowerCase();
  return mockDocFiles
    .map(enrichMockDocFile)
    .filter((item) => {
      if (f.moduleCode && item.moduleCode !== f.moduleCode) return false;
      if (f.documentId && item.documentId !== f.documentId) return false;
      if (f.quotationType && item.quotationType !== f.quotationType) return false;
      if (f.categoryId) {
        if (f.categoryId === "__none__" && item.categoryId) return false;
        if (f.categoryId !== "__none__" && item.categoryId !== f.categoryId) return false;
      }
      if (f.contactId) {
        if (f.contactId === "__none__" && item.contactId) return false;
        if (f.contactId !== "__none__" && item.contactId !== f.contactId) return false;
      }
      if (q) {
        const hay = [
          item.fileName,
          item.relativeFolder,
          item.documentFolio ?? "",
          item.documentTitle ?? "",
          item.categoryName ?? "",
          item.contactName ?? "",
        ]
          .join(" ")
          .toLowerCase();
        if (!hay.includes(q)) return false;
      }
      return true;
    })
    .sort((a, b) => b.updatedAt - a.updatedAt);
}

function computeMockPriority(t: ProductionTaskDto): void {
  let score = 0;
  if (t.isPinned) score += 100000;
  if (t.paymentState === "paid") score += 12000;
  else if (t.paymentState === "partial") score += 10000;
  if (t.isConvertedToSale) score += 1000;
  if (t.dueDate) {
    const diff = t.dueDate - Date.now();
    if (diff <= 0) {
      score += 800;
      t.dueUrgency = "overdue";
    } else if (diff <= 86400000) {
      score += 600;
      t.dueUrgency = "urgent";
    } else if (diff <= 3 * 86400000) {
      score += 400;
      t.dueUrgency = "soon";
    } else {
      score += 200;
      t.dueUrgency = "scheduled";
    }
  } else {
    t.dueUrgency = "none";
  }
  score += Math.min(50, Math.max(0, t.clientOrdersCount)) * 10 + t.manualBoost;
  t.priorityScore = score;
}

function allRefs(): DocRef[] {
  return [
    ...quotations.map((q) => ({
      module: "quotations",
      kind: q.quotationType,
      id: q.id,
      icon: q.icon,
      title: q.title,
      subtitle: q.folio,
      updatedAt: q.updatedAt,
    })),
    ...sales.map((s) => ({
      module: "sales",
      kind: s.status,
      id: s.id,
      icon: s.icon,
      title: s.saleNoteFolio,
      subtitle: s.customerNameSnapshot ?? null,
      updatedAt: s.updatedAt,
    })),
    ...catalogItems.map((i) => ({
      module: "catalog",
      kind: "item",
      id: i.id,
      icon: i.icon,
      title: i.name,
      subtitle: i.itemKind,
      updatedAt: i.updatedAt,
    })),
    ...machines.map((m) => ({
      module: "catalog",
      kind: "machine",
      id: m.id,
      icon: m.icon,
      title: m.name,
      subtitle: "Máquina",
      updatedAt: m.updatedAt,
    })),
    ...rates.map((r) => ({
      module: "catalog",
      kind: "rate",
      id: r.id,
      icon: r.icon,
      title: r.name,
      subtitle: r.rateKind,
      updatedAt: r.updatedAt,
    })),
    ...contacts.map((c) => ({
      module: "contacts",
      kind: c.contactType,
      id: c.id,
      icon: c.icon,
      title: c.displayName,
      subtitle: c.phone ?? null,
      updatedAt: c.updatedAt,
    })),
    ...mockTasks
      .filter((t) => t.productionStatus !== "delivered" && t.productionStatus !== "cancelled")
      .map((t) => ({
        module: "tasks",
        kind: t.productionStatus,
        id: t.id,
        icon: t.icon,
        title: t.title,
        subtitle: t.sourceType,
        updatedAt: t.updatedAt,
      })),
  ];
}

export const mockTransport: IpcTransport = async <T>(
  cmd: string,
  args: Record<string, unknown> = {},
): Promise<T> => {
  switch (cmd) {
    case "app_bootstrap":
      return {
        dbPath: `C:\\Users\\Demo\\AppData\\Roaming\\com.pingu.cotization\\pingu.db (${MOCK_MARKER})`,
        onboardingCompleted: mockOnboardingCompleted,
        settings,
        units,
        recentDocs: allRefs().slice(0, 10),
      } as T;
    case "complete_onboarding": {
      const inp = (args.input ?? {}) as any;
      if (inp.businessName) {
        settings.name = String(inp.businessName).trim();
        settings.businessDisplayName = settings.name;
      }
      if (inp.deviceName) {
        const dname = String(inp.deviceName).trim();
        if (dname) {
          mockSyncConfig.currentDevice.name = dname;
          mockSyncConfig.devices[0].name = dname;
        }
      }
      if (inp.startClean) {
        quotations.splice(0, quotations.length);
        sales.splice(0, sales.length);
        contacts.splice(0, contacts.length);
        catalogItems.splice(0, catalogItems.length);
        machines.splice(0, machines.length);
        rates.splice(0, rates.length);
      }
      mockOnboardingCompleted = true;
      return {
        dbPath: `C:\\Users\\Demo\\AppData\\Roaming\\com.pingu.cotization\\pingu.db (${MOCK_MARKER})`,
        onboardingCompleted: true,
        settings,
        units,
        recentDocs: allRefs().slice(0, 10),
      } as T;
    }
    case "reset_local_database": {
      quotations.splice(0, quotations.length);
      sales.splice(0, sales.length);
      contacts.splice(0, contacts.length);
      catalogItems.splice(0, catalogItems.length);
      machines.splice(0, machines.length);
      rates.splice(0, rates.length);
      mockTasks.splice(0, mockTasks.length);
      mockDocFiles.splice(0, mockDocFiles.length);
      mockOnboardingCompleted = false;
      if (typeof window !== "undefined") {
        window.dispatchEvent(new CustomEvent("pingu:reset-onboarding"));
      }
      return undefined as T;
    }
    case "list_recent_docs": {
      const m = String(args.module || "");
      if (m === "files") {
        return mockDocFiles
          .map(enrichMockDocFile)
          .sort((a, b) => b.updatedAt - a.updatedAt)
          .slice(0, Number(args.limit || 5))
          .map((f) => ({
            module: "files",
            kind: f.quotationType || "file",
            id: f.documentId,
            icon: "📁",
            title: f.fileName,
            subtitle: `${f.documentFolio ?? f.documentId} · ${f.relativeFolder || "Raíz"}`,
            updatedAt: f.updatedAt,
          })) as T;
      }
      return allRefs()
        .filter((r) => r.module === m)
        .sort((a, b) => b.updatedAt - a.updatedAt)
        .slice(0, Number(args.limit || 5)) as T;
    }
    case "quick_find": {
      const q = String(args.query || "").trim().toLowerCase();
      const refs = allRefs();
      return (q
        ? refs.filter(
            (r) =>
              r.title.toLowerCase().includes(q) ||
              (r.subtitle && r.subtitle.toLowerCase().includes(q)),
          )
        : refs
      ).slice(0, 20) as T;
    }
    case "list_trash":
      return [...trash] as T;
    case "restore_doc":
      return undefined as T;
    case "get_settings":
      return settings as T;
    case "update_settings":
      settings = { ...settings, ...(args.input as any), updatedAt: Date.now() };
      return settings as T;
    case "list_units":
      return units as T;
    case "list_contacts":
      return contacts as T;
    case "get_contact":
      return (contacts.find((c) => c.id === args.id) ?? contacts[0]) as T;
    case "create_contact": {
      const inp = args.input as any;
      const c: ContactDetailDto = {
        id: `c-${Date.now()}`,
        contactType: inp.contactType || "customer",
        icon: inp.icon || "👤",
        displayName: inp.displayName || "Nuevo contacto",
        legalName: null,
        taxId: null,
        taxRegime: null,
        email: null,
        phone: null,
        address: null,
        notes: null,
        isActive: true,
        version: 1,
        createdAt: Date.now(),
        updatedAt: Date.now(),
        quotations: [],
        sales: [],
      };
      contacts.unshift(c);
      return c as T;
    }
    case "update_contact": {
      const idx = contacts.findIndex((c) => c.id === args.id);
      if (idx >= 0) {
        contacts[idx] = { ...contacts[idx], ...(args.input as any), updatedAt: Date.now() };
        return contacts[idx] as T;
      }
      return contacts[0] as T;
    }
    case "delete_contact":
      return undefined as T;
    case "list_catalog_items": {
      const k = args.kind as string | null;
      return (k ? catalogItems.filter((i) => i.itemKind === k) : catalogItems) as T;
    }
    case "get_catalog_item":
      return (catalogItems.find((i) => i.id === args.id) ?? catalogItems[0]) as T;
    case "create_catalog_item": {
      const inp = args.input as any;
      const item: CatalogItemDetailDto = {
        id: `item-${Date.now()}`,
        ...inp,
        icon: inp.icon || "📦",
        salePriceWithTaxScaled: inp.salePriceWithoutTaxScaled || 0,
        trackInventory: false,
        minStockScaled: 0,
        isActive: true,
        version: 1,
        createdAt: Date.now(),
        updatedAt: Date.now(),
        usedIn: [],
      };
      catalogItems.unshift(item);
      return item as T;
    }
    case "update_catalog_item": {
      const idx = catalogItems.findIndex((i) => i.id === args.id);
      if (idx >= 0) {
        catalogItems[idx] = { ...catalogItems[idx], ...(args.input as any), updatedAt: Date.now() };
        return catalogItems[idx] as T;
      }
      return catalogItems[0] as T;
    }
    case "delete_catalog_item":
      return undefined as T;
    case "catalog_unit_cost":
      return 2990 as T;
    case "list_machines":
      return machines as T;
    case "get_machine":
      return (machines.find((m) => m.id === args.id) ?? machines[0]) as T;
    case "create_machine": {
      const inp = args.input as any;
      const m: MachineDto = {
        id: `m-${Date.now()}`,
        icon: inp.icon || "🖨️",
        name: inp.name || "Nueva máquina",
        model: inp.model ?? null,
        powerWatts: inp.powerWatts || 150,
        kwhCostOverrideScaled: null,
        depreciationPerHourScaled: inp.depreciationPerHourScaled || 0,
        maintenancePerHourScaled: inp.maintenancePerHourScaled || 0,
        notes: null,
        isActive: true,
        version: 1,
        createdAt: Date.now(),
        updatedAt: Date.now(),
      };
      machines.unshift(m);
      return m as T;
    }
    case "update_machine": {
      const idx = machines.findIndex((m) => m.id === args.id);
      if (idx >= 0) {
        machines[idx] = { ...machines[idx], ...(args.input as any), updatedAt: Date.now() };
        return machines[idx] as T;
      }
      return machines[0] as T;
    }
    case "delete_machine":
      return undefined as T;
    case "list_rates":
      return rates as T;
    case "get_rate":
      return (rates.find((r) => r.id === args.id) ?? rates[0]) as T;
    case "create_rate": {
      const inp = args.input as any;
      const r: LaborRateDto = {
        id: `r-${Date.now()}`,
        icon: inp.icon || "🔧",
        ...inp,
        isActive: true,
        version: 1,
        createdAt: Date.now(),
        updatedAt: Date.now(),
      };
      rates.unshift(r);
      return r as T;
    }
    case "update_rate": {
      const idx = rates.findIndex((r) => r.id === args.id);
      if (idx >= 0) {
        rates[idx] = { ...rates[idx], ...(args.input as any), updatedAt: Date.now() };
        return rates[idx] as T;
      }
      return rates[0] as T;
    }
    case "delete_rate":
      return undefined as T;
    case "list_quotations": {
      const qt = args.quotationType ? String(args.quotationType) : null;
      return quotations
        .filter((q) => !qt || q.quotationType === qt)
        .map((q) => ({
          ...q,
          categoryName: q.categoryId
            ? (categories.find((c) => c.id === q.categoryId)?.name ?? q.categoryName ?? null)
            : null,
        })) as T;
    }
    case "get_quotation": {
      const found = quotations.find((q) => q.id === args.id) ?? quotations[0];
      return {
        ...found,
        categoryName: found.categoryId
          ? (categories.find((c) => c.id === found.categoryId)?.name ?? found.categoryName ?? null)
          : null,
      } as T;
    }
    case "create_quotation": {
      const qt = String(args.quotationType || "production") as any;
      const q: QuotationDoc = {
        ...quotations[0],
        id: `q-${Date.now()}`,
        folio: `COT-D01-00000${quotations.length + 1}`,
        quotationType: qt,
        icon: qt === "production" ? "🏭" : qt === "service" ? "🛠️" : "🛒",
        title: "Sin título",
        categoryId: null,
        categoryName: null,
        productLines: [],
        materials: [],
        supplies: [],
        laborLines: [],
        machineLines: [],
        externalServices: [],
        sales: [],
      };
      quotations.unshift(q);
      return q as T;
    }
    case "calc_quotation": {
      const d = args.draft as QuotationDraft;
      const match = quotations.find((q) => q.id === d?.id) ?? quotations[0];
      return {
        productLines: [],
        materialLineCosts: match.materials.map((m) => m.lineCostTotalScaled),
        supplyLineCosts: match.supplies.map((s) => s.lineCostTotalScaled),
        laborLineTotals: match.laborLines.map((l) => l.lineTotalScaled),
        machineLines: match.machineLines.map((m) => ({
          energyCostScaled: m.energyCostScaled,
          wearCostScaled: m.wearCostScaled,
          lineCostTotalScaled: m.lineCostTotalScaled,
        })),
        externalServiceCosts: match.externalServices.map((e) => e.lineCostTotalScaled),
        productsSubtotalScaled: match.productsSubtotalScaled,
        materialsCostScaled: match.materialsCostScaled,
        suppliesCostScaled: match.suppliesCostScaled,
        laborCostScaled: match.laborCostScaled,
        machineEnergyCostScaled: match.machineEnergyCostScaled,
        machineWearCostScaled: match.machineWearCostScaled,
        externalServicesCostScaled: match.externalServicesCostScaled,
        directCostTotalScaled: match.directCostTotalScaled,
        profitAmountScaled: match.profitAmountScaled,
        effectiveMarginBps: match.effectiveMarginBps,
        subtotalBeforeDiscScaled: match.subtotalBeforeDiscScaled,
        discountTotalScaled: match.discountTotalScaled,
        calculatedTotalWithTaxScaled: match.calculatedTotalWithTaxScaled,
        roundingAdjustmentScaled: match.roundingAdjustmentScaled,
        subtotalWithoutTaxScaled: match.subtotalWithoutTaxScaled,
        taxTotalScaled: match.taxTotalScaled,
        totalWithTaxScaled: match.totalWithTaxScaled,
        unitCostScaled: match.unitCostScaled,
        unitPriceWithoutTaxScaled: match.unitPriceWithoutTaxScaled,
        unitPriceWithTaxScaled: match.unitPriceWithTaxScaled,
      } as T;
    }
    case "save_quotation": {
      const draft = args.draft as QuotationDraft;
      const idx = quotations.findIndex((q) => q.id === draft.id);
      if (idx >= 0) {
        const catId = draft.categoryId ?? null;
        const catName = catId
          ? (categories.find((c) => c.id === catId)?.name ?? null)
          : null;
        const contactId = draft.contactId ?? null;
        const contactName = contactId
          ? (contacts.find((c) => c.id === contactId)?.displayName ?? null)
          : null;
        quotations[idx] = {
          ...quotations[idx],
          title: draft.title,
          icon: draft.icon || quotations[idx].icon,
          description: draft.description ?? null,
          quotationType: draft.quotationType,
          status: draft.status,
          categoryId: catId,
          categoryName: catName,
          contactId,
          contactName,
          isTemplate: draft.isTemplate,
          imagePath: draft.imagePath ?? null,
          updatedAt: Date.now(),
        };
        return quotations[idx] as T;
      }
      return quotations[0] as T;
    }
    case "duplicate_quotation": {
      const src = quotations.find((q) => q.id === args.id) ?? quotations[0];
      const copy: QuotationDoc = {
        ...src,
        id: `q-${Date.now()}`,
        folio: `COT-D01-00000${quotations.length + 1}`,
        title: `${src.title} (copia)`,
        status: "draft",
        sales: [],
        updatedAt: Date.now(),
      };
      quotations.unshift(copy);
      return copy as T;
    }
    case "delete_quotation":
      return undefined as T;
    case "publish_quotation_as_product":
      return quotations[0] as T;
    case "list_quotation_categories":
      return [...categories].sort((a, b) => a.name.localeCompare(b.name)) as T;
    case "create_quotation_category": {
      const name = String(args.name || "").trim();
      const existing = categories.find(
        (c) => c.name.toLowerCase() === name.toLowerCase(),
      );
      if (existing) return existing as T;
      const cat: CategoryDto = {
        id: `cat-${Date.now()}`,
        name: name || "Sin nombre",
        appliesTo: String(args.appliesTo || "quotation"),
        updatedAt: Date.now(),
      };
      categories.push(cat);
      return cat as T;
    }
    case "delete_quotation_category": {
      const id = String(args.id || "");
      const idx = categories.findIndex((c) => c.id === id);
      if (idx >= 0) categories.splice(idx, 1);
      for (const q of quotations) {
        if (q.categoryId === id) {
          q.categoryId = null;
          q.categoryName = null;
        }
      }
      return undefined as T;
    }
    case "list_sales":
      return sales as T;
    case "get_sale":
      return (sales.find((s) => s.id === args.id) ?? sales[0]) as T;
    case "create_sale_from_quotation":
      return sales[0] as T;
    case "add_sale_item_from_quotation":
      return sales[0] as T;
    case "add_sale_payment":
      return sales[0] as T;
    case "update_sale_meta": {
      const s = sales.find((x) => x.id === args.saleId) ?? sales[0];
      const upd = (args.upd ?? {}) as Record<string, any>;
      if (upd.clearImage) s.imagePath = null;
      else if (upd.imagePath !== undefined) s.imagePath = upd.imagePath;
      return s as T;
    }
    case "attachment_save": {
      const bytes = (args.bytes as number[]) ?? [];
      const ext = String(args.ext || "webp");
      const key = `attachments/mock-${Date.now()}-${bytes.length}.${ext}`;
      let bin = "";
      for (const b of bytes) bin += String.fromCharCode(b);
      const mime = ext === "jpg" ? "image/jpeg" : `image/${ext}`;
      mockAttachments.set(key, `data:${mime};base64,${btoa(bin)}`);
      return key as T;
    }
    case "attachment_read_data_url": {
      const rel = String(args.relPath || "");
      return (mockAttachments.get(rel) ?? null) as T;
    }
    case "delete_sale":
      return undefined as T;
    case "sales_summary":
      return {
        revenueWithoutTaxScaled: 3189656,
        taxTotalScaled: 510344,
        revenueWithTaxScaled: 3700000,
        grossProfitScaled: 1619940,
        receivablesScaled: 2700000,
        count: 1,
      } as T;
    case "get_sync_config":
      return mockSyncConfig as T;
    case "update_sync_config": {
      const inp = args.input as any;
      mockSyncConfig = {
        ...mockSyncConfig,
        syncMode: inp.syncMode,
        syncProvider: inp.syncProvider ?? mockSyncConfig.syncProvider,
        cloudEndpoint: inp.cloudEndpoint ?? null,
        hasToken: inp.keepExistingToken ? mockSyncConfig.hasToken : Boolean(inp.syncToken),
        s3Bucket: inp.s3Bucket !== undefined ? (inp.s3Bucket ?? null) : mockSyncConfig.s3Bucket,
        s3Region: inp.s3Region || mockSyncConfig.s3Region || "auto",
        s3Prefix: (inp.s3Prefix || "").replace(/^\/+|\/+$/g, "") || "pingu-sync",
        s3AccessKey:
          inp.s3AccessKey !== undefined ? (inp.s3AccessKey ?? null) : mockSyncConfig.s3AccessKey,
        hasS3SecretKey: inp.keepExistingS3Secret
          ? mockSyncConfig.hasS3SecretKey
          : Boolean(inp.s3SecretKey),
        autoSyncIntervalSecs: inp.autoSyncIntervalSecs ?? 30,
      };
      settings.syncMode = inp.syncMode;
      return mockSyncConfig as T;
    }
    case "rename_current_device": {
      const name = String(args.name || "").trim() || mockSyncConfig.currentDevice.name;
      mockSyncConfig.currentDevice.name = name;
      mockSyncConfig.devices[0].name = name;
      return mockSyncConfig.currentDevice as T;
    }
    case "get_sync_status":
      return {
        syncMode: mockSyncConfig.syncMode,
        isSyncing: false,
        pendingCount: 0,
        openConflictsCount: 0,
        lastSuccessfulSyncAt: mockSyncConfig.syncMode === "hybrid_cloud" ? Date.now() : null,
        lastError: null,
        currentDeviceName: mockSyncConfig.currentDevice.name,
        currentDeviceShortCode: mockSyncConfig.currentDevice.shortCode,
      } as T;
    case "sync_test_connection":
      return undefined as T;
    case "sync_list_s3_workspaces":
      return [
        {
          workspaceId: mockSyncConfig.workspaceId,
          name: settings.businessDisplayName || settings.name,
          deviceCount: mockSyncConfig.devices.length,
          updatedAt: Date.now(),
        },
      ] as T;
    case "sync_now":
    case "sync_enqueue_full_workspace":
    case "sync_join_workspace":
      mockOnboardingCompleted = true;
      return {
        pushed: 0,
        pulled: 0,
        conflicts: 0,
        blobsUploaded: 0,
        blobsDownloaded: 0,
        status: {
          syncMode: mockSyncConfig.syncMode,
          isSyncing: false,
          pendingCount: 0,
          openConflictsCount: 0,
          lastSuccessfulSyncAt: Date.now(),
          lastError: null,
          currentDeviceName: mockSyncConfig.currentDevice.name,
          currentDeviceShortCode: mockSyncConfig.currentDevice.shortCode,
        },
      } as T;
    case "list_sync_conflicts":
      return [] as T;
    case "resolve_sync_conflict":
      return {
        syncMode: mockSyncConfig.syncMode,
        isSyncing: false,
        pendingCount: 0,
        openConflictsCount: 0,
        lastSuccessfulSyncAt: Date.now(),
        lastError: null,
        currentDeviceName: mockSyncConfig.currentDevice.name,
        currentDeviceShortCode: mockSyncConfig.currentDevice.shortCode,
      } as T;
    case "list_tasks": {
      const inc = Boolean(args.includeClosed);
      return mockTasks
        .filter((t) => inc || (t.productionStatus !== "delivered" && t.productionStatus !== "cancelled"))
        .sort((a, b) => b.priorityScore - a.priorityScore) as T;
    }
    case "get_task":
      return (mockTasks.find((t) => t.id === args.id) ?? mockTasks[0]) as T;
    case "create_task": {
      const inp = (args.input ?? {}) as any;
      const t: ProductionTaskDto = {
        id: `task-${Date.now()}`,
        icon: inp.saleId ? "🧾" : inp.quotationId ? "🏭" : "📋",
        title: inp.title || "Pedido en cola",
        notes: inp.notes ?? null,
        contactId: inp.contactId ?? null,
        contactName: contacts.find((c) => c.id === inp.contactId)?.displayName ?? null,
        clientOrdersCount: inp.contactId ? 1 : 0,
        quotationId: inp.quotationId ?? null,
        saleId: inp.saleId ?? null,
        sourceType: inp.saleId ? "sale" : inp.quotationId ? "quotation" : "manual",
        isConvertedToSale: Boolean(inp.saleId),
        hasPayment: false,
        paymentState: "unpaid",
        paidTotalScaled: 0,
        totalWithTaxScaled: 0,
        dueDate: inp.dueDate ?? null,
        dueUrgency: "none",
        productionStatus: "pending",
        isPinned: Boolean(inp.isPinned),
        manualBoost: 0,
        priorityScore: 0,
        version: 1,
        createdAt: Date.now(),
        updatedAt: Date.now(),
      };
      computeMockPriority(t);
      mockTasks.unshift(t);
      return t as T;
    }
    case "update_task": {
      const idx = mockTasks.findIndex((t) => t.id === args.id);
      if (idx >= 0) {
        const inp = (args.input ?? {}) as any;
        const cur = { ...mockTasks[idx], ...inp, updatedAt: Date.now() };
        if (inp.clearContact) {
          cur.contactId = null;
          cur.contactName = null;
        }
        if (inp.clearDueDate) cur.dueDate = null;
        computeMockPriority(cur);
        mockTasks[idx] = cur;
        return cur as T;
      }
      return mockTasks[0] as T;
    }
    case "delete_task": {
      const idx = mockTasks.findIndex((t) => t.id === args.id);
      if (idx >= 0) mockTasks.splice(idx, 1);
      return undefined as T;
    }
    case "tasks_summary": {
      const active = mockTasks.filter(
        (t) => t.productionStatus !== "delivered" && t.productionStatus !== "cancelled",
      );
      return {
        totalActive: active.length,
        paidCount: active.filter((t) => t.hasPayment).length,
        inProgressCount: active.filter((t) => t.productionStatus === "in_progress").length,
        overdueOrUrgentCount: active.filter(
          (t) => t.dueUrgency === "overdue" || t.dueUrgency === "urgent",
        ).length,
        quotationCount: active.filter((t) => !t.isConvertedToSale && t.quotationId).length,
        saleCount: active.filter((t) => t.isConvertedToSale).length,
      } as T;
    }
    case "convert_task_to_sale": {
      const idx = mockTasks.findIndex((t) => t.id === args.id);
      if (idx >= 0) {
        mockTasks[idx].saleId = sales[0]?.id ?? "s-1";
        mockTasks[idx].sourceType = "sale";
        mockTasks[idx].isConvertedToSale = true;
        computeMockPriority(mockTasks[idx]);
        return mockTasks[idx] as T;
      }
      return mockTasks[0] as T;
    }
    case "list_document_files":
      return filterMockDocFiles(args.filter as FileFilterInput | null) as T;
    case "files_summary": {
      const all = filterMockDocFiles();
      const docs = new Set(all.map((f) => `${f.moduleCode}:${f.documentId}`));
      const summary: FilesSummaryDto = {
        totalFiles: all.length,
        totalBytes: all.reduce((s, f) => s + f.sizeBytes, 0),
        syncedCount: all.filter((f) => f.transferStatus === "synced").length,
        pendingUploadCount: all.filter((f) => f.transferStatus === "pending_upload").length,
        cloudOnlyCount: all.filter((f) => f.transferStatus === "pending_download").length,
        linkedDocumentsCount: docs.size,
      };
      return summary as T;
    }
    case "save_document_file": {
      const inp = args.input as SaveDocumentFileInput;
      const folder = (inp.relativeFolder ?? "")
        .replace(/\\/g, "/")
        .replace(/^\/+|\/+$/g, "");
      const id = `df-${Date.now()}-${Math.floor(Math.random() * 1000)}`;
      const mime = inp.mimeType || "application/octet-stream";
      const approxBytes = Math.floor((inp.bytesBase64.length * 3) / 4);
      const entry: DocumentFileDto = enrichMockDocFile({
        id,
        moduleCode: inp.moduleCode,
        documentId: inp.documentId,
        documentTitle: "Cotización",
        relativeFolder: folder,
        fileName: inp.fileName,
        mimeType: mime,
        sizeBytes: approxBytes,
        sha256Hash: `mock-${id}`,
        localRelPath: `${inp.moduleCode}/${inp.documentId}/${folder ? folder + "/" : ""}${inp.fileName}`,
        localExists: true,
        cloudKeyHint: "",
        transferStatus: "pending_upload",
        notes: inp.notes ?? null,
        createdAt: Date.now(),
        updatedAt: Date.now(),
      });
      mockDocFiles.unshift(entry);
      mockDocFilePayloads.set(id, `data:${mime};base64,${inp.bytesBase64}`);
      return entry as T;
    }
    case "delete_document_file": {
      const idx = mockDocFiles.findIndex((f) => f.id === args.fileId);
      if (idx >= 0) mockDocFiles.splice(idx, 1);
      mockDocFilePayloads.delete(String(args.fileId || ""));
      return undefined as T;
    }
    case "upload_document_file": {
      const idx = mockDocFiles.findIndex((f) => f.id === args.fileId);
      if (idx >= 0) {
        mockDocFiles[idx] = {
          ...mockDocFiles[idx],
          transferStatus: "synced",
          updatedAt: Date.now(),
        };
        return enrichMockDocFile(mockDocFiles[idx]) as T;
      }
      throw new Error("Archivo no encontrado");
    }
    case "download_document_file": {
      const idx = mockDocFiles.findIndex((f) => f.id === args.fileId);
      if (idx >= 0) {
        mockDocFiles[idx] = {
          ...mockDocFiles[idx],
          localExists: true,
          transferStatus: "synced",
          updatedAt: Date.now(),
        };
        return enrichMockDocFile(mockDocFiles[idx]) as T;
      }
      throw new Error("Archivo no encontrado");
    }
    case "open_document_file":
      return undefined as T;
    case "open_document_folder":
      return `project_files/${args.moduleCode}/${args.documentId}` as T;
    case "read_document_file_data_url":
      return (mockDocFilePayloads.get(String(args.fileId || "")) ?? null) as T;
    default:
      throw new Error(`Unknown mock command: ${cmd}`);
  }
};

export type RoundingMode = "none" | "nearest" | "ceil" | "floor";
export type RoundingTarget =
  | "with_tax"
  | "without_tax"
  | "unit_with_tax"
  | "unit_without_tax";

export interface DocRef {
  module: string;
  kind?: string | null;
  id: string;
  icon: string;
  title: string;
  subtitle?: string | null;
  updatedAt: number;
}

export interface TrashItemDto {
  module: string;
  kind?: string | null;
  id: string;
  icon: string;
  title: string;
  subtitle?: string | null;
  deletedAt: number;
}

export interface UnitDto {
  id: string;
  code: string;
  name: string;
  dimension: "mass" | "volume" | "length" | "time" | "area" | "count";
  toBaseFactorScaled: number;
}

export interface WorkspaceSettingsDto {
  id: string;
  name: string;
  businessDisplayName?: string | null;
  taxId?: string | null;
  phone?: string | null;
  address?: string | null;
  baseCurrency: string;
  electricityKwhCostScaled: number;
  defaultWasteBps: number;
  defaultTaxRateBps: number;
  defaultProfitMarginBps: number;
  defaultRoundingMode: RoundingMode;
  defaultRoundingStepScaled: number;
  defaultRoundingTarget: RoundingTarget;
  noteFooterText?: string | null;
  syncMode: string;
  version: number;
  updatedAt: number;
}

export interface UpdateSettingsInput {
  businessDisplayName?: string | null;
  taxId?: string | null;
  phone?: string | null;
  address?: string | null;
  baseCurrency: string;
  electricityKwhCostScaled: number;
  defaultWasteBps: number;
  defaultTaxRateBps: number;
  defaultProfitMarginBps: number;
  defaultRoundingMode: RoundingMode;
  defaultRoundingStepScaled: number;
  defaultRoundingTarget: RoundingTarget;
  noteFooterText?: string | null;
}

export interface AppBootstrapDto {
  dbPath: string;
  onboardingCompleted: boolean;
  settings: WorkspaceSettingsDto;
  units: UnitDto[];
  recentDocs: DocRef[];
}

export interface CompleteOnboardingInput {
  businessName?: string | null;
  deviceName?: string | null;
  startClean?: boolean;
}

export interface RemoteWorkspaceSummaryDto {
  workspaceId: string;
  name: string;
  deviceCount: number;
  updatedAt: number;
}

export type ContactType = "customer" | "supplier" | "both";

export interface ContactDto {
  id: string;
  contactType: ContactType;
  icon: string;
  displayName: string;
  legalName?: string | null;
  taxId?: string | null;
  taxRegime?: string | null;
  email?: string | null;
  phone?: string | null;
  address?: string | null;
  notes?: string | null;
  isActive: boolean;
  version: number;
  createdAt: number;
  updatedAt: number;
}

export interface ContactDetailDto extends ContactDto {
  quotations: DocRef[];
  sales: DocRef[];
}

export interface ContactInput {
  contactType: ContactType;
  icon?: string | null;
  displayName: string;
  legalName?: string | null;
  taxId?: string | null;
  taxRegime?: string | null;
  email?: string | null;
  phone?: string | null;
  address?: string | null;
  notes?: string | null;
  isActive?: boolean;
}

export type CatalogItemKind = "product" | "material" | "supply" | "service";
export type PricingMode = "fixed_price" | "cost_plus_margin";

export interface CatalogItemDto {
  id: string;
  itemKind: CatalogItemKind;
  icon: string;
  sku?: string | null;
  barcode?: string | null;
  name: string;
  description?: string | null;
  supplierContactId?: string | null;
  purchaseUnitId: string;
  purchasePackQtyScaled: number;
  purchaseCostScaled: number;
  defaultUsageUnitId: string;
  pricingMode: PricingMode;
  defaultProfitMarginBps: number;
  taxRateBps: number;
  salePriceWithoutTaxScaled: number;
  salePriceWithTaxScaled: number;
  sourceQuotationId?: string | null;
  trackInventory: boolean;
  minStockScaled: number;
  isActive: boolean;
  version: number;
  createdAt: number;
  updatedAt: number;
}

export interface CatalogItemDetailDto extends CatalogItemDto {
  usedIn: DocRef[];
}

export interface CatalogItemInput {
  itemKind: CatalogItemKind;
  icon?: string | null;
  sku?: string | null;
  barcode?: string | null;
  name: string;
  description?: string | null;
  supplierContactId?: string | null;
  purchaseUnitId: string;
  purchasePackQtyScaled: number;
  purchaseCostScaled: number;
  defaultUsageUnitId: string;
  pricingMode: PricingMode;
  defaultProfitMarginBps: number;
  taxRateBps: number;
  salePriceWithoutTaxScaled: number;
  trackInventory?: boolean;
  minStockScaled?: number;
  isActive?: boolean;
}

export interface MachineDto {
  id: string;
  icon: string;
  name: string;
  model?: string | null;
  powerWatts: number;
  kwhCostOverrideScaled?: number | null;
  depreciationPerHourScaled: number;
  maintenancePerHourScaled: number;
  notes?: string | null;
  isActive: boolean;
  version: number;
  createdAt: number;
  updatedAt: number;
}

export interface MachineInput {
  icon?: string | null;
  name: string;
  model?: string | null;
  powerWatts: number;
  kwhCostOverrideScaled?: number | null;
  depreciationPerHourScaled: number;
  maintenancePerHourScaled: number;
  notes?: string | null;
  isActive?: boolean;
}

export type RateKind = "labor" | "post_process" | "service_task";
export type BillingMode = "hourly" | "fixed";

export interface LaborRateDto {
  id: string;
  rateKind: RateKind;
  icon: string;
  name: string;
  billingMode: BillingMode;
  rateCostScaled: number;
  defaultPriceScaled: number;
  notes?: string | null;
  isActive: boolean;
  version: number;
  createdAt: number;
  updatedAt: number;
}

export interface LaborRateInput {
  rateKind: RateKind;
  icon?: string | null;
  name: string;
  billingMode: BillingMode;
  rateCostScaled: number;
  defaultPriceScaled: number;
  notes?: string | null;
  isActive?: boolean;
}

export type QuotationType = "product_sale" | "production" | "service";
export type QuotationStatus = "draft" | "ready" | "sent" | "archived";

export interface CategoryDto {
  id: string;
  name: string;
  appliesTo: string;
  updatedAt: number;
}

export interface QuotationSummaryDto {
  id: string;
  folio: string;
  quotationType: QuotationType;
  icon: string;
  title: string;
  categoryId?: string | null;
  categoryName?: string | null;
  contactId?: string | null;
  contactName?: string | null;
  isTemplate: boolean;
  status: QuotationStatus;
  batchQtyScaled: number;
  batchUnitLabel: string;
  subtotalWithoutTaxScaled: number;
  taxTotalScaled: number;
  totalWithTaxScaled: number;
  unitPriceWithTaxScaled: number;
  profitAmountScaled: number;
  updatedAt: number;
}

export interface QuotationProductLineDto {
  id: string;
  lineOrder: number;
  catalogItemId?: string | null;
  description: string;
  qtyScaled: number;
  unitCostSnapshot: number;
  taxRateBps: number;
  unitPriceWithoutTaxScaled: number;
  unitPriceWithTaxScaled: number;
  discountBps: number;
  lineSubtotalWithoutTaxScaled: number;
  lineTaxScaled: number;
  lineTotalWithTaxScaled: number;
}

export interface QuotationMaterialDto {
  id: string;
  lineOrder: number;
  catalogItemId?: string | null;
  nameSnapshot: string;
  usageUnitId: string;
  qtyUsedScaled: number;
  wasteBps: number;
  unitCostInUsageUnitScaled: number;
  lineCostTotalScaled: number;
}

export interface QuotationSupplyDto {
  id: string;
  lineOrder: number;
  catalogItemId?: string | null;
  nameSnapshot: string;
  usageUnitId: string;
  qtyUsedScaled: number;
  unitCostScaled: number;
  lineCostTotalScaled: number;
}

export interface QuotationLaborLineDto {
  id: string;
  lineOrder: number;
  rateId?: string | null;
  description: string;
  billingMode: BillingMode;
  durationMinutes: number;
  qtyScaled: number;
  unitRateScaled: number;
  lineTotalScaled: number;
}

export interface QuotationMachineLineDto {
  id: string;
  lineOrder: number;
  machineId?: string | null;
  machineNameSnapshot: string;
  usageMinutes: number;
  powerWattsSnapshot: number;
  kwhCostSnapshotScaled: number;
  depreciationPerHourScaled: number;
  maintenancePerHourScaled: number;
  energyCostScaled: number;
  wearCostScaled: number;
  lineCostTotalScaled: number;
}

export interface QuotationExternalServiceDto {
  id: string;
  lineOrder: number;
  rateId?: string | null;
  supplierContactId?: string | null;
  description: string;
  qtyScaled: number;
  unitCostScaled: number;
  lineCostTotalScaled: number;
}

export interface QuotationDoc {
  id: string;
  folio: string;
  quotationType: QuotationType;
  icon: string;
  title: string;
  description?: string | null;
  categoryId?: string | null;
  categoryName?: string | null;
  contactId?: string | null;
  contactName?: string | null;
  isTemplate: boolean;
  status: QuotationStatus;
  batchQtyScaled: number;
  batchUnitLabel: string;
  productsSubtotalScaled: number;
  materialsCostScaled: number;
  suppliesCostScaled: number;
  laborCostScaled: number;
  machineEnergyCostScaled: number;
  machineWearCostScaled: number;
  externalServicesCostScaled: number;
  directCostTotalScaled: number;
  profitMarginBps: number;
  effectiveMarginBps: number;
  profitAmountScaled: number;
  subtotalBeforeDiscScaled: number;
  discountTotalScaled: number;
  taxRateBps: number;
  roundingMode: RoundingMode;
  roundingStepScaled: number;
  roundingTarget: RoundingTarget;
  calculatedTotalWithTaxScaled: number;
  roundingAdjustmentScaled: number;
  subtotalWithoutTaxScaled: number;
  taxTotalScaled: number;
  totalWithTaxScaled: number;
  unitCostScaled: number;
  unitPriceWithoutTaxScaled: number;
  unitPriceWithTaxScaled: number;
  publishedCatalogItemId?: string | null;
  publishedProductName?: string | null;
  validUntil?: number | null;
  termsAndNotes?: string | null;
  internalNotes?: string | null;
  imagePath?: string | null;
  version: number;
  createdAt: number;
  updatedAt: number;
  productLines: QuotationProductLineDto[];
  materials: QuotationMaterialDto[];
  supplies: QuotationSupplyDto[];
  laborLines: QuotationLaborLineDto[];
  machineLines: QuotationMachineLineDto[];
  externalServices: QuotationExternalServiceDto[];
  sales: DocRef[];
}

export interface QuotationProductLineDraft {
  id?: string | null;
  catalogItemId?: string | null;
  description: string;
  qtyScaled: number;
  unitCostSnapshot: number;
  taxRateBps: number;
  unitPriceWithoutTaxScaled: number;
  discountBps: number;
}

export interface QuotationMaterialDraft {
  id?: string | null;
  catalogItemId?: string | null;
  nameSnapshot: string;
  usageUnitId: string;
  qtyUsedScaled: number;
  wasteBps: number;
  unitCostInUsageUnitScaled: number;
}

export interface QuotationSupplyDraft {
  id?: string | null;
  catalogItemId?: string | null;
  nameSnapshot: string;
  usageUnitId: string;
  qtyUsedScaled: number;
  unitCostScaled: number;
}

export interface QuotationLaborLineDraft {
  id?: string | null;
  rateId?: string | null;
  description: string;
  billingMode: BillingMode;
  durationMinutes: number;
  qtyScaled: number;
  unitRateScaled: number;
}

export interface QuotationMachineLineDraft {
  id?: string | null;
  machineId?: string | null;
  machineNameSnapshot: string;
  usageMinutes: number;
  powerWattsSnapshot: number;
  kwhCostSnapshotScaled: number;
  depreciationPerHourScaled: number;
  maintenancePerHourScaled: number;
}

export interface QuotationExternalServiceDraft {
  id?: string | null;
  rateId?: string | null;
  supplierContactId?: string | null;
  description: string;
  qtyScaled: number;
  unitCostScaled: number;
}

export interface QuotationDraft {
  id: string;
  quotationType: QuotationType;
  icon?: string | null;
  title: string;
  description?: string | null;
  categoryId?: string | null;
  contactId?: string | null;
  isTemplate: boolean;
  status: QuotationStatus;
  batchQtyScaled: number;
  batchUnitLabel: string;
  profitMarginBps: number;
  taxRateBps: number;
  roundingMode: RoundingMode;
  roundingStepScaled: number;
  roundingTarget: RoundingTarget;
  validUntil?: number | null;
  termsAndNotes?: string | null;
  internalNotes?: string | null;
  imagePath?: string | null;
  productLines: QuotationProductLineDraft[];
  materials: QuotationMaterialDraft[];
  supplies: QuotationSupplyDraft[];
  laborLines: QuotationLaborLineDraft[];
  machineLines: QuotationMachineLineDraft[];
  externalServices: QuotationExternalServiceDraft[];
}

export interface CalcProductLineOutput {
  unitPriceWithTaxScaled: number;
  lineSubtotalWithoutTaxScaled: number;
  lineTaxScaled: number;
  lineTotalWithTaxScaled: number;
  lineCostTotalScaled: number;
  lineDiscountScaled: number;
}

export interface CalcMachineLineOutput {
  energyCostScaled: number;
  wearCostScaled: number;
  lineCostTotalScaled: number;
}

export interface CalcResult {
  productLines: CalcProductLineOutput[];
  materialLineCosts: number[];
  supplyLineCosts: number[];
  laborLineTotals: number[];
  machineLines: CalcMachineLineOutput[];
  externalServiceCosts: number[];
  productsSubtotalScaled: number;
  materialsCostScaled: number;
  suppliesCostScaled: number;
  laborCostScaled: number;
  machineEnergyCostScaled: number;
  machineWearCostScaled: number;
  externalServicesCostScaled: number;
  directCostTotalScaled: number;
  profitAmountScaled: number;
  effectiveMarginBps: number;
  subtotalBeforeDiscScaled: number;
  discountTotalScaled: number;
  calculatedTotalWithTaxScaled: number;
  roundingAdjustmentScaled: number;
  subtotalWithoutTaxScaled: number;
  taxTotalScaled: number;
  totalWithTaxScaled: number;
  unitCostScaled: number;
  unitPriceWithoutTaxScaled: number;
  unitPriceWithTaxScaled: number;
}

export type SaleStatus = "open" | "partial_paid" | "paid" | "delivered" | "cancelled";
export type InvoicingStatus = "not_invoiced" | "pending_invoice" | "invoiced";
export type PaymentMethod = "cash" | "transfer" | "card" | "other";

export interface SaleSummaryDto {
  id: string;
  saleNoteFolio: string;
  icon: string;
  contactId?: string | null;
  customerNameSnapshot?: string | null;
  saleDate: number;
  status: SaleStatus;
  invoicingStatus: InvoicingStatus;
  totalCostScaled: number;
  subtotalWithoutTaxScaled: number;
  taxTotalScaled: number;
  totalWithTaxScaled: number;
  grossProfitScaled: number;
  paidTotalScaled: number;
  balanceDueScaled: number;
  updatedAt: number;
}

export interface SaleItemDto {
  id: string;
  lineOrder: number;
  sourceType: string;
  quotationId?: string | null;
  quotationRef?: DocRef | null;
  quotationTypeSnapshot?: string | null;
  catalogItemId?: string | null;
  description: string;
  qtyScaled: number;
  unitCostSnapshotScaled: number;
  taxRateBps: number;
  unitPriceWithoutTaxScaled: number;
  unitPriceWithTaxScaled: number;
  discountBps: number;
  lineCostTotalScaled: number;
  lineSubtotalWithoutTaxScaled: number;
  lineTaxScaled: number;
  lineTotalWithTaxScaled: number;
  lineProfitScaled: number;
}

export interface SalePaymentDto {
  id: string;
  paymentDirection: string;
  paymentMethod: PaymentMethod;
  amountScaled: number;
  referenceNumber?: string | null;
  paidAt: number;
  notes?: string | null;
}

export interface SaleDoc {
  id: string;
  saleNoteFolio: string;
  icon: string;
  contactId?: string | null;
  customerNameSnapshot?: string | null;
  saleDate: number;
  status: SaleStatus;
  totalCostScaled: number;
  subtotalWithoutTaxScaled: number;
  discountTotalScaled: number;
  taxTotalScaled: number;
  roundingAdjustmentScaled: number;
  totalWithTaxScaled: number;
  grossProfitScaled: number;
  effectiveMarginBps: number;
  paidTotalScaled: number;
  balanceDueScaled: number;
  invoicingStatus: InvoicingStatus;
  externalInvoiceRef?: string | null;
  notesForCustomer?: string | null;
  internalNotes?: string | null;
  imagePath?: string | null;
  version: number;
  createdAt: number;
  updatedAt: number;
  items: SaleItemDto[];
  payments: SalePaymentDto[];
}

export interface SaleMetaUpdate {
  icon?: string | null;
  status?: SaleStatus | null;
  invoicingStatus?: InvoicingStatus | null;
  contactId?: string | null;
  clearContact?: boolean;
  notesForCustomer?: string | null;
  internalNotes?: string | null;
  imagePath?: string | null;
  clearImage?: boolean;
}

export interface SalesKpiSummaryDto {
  revenueWithoutTaxScaled: number;
  taxTotalScaled: number;
  revenueWithTaxScaled: number;
  grossProfitScaled: number;
  receivablesScaled: number;
  count: number;
}

export interface DeviceInfoDto {
  id: string;
  workspaceId: string;
  shortCode: string;
  name: string;
  platform: string;
  isCurrent: boolean;
  lastSeenAt: number;
  createdAt: number;
}

export type SyncProvider = "s3" | "gateway";

export interface SyncConfigDto {
  workspaceId: string;
  syncMode: "local_only" | "hybrid_cloud";
  syncProvider: SyncProvider;
  cloudEndpoint?: string | null;
  hasToken: boolean;
  s3Bucket?: string | null;
  s3Region: string;
  s3Prefix: string;
  s3AccessKey?: string | null;
  hasS3SecretKey: boolean;
  autoSyncIntervalSecs: number;
  currentDevice: DeviceInfoDto;
  devices: DeviceInfoDto[];
}

export interface UpdateSyncConfigInput {
  syncMode: "local_only" | "hybrid_cloud";
  syncProvider?: SyncProvider;
  cloudEndpoint?: string | null;
  syncToken?: string | null;
  keepExistingToken?: boolean;
  s3Bucket?: string | null;
  s3Region?: string | null;
  s3Prefix?: string | null;
  s3AccessKey?: string | null;
  s3SecretKey?: string | null;
  keepExistingS3Secret?: boolean;
  autoSyncIntervalSecs?: number;
}

export interface TestSyncConnectionInput {
  syncProvider?: SyncProvider;
  cloudEndpoint?: string | null;
  syncToken?: string | null;
  s3Bucket?: string | null;
  s3Region?: string | null;
  s3Prefix?: string | null;
  s3AccessKey?: string | null;
  s3SecretKey?: string | null;
}

export interface JoinWorkspaceInput {
  targetWorkspaceId: string;
  syncProvider?: SyncProvider;
  cloudEndpoint: string;
  syncToken?: string | null;
  s3Bucket?: string | null;
  s3Region?: string | null;
  s3Prefix?: string | null;
  s3AccessKey?: string | null;
  s3SecretKey?: string | null;
  autoSyncIntervalSecs?: number;
}

export interface SyncStatusDto {
  syncMode: "local_only" | "hybrid_cloud";
  isSyncing: boolean;
  pendingCount: number;
  openConflictsCount: number;
  lastSuccessfulSyncAt?: number | null;
  lastError?: string | null;
  currentDeviceName: string;
  currentDeviceShortCode: string;
}

export interface SyncConflictDto {
  id: string;
  tableName: string;
  recordId: string;
  localPayloadJson: string;
  remotePayloadJson: string;
  localHlc: string;
  remoteHlc: string;
  conflictReason: string;
  createdAt: number;
}

export interface SyncRunReport {
  pushed: number;
  pulled: number;
  conflicts: number;
  blobsUploaded: number;
  blobsDownloaded: number;
  status: SyncStatusDto;
}

// ---------- Production Tasks (mod-tasks) ----------

export type ProductionStatus =
  | "pending"
  | "in_progress"
  | "paused"
  | "done"
  | "delivered"
  | "cancelled";

export type TaskSourceType = "quotation" | "sale" | "manual";
export type TaskPaymentState = "paid" | "partial" | "unpaid";
export type TaskDueUrgency = "overdue" | "urgent" | "soon" | "scheduled" | "none";

export interface ProductionTaskDto {
  id: string;
  icon: string;
  title: string;
  notes?: string | null;
  contactId?: string | null;
  contactName?: string | null;
  clientOrdersCount: number;
  quotationId?: string | null;
  quotationRef?: DocRef | null;
  saleId?: string | null;
  saleRef?: DocRef | null;
  sourceType: TaskSourceType;
  isConvertedToSale: boolean;
  hasPayment: boolean;
  paymentState: TaskPaymentState;
  paidTotalScaled: number;
  totalWithTaxScaled: number;
  dueDate?: number | null;
  dueUrgency: TaskDueUrgency;
  productionStatus: ProductionStatus;
  isPinned: boolean;
  manualBoost: number;
  priorityScore: number;
  version: number;
  createdAt: number;
  updatedAt: number;
}

export interface CreateTaskInput {
  title?: string | null;
  icon?: string | null;
  notes?: string | null;
  contactId?: string | null;
  quotationId?: string | null;
  saleId?: string | null;
  dueDate?: number | null;
  isPinned?: boolean;
}

export interface UpdateTaskInput {
  title?: string | null;
  icon?: string | null;
  notes?: string | null;
  contactId?: string | null;
  clearContact?: boolean;
  productionStatus?: ProductionStatus;
  dueDate?: number | null;
  clearDueDate?: boolean;
  isPinned?: boolean;
  manualBoost?: number;
}

export interface TaskQueueSummaryDto {
  totalActive: number;
  paidCount: number;
  inProgressCount: number;
  overdueOrUrgentCount: number;
  quotationCount: number;
  saleCount: number;
}

export type FileTransferStatus = "pending_upload" | "synced" | "pending_download";

export interface DocumentFileDto {
  id: string;
  moduleCode: string;
  documentId: string;
  documentTitle: string;
  documentFolio?: string | null;
  quotationType?: string | null;
  categoryId?: string | null;
  categoryName?: string | null;
  contactId?: string | null;
  contactName?: string | null;
  relativeFolder: string;
  fileName: string;
  mimeType: string;
  sizeBytes: number;
  sha256Hash: string;
  localRelPath: string;
  localExists: boolean;
  cloudKeyHint: string;
  transferStatus: FileTransferStatus;
  notes?: string | null;
  createdAt: number;
  updatedAt: number;
}

export interface SaveDocumentFileInput {
  moduleCode: string;
  documentId: string;
  relativeFolder?: string | null;
  fileName: string;
  mimeType?: string | null;
  bytesBase64: string;
  notes?: string | null;
}

export interface FileFilterInput {
  moduleCode?: string | null;
  documentId?: string | null;
  quotationType?: string | null;
  categoryId?: string | null;
  contactId?: string | null;
  search?: string | null;
}

export interface FilesSummaryDto {
  totalFiles: number;
  totalBytes: number;
  syncedCount: number;
  pendingUploadCount: number;
  cloudOnlyCount: number;
  linkedDocumentsCount: number;
}

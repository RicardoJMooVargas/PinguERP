import { invoke } from "@tauri-apps/api/core";
import type {
  AppBootstrapDto,
  CalcResult,
  CatalogItemDetailDto,
  CatalogItemDto,
  CatalogItemInput,
  CatalogItemKind,
  CategoryDto,
  CompleteOnboardingInput,
  ContactDetailDto,
  ContactDto,
  ContactInput,
  CreateTaskInput,
  DeviceInfoDto,
  DocRef,
  DocumentFileDto,
  FileFilterInput,
  FilesSummaryDto,
  JoinWorkspaceInput,
  LaborRateDto,
  LaborRateInput,
  MachineDto,
  MachineInput,
  PaymentMethod,
  ProductionTaskDto,
  QuotationDoc,
  QuotationDraft,
  QuotationSummaryDto,
  QuotationType,
  RateKind,
  RemoteWorkspaceSummaryDto,
  SaleDoc,
  SaleMetaUpdate,
  SalesKpiSummaryDto,
  SaleSummaryDto,
  SaveDocumentFileInput,
  SyncConfigDto,
  SyncConflictDto,
  SyncRunReport,
  SyncStatusDto,
  TaskQueueSummaryDto,
  TestSyncConnectionInput,
  TrashItemDto,
  UnitDto,
  UpdateSettingsInput,
  UpdateSyncConfigInput,
  UpdateTaskInput,
  WorkspaceSettingsDto,
} from "./types";

export type IpcTransport = <T>(
  cmd: string,
  args?: Record<string, unknown>,
) => Promise<T>;

let transport: IpcTransport = (cmd, args) => invoke<any>(cmd, args);

export function setIpcTransport(fn: IpcTransport): void {
  transport = fn;
}

function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  return transport<T>(cmd, args);
}

export const api = {
  app: {
    bootstrap: () => call<AppBootstrapDto>("app_bootstrap"),
    completeOnboarding: (input?: CompleteOnboardingInput) =>
      call<AppBootstrapDto>("complete_onboarding", { input: input ?? {} }),
    resetLocalDatabase: () => call<void>("reset_local_database"),
    quickFind: (query: string) => call<DocRef[]>("quick_find", { query }),
    listRecentDocs: (module: string, limit = 5) =>
      call<DocRef[]>("list_recent_docs", { module, limit }),
    listTrash: () => call<TrashItemDto[]>("list_trash"),
    restoreDoc: (module: string, kind: string | null | undefined, id: string) =>
      call<void>("restore_doc", { module, kind: kind ?? null, id }),
  },
  attachments: {
    save: (bytes: number[], ext: string) =>
      call<string>("attachment_save", { bytes, ext }),
    readDataUrl: (relPath: string) =>
      call<string | null>("attachment_read_data_url", { relPath }),
  },
  settings: {
    get: () => call<WorkspaceSettingsDto>("get_settings"),
    update: (input: UpdateSettingsInput) =>
      call<WorkspaceSettingsDto>("update_settings", { input }),
    listUnits: () => call<UnitDto[]>("list_units"),
  },
  contacts: {
    list: (filter?: "customer" | "supplier" | null) =>
      call<ContactDto[]>("list_contacts", { filter: filter ?? null }),
    get: (id: string) => call<ContactDetailDto>("get_contact", { id }),
    create: (input: ContactInput) =>
      call<ContactDetailDto>("create_contact", { input }),
    update: (id: string, input: ContactInput) =>
      call<ContactDetailDto>("update_contact", { id, input }),
    delete: (id: string) => call<void>("delete_contact", { id }),
  },
  catalog: {
    listItems: (kind?: CatalogItemKind | null) =>
      call<CatalogItemDto[]>("list_catalog_items", { kind: kind ?? null }),
    getItem: (id: string) =>
      call<CatalogItemDetailDto>("get_catalog_item", { id }),
    createItem: (input: CatalogItemInput) =>
      call<CatalogItemDetailDto>("create_catalog_item", { input }),
    updateItem: (id: string, input: CatalogItemInput) =>
      call<CatalogItemDetailDto>("update_catalog_item", { id, input }),
    deleteItem: (id: string) => call<void>("delete_catalog_item", { id }),
    unitCost: (itemId: string, usageUnitId: string) =>
      call<number>("catalog_unit_cost", { itemId, usageUnitId }),
    listMachines: () => call<MachineDto[]>("list_machines"),
    getMachine: (id: string) => call<MachineDto>("get_machine", { id }),
    createMachine: (input: MachineInput) =>
      call<MachineDto>("create_machine", { input }),
    updateMachine: (id: string, input: MachineInput) =>
      call<MachineDto>("update_machine", { id, input }),
    deleteMachine: (id: string) => call<void>("delete_machine", { id }),
    listRates: (kind?: RateKind | null) =>
      call<LaborRateDto[]>("list_rates", { kind: kind ?? null }),
    getRate: (id: string) => call<LaborRateDto>("get_rate", { id }),
    createRate: (input: LaborRateInput) =>
      call<LaborRateDto>("create_rate", { input }),
    updateRate: (id: string, input: LaborRateInput) =>
      call<LaborRateDto>("update_rate", { id, input }),
    deleteRate: (id: string) => call<void>("delete_rate", { id }),
  },
  quotations: {
    list: (quotationType?: QuotationType | null) =>
      call<QuotationSummaryDto[]>("list_quotations", {
        quotationType: quotationType ?? null,
      }),
    get: (id: string) => call<QuotationDoc>("get_quotation", { id }),
    create: (quotationType: QuotationType, contactId?: string | null) =>
      call<QuotationDoc>("create_quotation", {
        quotationType,
        contactId: contactId ?? null,
      }),
    save: (draft: QuotationDraft) =>
      call<QuotationDoc>("save_quotation", { draft }),
    calc: (draft: QuotationDraft) => call<CalcResult>("calc_quotation", { draft }),
    duplicate: (id: string) => call<QuotationDoc>("duplicate_quotation", { id }),
    delete: (id: string) => call<void>("delete_quotation", { id }),
    publishAsProduct: (id: string) =>
      call<QuotationDoc>("publish_quotation_as_product", { id }),
    listCategories: () => call<CategoryDto[]>("list_quotation_categories"),
    createCategory: (name: string, appliesTo?: string | null) =>
      call<CategoryDto>("create_quotation_category", {
        name,
        appliesTo: appliesTo ?? null,
      }),
    deleteCategory: (id: string) =>
      call<void>("delete_quotation_category", { id }),
  },
  sales: {
    list: (status?: string | null) =>
      call<SaleSummaryDto[]>("list_sales", { status: status ?? null }),
    get: (id: string) => call<SaleDoc>("get_sale", { id }),
    createFromQuotation: (
      quotationId: string,
      qtyScaled: number,
      contactId?: string | null,
    ) =>
      call<SaleDoc>("create_sale_from_quotation", {
        quotationId,
        qtyScaled,
        contactId: contactId ?? null,
      }),
    addItemFromQuotation: (
      saleId: string,
      quotationId: string,
      qtyScaled: number,
    ) =>
      call<SaleDoc>("add_sale_item_from_quotation", {
        saleId,
        quotationId,
        qtyScaled,
      }),
    addPayment: (
      saleId: string,
      amountScaled: number,
      paymentMethod: PaymentMethod,
      referenceNumber?: string | null,
      notes?: string | null,
    ) =>
      call<SaleDoc>("add_sale_payment", {
        saleId,
        amountScaled,
        paymentMethod,
        referenceNumber: referenceNumber ?? null,
        notes: notes ?? null,
      }),
    updateMeta: (saleId: string, upd: SaleMetaUpdate) =>
      call<SaleDoc>("update_sale_meta", { saleId, upd }),
    delete: (saleId: string) => call<void>("delete_sale", { saleId }),
    summary: (fromMs: number, toMs: number) =>
      call<SalesKpiSummaryDto>("sales_summary", { fromMs, toMs }),
  },
  sync: {
    getConfig: () => call<SyncConfigDto>("get_sync_config"),
    updateConfig: (input: UpdateSyncConfigInput) =>
      call<SyncConfigDto>("update_sync_config", { input }),
    renameDevice: (name: string) =>
      call<DeviceInfoDto>("rename_current_device", { name }),
    getStatus: () => call<SyncStatusDto>("get_sync_status"),
    testConnection: (input: TestSyncConnectionInput) =>
      call<void>("sync_test_connection", { input }),
    listS3Workspaces: (input: TestSyncConnectionInput) =>
      call<RemoteWorkspaceSummaryDto[]>("sync_list_s3_workspaces", { input }),
    syncNow: () => call<SyncRunReport>("sync_now"),
    enqueueFullWorkspace: () => call<SyncRunReport>("sync_enqueue_full_workspace"),
    joinWorkspace: (input: JoinWorkspaceInput) =>
      call<SyncRunReport>("sync_join_workspace", { input }),
    listConflicts: () => call<SyncConflictDto[]>("list_sync_conflicts"),
    resolveConflict: (conflictId: string, resolution: "local" | "remote") =>
      call<SyncStatusDto>("resolve_sync_conflict", { conflictId, resolution }),
  },
  tasks: {
    list: (includeClosed = false) =>
      call<ProductionTaskDto[]>("list_tasks", { includeClosed }),
    get: (id: string) => call<ProductionTaskDto>("get_task", { id }),
    create: (input: CreateTaskInput) =>
      call<ProductionTaskDto>("create_task", { input }),
    update: (id: string, input: UpdateTaskInput) =>
      call<ProductionTaskDto>("update_task", { id, input }),
    delete: (id: string) => call<void>("delete_task", { id }),
    summary: () => call<TaskQueueSummaryDto>("tasks_summary"),
    convertToSale: (id: string, qtyScaled?: number | null) =>
      call<ProductionTaskDto>("convert_task_to_sale", {
        id,
        qtyScaled: qtyScaled ?? null,
      }),
  },
  files: {
    list: (filter?: FileFilterInput) =>
      call<DocumentFileDto[]>("list_document_files", {
        filter: filter ?? {},
      }),
    summary: () => call<FilesSummaryDto>("files_summary"),
    save: (input: SaveDocumentFileInput) =>
      call<DocumentFileDto>("save_document_file", { input }),
    delete: (fileId: string) =>
      call<void>("delete_document_file", { fileId }),
    upload: (fileId: string) =>
      call<DocumentFileDto>("upload_document_file", { fileId }),
    download: (fileId: string) =>
      call<DocumentFileDto>("download_document_file", { fileId }),
    open: (fileId: string) => call<void>("open_document_file", { fileId }),
    openFolder: (moduleCode: string, documentId: string) =>
      call<string>("open_document_folder", { moduleCode, documentId }),
    readDataUrl: (fileId: string) =>
      call<string | null>("read_document_file_data_url", { fileId }),
  },
};

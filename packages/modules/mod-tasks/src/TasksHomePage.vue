<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import { useRoute, useRouter } from "vue-router";
import {
  api,
  formatDateShort,
  formatMoney,
  type ContactDto,
  type ProductionStatus,
  type ProductionTaskDto,
  type QuotationSummaryDto,
  type SaleSummaryDto,
  type TaskDueUrgency,
  type TaskQueueSummaryDto,
} from "@pingu/core-contracts";
import {
  Callout,
  DocRefChip,
  PcBadge,
  PcButton,
  RelationPicker,
  usePageShell,
  type RelationOption,
} from "@pingu/design-system";

type ViewMode = "queue" | "kanban";
type QuickFilter = "all" | "paid" | "sales" | "quotations" | "due";
type OriginMode = "quotation" | "sale" | "manual";

const route = useRoute();
const router = useRouter();
const { setPageMeta, refreshSidebar } = usePageShell();

const tasks = ref<ProductionTaskDto[]>([]);
const summary = ref<TaskQueueSummaryDto>({
  totalActive: 0,
  paidCount: 0,
  inProgressCount: 0,
  overdueOrUrgentCount: 0,
  quotationCount: 0,
  saleCount: 0,
});
const loading = ref(false);
const viewMode = ref<ViewMode>("queue");
const quickFilter = ref<QuickFilter>("all");
const searchQuery = ref("");
const includeClosed = ref(false);

// Modal state (Create / Edit)
const modalOpen = ref(false);
const editingTaskId = ref<string | null>(null);
const originMode = ref<OriginMode>("quotation");
const quotations = ref<QuotationSummaryDto[]>([]);
const salesList = ref<SaleSummaryDto[]>([]);
const contacts = ref<ContactDto[]>([]);

const formTitle = ref("");
const formQuotationId = ref<string | null>(null);
const formSaleId = ref<string | null>(null);
const formContactId = ref<string | null>(null);
const formDueDateStr = ref("");
const formIsPinned = ref(false);
const formNotes = ref("");
const formStatus = ref<ProductionStatus>("pending");
const formError = ref<string | null>(null);
const saving = ref(false);

const STATUS_OPTIONS: { value: ProductionStatus; label: string; tone: "neutral" | "blue" | "amber" | "green" | "red" }[] = [
  { value: "pending", label: "Pendiente", tone: "neutral" },
  { value: "in_progress", label: "En Producción", tone: "blue" },
  { value: "paused", label: "En Pausa", tone: "amber" },
  { value: "done", label: "Terminado", tone: "green" },
  { value: "delivered", label: "Entregado", tone: "green" },
  { value: "cancelled", label: "Cancelado", tone: "red" },
];

const KANBAN_COLUMNS: { status: ProductionStatus; title: string; icon: string }[] = [
  { status: "pending", title: "Pendiente", icon: "🕒" },
  { status: "in_progress", title: "En Producción", icon: "⚙️" },
  { status: "paused", title: "En Pausa", icon: "⏸️" },
  { status: "done", title: "Terminado", icon: "✅" },
];

const quotationOptions = computed<RelationOption[]>(() =>
  quotations.value.map((q) => ({
    id: q.id,
    icon: q.icon,
    title: `${q.folio} · ${q.title}`,
    subtitle: q.contactName ? `${q.contactName} · ${formatMoney(q.totalWithTaxScaled)}` : formatMoney(q.totalWithTaxScaled),
  })),
);

const saleOptions = computed<RelationOption[]>(() =>
  salesList.value.map((s) => ({
    id: s.id,
    icon: s.icon,
    title: `${s.saleNoteFolio} · ${s.customerNameSnapshot || "Público en general"}`,
    subtitle: `${formatMoney(s.paidTotalScaled)} / ${formatMoney(s.totalWithTaxScaled)}`,
  })),
);

const contactOptions = computed<RelationOption[]>(() =>
  contacts.value.map((c) => ({
    id: c.id,
    icon: c.icon,
    title: c.displayName,
    subtitle: c.phone,
  })),
);

const filteredTasks = computed(() => {
  const q = searchQuery.value.trim().toLowerCase();
  return tasks.value.filter((t) => {
    if (quickFilter.value === "paid" && !t.hasPayment) return false;
    if (quickFilter.value === "sales" && !t.isConvertedToSale) return false;
    if (quickFilter.value === "quotations" && (t.isConvertedToSale || !t.quotationId)) return false;
    if (quickFilter.value === "due" && !t.dueDate) return false;

    if (q) {
      const hay = [
        t.title,
        t.contactName ?? "",
        t.quotationRef?.title ?? "",
        t.quotationRef?.subtitle ?? "",
        t.saleRef?.title ?? "",
        t.notes ?? "",
      ]
        .join(" ")
        .toLowerCase();
      if (!hay.includes(q)) return false;
    }
    return true;
  });
});

function tasksForColumn(status: ProductionStatus): ProductionTaskDto[] {
  return filteredTasks.value.filter((t) => t.productionStatus === status);
}

function dueBadge(urgency: TaskDueUrgency, dueDate?: number | null): { label: string; tone: "red" | "amber" | "blue" | "neutral" } | null {
  if (!dueDate) return null;
  const dateLabel = formatDateShort(dueDate);
  switch (urgency) {
    case "overdue":
      return { label: `Vencido · ${dateLabel}`, tone: "red" };
    case "urgent":
      return { label: `Urgente · ${dateLabel}`, tone: "red" };
    case "soon":
      return { label: `Próximo · ${dateLabel}`, tone: "amber" };
    default:
      return { label: `Entrega · ${dateLabel}`, tone: "blue" };
  }
}

function paymentBadge(t: ProductionTaskDto): { label: string; tone: "green" | "amber" | "neutral" } {
  if (t.paymentState === "paid") {
    return { label: "Pagado (Máx.)", tone: "green" };
  }
  if (t.paymentState === "partial") {
    return { label: "Anticipo (Máx.)", tone: "amber" };
  }
  return { label: "Sin pago", tone: "neutral" };
}

function toDateInputValue(ms?: number | null): string {
  if (!ms) return "";
  const d = new Date(ms);
  const y = d.getFullYear();
  const m = String(d.getMonth() + 1).padStart(2, "0");
  const day = String(d.getDate()).padStart(2, "0");
  return `${y}-${m}-${day}`;
}

function parseDateInputValue(val: string): number | null {
  if (!val) return null;
  const [y, m, d] = val.split("-").map(Number);
  if (!y || !m || !d) return null;
  return new Date(y, m - 1, d, 18, 0, 0, 0).getTime();
}

async function load() {
  loading.value = true;
  try {
    const [list, sum] = await Promise.all([
      api.tasks.list(includeClosed.value),
      api.tasks.summary(),
    ]);
    tasks.value = list;
    summary.value = sum;
  } finally {
    loading.value = false;
  }
}

async function loadModalRefs() {
  const [qs, ss, cs] = await Promise.all([
    api.quotations.list(),
    api.sales.list(),
    api.contacts.list("customer"),
  ]);
  quotations.value = qs;
  salesList.value = ss;
  contacts.value = cs;
}

async function openCreateModal() {
  editingTaskId.value = null;
  originMode.value = "quotation";
  formTitle.value = "";
  formQuotationId.value = null;
  formSaleId.value = null;
  formContactId.value = null;
  formDueDateStr.value = "";
  formIsPinned.value = false;
  formNotes.value = "";
  formStatus.value = "pending";
  formError.value = null;
  await loadModalRefs();
  if (quotations.value.length > 0) {
    formQuotationId.value = quotations.value[0].id;
    formContactId.value = quotations.value[0].contactId ?? null;
  }
  modalOpen.value = true;
}

async function openEditModal(t: ProductionTaskDto) {
  editingTaskId.value = t.id;
  originMode.value = t.isConvertedToSale ? "sale" : t.quotationId ? "quotation" : "manual";
  formTitle.value = t.title;
  formQuotationId.value = t.quotationId ?? null;
  formSaleId.value = t.saleId ?? null;
  formContactId.value = t.contactId ?? null;
  formDueDateStr.value = toDateInputValue(t.dueDate);
  formIsPinned.value = t.isPinned;
  formNotes.value = t.notes ?? "";
  formStatus.value = t.productionStatus;
  formError.value = null;
  await loadModalRefs();
  modalOpen.value = true;
}

watch(formQuotationId, (qid) => {
  if (editingTaskId.value || originMode.value !== "quotation" || !qid) return;
  const q = quotations.value.find((item) => item.id === qid);
  if (q) {
    if (!formTitle.value.trim()) formTitle.value = q.title;
    if (q.contactId) formContactId.value = q.contactId;
  }
});

watch(formSaleId, (sid) => {
  if (editingTaskId.value || originMode.value !== "sale" || !sid) return;
  const s = salesList.value.find((item) => item.id === sid);
  if (s) {
    if (s.contactId) formContactId.value = s.contactId;
  }
});

async function submitModal() {
  formError.value = null;
  saving.value = true;
  try {
    const dueMs = parseDateInputValue(formDueDateStr.value);
    if (editingTaskId.value) {
      await api.tasks.update(editingTaskId.value, {
        title: formTitle.value.trim(),
        contactId: formContactId.value,
        clearContact: !formContactId.value,
        productionStatus: formStatus.value,
        dueDate: dueMs,
        clearDueDate: dueMs === null,
        isPinned: formIsPinned.value,
        notes: formNotes.value,
      });
    } else {
      if (originMode.value === "quotation" && !formQuotationId.value) {
        formError.value = "Selecciona una cotización origen.";
        return;
      }
      if (originMode.value === "sale" && !formSaleId.value) {
        formError.value = "Selecciona una venta origen.";
        return;
      }
      if (originMode.value === "manual" && !formTitle.value.trim()) {
        formError.value = "Escribe un título para el pedido.";
        return;
      }
      await api.tasks.create({
        title: formTitle.value.trim() || null,
        quotationId: originMode.value === "quotation" ? formQuotationId.value : null,
        saleId: originMode.value === "sale" ? formSaleId.value : null,
        contactId: formContactId.value,
        dueDate: dueMs,
        isPinned: formIsPinned.value,
        notes: formNotes.value.trim() || null,
      });
    }
    modalOpen.value = false;
    refreshSidebar();
    await load();
  } catch (err) {
    formError.value = err instanceof Error ? err.message : String(err);
  } finally {
    saving.value = false;
  }
}

async function togglePin(t: ProductionTaskDto) {
  await api.tasks.update(t.id, { isPinned: !t.isPinned });
  await load();
}

async function changeStatus(t: ProductionTaskDto, status: ProductionStatus) {
  await api.tasks.update(t.id, { productionStatus: status });
  refreshSidebar();
  await load();
}

async function convertToSale(t: ProductionTaskDto) {
  const updated = await api.tasks.convertToSale(t.id, 10000);
  refreshSidebar();
  await load();
  if (updated.saleId) {
    await router.push(`/ventas/${updated.saleId}`);
  }
}

async function removeTask(t: ProductionTaskDto) {
  await api.tasks.delete(t.id);
  refreshSidebar();
  await load();
}

function openSourceDoc(t: ProductionTaskDto) {
  if (t.saleId) {
    router.push(`/ventas/${t.saleId}`);
  } else if (t.quotationId) {
    router.push(`/cotizaciones/${t.quotationId}`);
  }
}

watch(includeClosed, load);

watch(
  () => route.query.new,
  (val) => {
    if (val === "1") {
      router.replace({ path: "/tareas", query: {} });
      openCreateModal();
    }
  },
  { immediate: true },
);

onMounted(() => {
  setPageMeta({
    breadcrumbs: [{ icon: "📋", label: "Cola de Producción" }],
  });
  load();
});
</script>

<template>
  <div class="max-w-[1160px] mx-auto px-4 sm:px-8 py-6 sm:py-9 flex flex-col gap-6">
    <!-- Header -->
    <div class="flex flex-wrap items-start justify-between gap-4">
      <div>
        <div class="flex items-center gap-2.5">
          <span class="text-2xl leading-none">📋</span>
          <h1 class="text-2xl font-bold tracking-tight text-pc-text">
            Gestor de Tareas y Cola de Producción
          </h1>
        </div>
        <p class="text-sm text-pc-muted mt-1">
          Orden automático por pago (máxima prioridad), conversión a venta, fecha de entrega y recurrencia del cliente.
        </p>
      </div>

      <div class="flex items-center gap-2">
        <div class="inline-flex rounded-[7px] border border-pc-border bg-pc-sidebar p-0.5 text-xs">
          <button
            type="button"
            @click="viewMode = 'queue'"
            class="px-2.5 py-1 rounded-[5px] cursor-pointer transition-colors"
            :class="viewMode === 'queue' ? 'bg-pc-bg text-pc-text font-semibold shadow-xs' : 'text-pc-muted hover:text-pc-text'"
          >
            📋 Cola Priorizada
          </button>
          <button
            type="button"
            @click="viewMode = 'kanban'"
            class="px-2.5 py-1 rounded-[5px] cursor-pointer transition-colors"
            :class="viewMode === 'kanban' ? 'bg-pc-bg text-pc-text font-semibold shadow-xs' : 'text-pc-muted hover:text-pc-text'"
          >
            🗂️ Tablero Kanban
          </button>
        </div>

        <PcButton variant="ink" size="sm" @click="openCreateModal">
          + Nuevo pedido
        </PcButton>
      </div>
    </div>

    <!-- KPI Strip -->
    <div class="grid grid-cols-2 lg:grid-cols-4 gap-3">
      <Callout icon="📋" tone="blue">
        <div class="text-[11px] text-pc-muted">Pedidos activos</div>
        <div class="text-lg font-bold text-pc-text mt-0.5">{{ summary.totalActive }}</div>
        <div class="text-[11px] text-pc-faint">
          {{ summary.saleCount }} ventas · {{ summary.quotationCount }} cotizaciones
        </div>
      </Callout>

      <Callout icon="💳" tone="green">
        <div class="text-[11px] text-pc-success font-medium">Con pago (Prioridad Máx.)</div>
        <div class="text-lg font-bold text-pc-success mt-0.5">{{ summary.paidCount }}</div>
        <div class="text-[11px] text-pc-muted">Al frente de la cola</div>
      </Callout>

      <Callout icon="⚙️" tone="neutral">
        <div class="text-[11px] text-pc-muted">En producción</div>
        <div class="text-lg font-bold text-pc-text mt-0.5">{{ summary.inProgressCount }}</div>
        <div class="text-[11px] text-pc-faint">Fabricándose actualmente</div>
      </Callout>

      <Callout icon="⏰" tone="amber">
        <div class="text-[11px] text-pc-warn font-medium">Entrega urgente / vencida</div>
        <div class="text-lg font-bold text-pc-warn mt-0.5">{{ summary.overdueOrUrgentCount }}</div>
        <div class="text-[11px] text-pc-muted">Menos de 24h o vencidos</div>
      </Callout>
    </div>

    <!-- Filter Bar -->
    <div class="flex flex-wrap items-center justify-between gap-3 border border-pc-border rounded-[8px] bg-pc-sidebar/40 px-3 py-2.5">
      <div class="flex flex-wrap items-center gap-1.5">
        <button
          v-for="f in [
            { id: 'all', label: 'Todos activos' },
            { id: 'paid', label: '💳 Pagados (Máx.)' },
            { id: 'sales', label: '🧾 Solo Ventas' },
            { id: 'quotations', label: '📄 Solo Cotizaciones' },
            { id: 'due', label: '📅 Con fecha límite' },
          ]"
          :key="f.id"
          type="button"
          @click="quickFilter = f.id as QuickFilter"
          class="px-2.5 py-1 rounded-[6px] text-xs cursor-pointer transition-colors"
          :class="
            quickFilter === f.id
              ? 'bg-pc-ink text-pc-ink-fg font-medium'
              : 'text-pc-muted hover:bg-pc-hover hover:text-pc-text'
          "
        >
          {{ f.label }}
        </button>
      </div>

      <div class="flex flex-wrap items-center gap-3">
        <input
          v-model="searchQuery"
          type="search"
          placeholder="Buscar pedido, cliente, folio..."
          class="px-2.5 py-1 text-xs rounded-[6px] border border-pc-border bg-pc-bg text-pc-text focus:outline-none focus:border-pc-accent-strong w-52"
        />
        <label class="inline-flex items-center gap-1.5 text-xs text-pc-muted cursor-pointer select-none">
          <input v-model="includeClosed" type="checkbox" class="accent-pc-accent-strong" />
          Mostrar entregados/cancelados
        </label>
      </div>
    </div>

    <!-- Empty state -->
    <div
      v-if="!loading && filteredTasks.length === 0"
      class="border border-dashed border-pc-border rounded-[10px] py-12 px-6 text-center flex flex-col items-center gap-3"
    >
      <div class="text-3xl">🐧</div>
      <div class="text-sm font-semibold text-pc-text">No hay pedidos en esta vista</div>
      <p class="text-xs text-pc-muted max-w-md">
        Crea un pedido desde una cotización, desde una venta o de forma manual para comenzar a priorizar la cola de producción.
      </p>
      <PcButton variant="soft" size="sm" @click="openCreateModal">
        + Agregar pedido a la cola
      </PcButton>
    </div>

    <!-- View 1: Prioritized Queue -->
    <div v-else-if="viewMode === 'queue'" class="flex flex-col gap-2.5">
      <div
        v-for="(t, idx) in filteredTasks"
        :key="t.id"
        class="border rounded-[9px] p-3.5 bg-pc-bg transition-colors flex flex-col md:flex-row md:items-center justify-between gap-3"
        :class="
          t.isPinned
            ? 'border-pc-accent-strong bg-pc-accent-soft/20'
            : t.hasPayment
              ? 'border-pc-success/40'
              : 'border-pc-border hover:border-pc-accent/60'
        "
      >
        <div class="flex items-start gap-3 min-w-0 flex-1">
          <!-- Rank & Pin -->
          <div class="flex flex-col items-center gap-1 shrink-0 pt-0.5">
            <span class="text-[11px] font-bold tabular-nums px-1.5 py-0.5 rounded bg-pc-sidebar text-pc-muted">
              #{{ idx + 1 }}
            </span>
            <button
              type="button"
              @click="togglePin(t)"
              :title="t.isPinned ? 'Quitar fijado manual' : 'Destacar / Fijar al inicio'"
              class="text-sm leading-none cursor-pointer transition-opacity"
              :class="t.isPinned ? 'opacity-100' : 'opacity-30 hover:opacity-80'"
            >
              📌
            </button>
          </div>

          <div class="min-w-0 flex-1">
            <div class="flex flex-wrap items-center gap-2">
              <span class="text-base leading-none">{{ t.icon }}</span>
              <span class="font-semibold text-sm text-pc-text truncate">{{ t.title }}</span>

              <!-- Source & Payment badges -->
              <PcBadge :tone="t.isConvertedToSale ? 'blue' : t.quotationId ? 'neutral' : 'amber'">
                {{ t.isConvertedToSale ? "Venta" : t.quotationId ? "Cotización" : "Manual" }}
              </PcBadge>

              <PcBadge :tone="paymentBadge(t).tone">
                {{ paymentBadge(t).label }}
              </PcBadge>

              <PcBadge
                v-if="dueBadge(t.dueUrgency, t.dueDate)"
                :tone="dueBadge(t.dueUrgency, t.dueDate)!.tone"
              >
                {{ dueBadge(t.dueUrgency, t.dueDate)!.label }}
              </PcBadge>

              <PcBadge v-if="t.clientOrdersCount > 0" tone="neutral">
                👤 {{ t.contactName || "Cliente" }} · {{ t.clientOrdersCount }} pedido{{ t.clientOrdersCount === 1 ? "" : "s" }}
              </PcBadge>
              <PcBadge v-else-if="t.contactName" tone="neutral">
                👤 {{ t.contactName }}
              </PcBadge>
            </div>

            <div class="flex flex-wrap items-center gap-3 mt-1.5 text-xs text-pc-muted">
              <span class="tabular-nums text-[11px] text-pc-faint" title="Puntaje calculado de prioridad">
                Prioridad: <strong class="text-pc-text">{{ t.priorityScore.toLocaleString() }}</strong>
              </span>
              <DocRefChip v-if="t.quotationRef" :doc-ref="t.quotationRef" show-subtitle />
              <DocRefChip v-if="t.saleRef" :doc-ref="t.saleRef" show-subtitle />
              <span v-if="t.notes" class="text-pc-faint truncate max-w-md">
                — {{ t.notes }}
              </span>
            </div>
          </div>
        </div>

        <!-- Inline Controls -->
        <div class="flex flex-wrap items-center gap-2 shrink-0">
          <select
            :value="t.productionStatus"
            @change="changeStatus(t, ($event.target as HTMLSelectElement).value as ProductionStatus)"
            class="px-2 py-1 text-xs rounded-[6px] border border-pc-border bg-pc-sidebar text-pc-text cursor-pointer focus:outline-none"
          >
            <option v-for="opt in STATUS_OPTIONS" :key="opt.value" :value="opt.value">
              {{ opt.label }}
            </option>
          </select>

          <PcButton
            v-if="t.quotationId && !t.saleId"
            variant="soft"
            size="sm"
            @click="convertToSale(t)"
            title="Convertir cotización en venta y vincular este pedido"
          >
            🧾 Convertir a Venta
          </PcButton>

          <PcButton
            v-if="t.saleId || t.quotationId"
            variant="ghost"
            size="sm"
            @click="openSourceDoc(t)"
          >
            Abrir
          </PcButton>

          <PcButton variant="ghost" size="sm" @click="openEditModal(t)">
            ✏️
          </PcButton>

          <PcButton variant="ghost" size="sm" @click="removeTask(t)" title="Enviar a papelera">
            🗑️
          </PcButton>
        </div>
      </div>
    </div>

    <!-- View 2: Kanban Board -->
    <div v-else class="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-4 gap-3.5 items-start">
      <div
        v-for="col in KANBAN_COLUMNS"
        :key="col.status"
        class="border border-pc-border rounded-[9px] bg-pc-sidebar/40 p-3 flex flex-col gap-2.5 min-h-[260px]"
      >
        <div class="flex items-center justify-between pb-1 border-b border-pc-border/70">
          <div class="flex items-center gap-1.5 text-xs font-semibold text-pc-text">
            <span>{{ col.icon }}</span>
            <span>{{ col.title }}</span>
          </div>
          <span class="text-[11px] font-medium px-1.5 py-0.5 rounded bg-pc-bg text-pc-muted tabular-nums">
            {{ tasksForColumn(col.status).length }}
          </span>
        </div>

        <div
          v-for="t in tasksForColumn(col.status)"
          :key="t.id"
          class="border border-pc-border rounded-[8px] bg-pc-bg p-2.5 flex flex-col gap-2 shadow-2xs"
          :class="t.isPinned ? 'border-pc-accent-strong' : ''"
        >
          <div class="flex items-start justify-between gap-2">
            <div class="flex items-center gap-1.5 min-w-0">
              <span class="text-sm shrink-0">{{ t.icon }}</span>
              <span class="text-xs font-semibold text-pc-text truncate">{{ t.title }}</span>
            </div>
            <button
              type="button"
              @click="togglePin(t)"
              class="text-xs cursor-pointer shrink-0"
              :class="t.isPinned ? 'opacity-100' : 'opacity-30 hover:opacity-80'"
            >
              📌
            </button>
          </div>

          <div class="flex flex-wrap gap-1">
            <PcBadge :tone="t.isConvertedToSale ? 'blue' : 'neutral'">
              {{ t.isConvertedToSale ? "Venta" : t.quotationId ? "Cotización" : "Manual" }}
            </PcBadge>
            <PcBadge :tone="paymentBadge(t).tone">
              {{ paymentBadge(t).label }}
            </PcBadge>
            <PcBadge
              v-if="dueBadge(t.dueUrgency, t.dueDate)"
              :tone="dueBadge(t.dueUrgency, t.dueDate)!.tone"
            >
              {{ dueBadge(t.dueUrgency, t.dueDate)!.label }}
            </PcBadge>
          </div>

          <div v-if="t.contactName" class="text-[11px] text-pc-muted">
            👤 {{ t.contactName }} ({{ t.clientOrdersCount }} ped.)
          </div>

          <div class="flex items-center justify-between pt-1 border-t border-pc-border/50 text-[11px]">
            <span class="text-pc-faint tabular-nums">Score: {{ t.priorityScore }}</span>
            <div class="flex items-center gap-1">
              <button
                v-if="col.status !== 'in_progress'"
                type="button"
                @click="changeStatus(t, 'in_progress')"
                class="px-1.5 py-0.5 rounded bg-pc-accent-soft text-pc-accent-strong cursor-pointer"
              >
                Producir
              </button>
              <button
                v-if="col.status === 'in_progress'"
                type="button"
                @click="changeStatus(t, 'done')"
                class="px-1.5 py-0.5 rounded bg-pc-success-bg text-pc-success cursor-pointer"
              >
                Terminar
              </button>
              <button
                v-if="col.status === 'done'"
                type="button"
                @click="changeStatus(t, 'delivered')"
                class="px-1.5 py-0.5 rounded bg-pc-success-bg text-pc-success cursor-pointer"
              >
                Entregar
              </button>
              <button
                type="button"
                @click="openEditModal(t)"
                class="px-1 py-0.5 rounded hover:bg-pc-hover text-pc-muted cursor-pointer"
              >
                ✏️
              </button>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>

  <!-- Create / Edit Modal -->
  <Teleport to="body">
    <div
      v-if="modalOpen"
      class="fixed inset-0 z-50 bg-black/25 flex items-center justify-center px-4"
      @click.self="modalOpen = false"
    >
      <div class="w-full max-w-[480px] bg-pc-bg border border-pc-border rounded-[10px] shadow-xl p-5 flex flex-col gap-4">
        <div class="flex items-center justify-between">
          <h3 class="text-base font-semibold text-pc-text">
            {{ editingTaskId ? "✏️ Editar pedido en cola" : "📋 Nuevo pedido en cola" }}
          </h3>
          <button type="button" @click="modalOpen = false" class="text-pc-muted cursor-pointer">✕</button>
        </div>

        <div v-if="!editingTaskId" class="grid grid-cols-3 gap-1.5 p-1 rounded-[7px] bg-pc-sidebar border border-pc-border text-xs">
          <button
            type="button"
            @click="originMode = 'quotation'"
            class="py-1.5 rounded-[5px] cursor-pointer transition-colors"
            :class="originMode === 'quotation' ? 'bg-pc-bg text-pc-text font-semibold shadow-2xs' : 'text-pc-muted'"
          >
            📄 Cotización
          </button>
          <button
            type="button"
            @click="originMode = 'sale'"
            class="py-1.5 rounded-[5px] cursor-pointer transition-colors"
            :class="originMode === 'sale' ? 'bg-pc-bg text-pc-text font-semibold shadow-2xs' : 'text-pc-muted'"
          >
            🧾 Venta
          </button>
          <button
            type="button"
            @click="originMode = 'manual'"
            class="py-1.5 rounded-[5px] cursor-pointer transition-colors"
            :class="originMode === 'manual' ? 'bg-pc-bg text-pc-text font-semibold shadow-2xs' : 'text-pc-muted'"
          >
            ✍️ Manual
          </button>
        </div>

        <div class="flex flex-col gap-3">
          <div v-if="!editingTaskId && originMode === 'quotation'">
            <label class="block text-xs text-pc-muted mb-1">Cotización origen</label>
            <div class="border border-pc-border rounded-[6px]">
              <RelationPicker
                :model-value="formQuotationId"
                :options="quotationOptions"
                :allow-clear="false"
                placeholder="Elegir cotización..."
                @update:model-value="formQuotationId = $event"
              />
            </div>
          </div>

          <div v-if="!editingTaskId && originMode === 'sale'">
            <label class="block text-xs text-pc-muted mb-1">Venta origen</label>
            <div class="border border-pc-border rounded-[6px]">
              <RelationPicker
                :model-value="formSaleId"
                :options="saleOptions"
                :allow-clear="false"
                placeholder="Elegir nota de venta..."
                @update:model-value="formSaleId = $event"
              />
            </div>
          </div>

          <div>
            <label class="block text-xs text-pc-muted mb-1">
              Título del pedido {{ originMode !== "manual" && !editingTaskId ? "(opcional, hereda del documento)" : "" }}
            </label>
            <input
              v-model="formTitle"
              type="text"
              placeholder="Ej. 20 llaveros personalizados azul"
              class="w-full px-2.5 py-1.5 text-sm rounded-[6px] border border-pc-border bg-pc-bg text-pc-text focus:outline-none focus:border-pc-accent-strong"
            />
          </div>

          <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
            <div>
              <label class="block text-xs text-pc-muted mb-1">Cliente asignado</label>
              <div class="border border-pc-border rounded-[6px]">
                <RelationPicker
                  :model-value="formContactId"
                  :options="contactOptions"
                  placeholder="Sin cliente"
                  @update:model-value="formContactId = $event"
                />
              </div>
            </div>

            <div>
              <label class="block text-xs text-pc-muted mb-1">Fecha de entrega (opcional)</label>
              <input
                v-model="formDueDateStr"
                type="date"
                class="w-full px-2.5 py-1.5 text-sm rounded-[6px] border border-pc-border bg-pc-bg text-pc-text focus:outline-none focus:border-pc-accent-strong"
              />
            </div>
          </div>

          <div v-if="editingTaskId">
            <label class="block text-xs text-pc-muted mb-1">Estado de producción</label>
            <select
              v-model="formStatus"
              class="w-full px-2.5 py-1.5 text-sm rounded-[6px] border border-pc-border bg-pc-bg text-pc-text focus:outline-none"
            >
              <option v-for="opt in STATUS_OPTIONS" :key="opt.value" :value="opt.value">
                {{ opt.label }}
              </option>
            </select>
          </div>

          <div>
            <label class="block text-xs text-pc-muted mb-1">Notas de producción</label>
            <textarea
              v-model="formNotes"
              rows="2"
              placeholder="Detalles de color, acabado, entrega..."
              class="w-full px-2.5 py-1.5 text-sm rounded-[6px] border border-pc-border bg-pc-bg text-pc-text focus:outline-none focus:border-pc-accent-strong"
            />
          </div>

          <label class="inline-flex items-center gap-2 text-xs text-pc-text cursor-pointer select-none">
            <input v-model="formIsPinned" type="checkbox" class="accent-pc-accent-strong" />
            <span>📌 Fijar / Destacar prioridad manualmente al inicio de la cola</span>
          </label>

          <div v-if="formError" class="text-xs text-pc-danger bg-pc-danger-bg px-2.5 py-1.5 rounded-[6px]">
            {{ formError }}
          </div>
        </div>

        <div class="flex justify-end gap-2 pt-2">
          <PcButton variant="ghost" @click="modalOpen = false">Cancelar</PcButton>
          <PcButton variant="ink" :disabled="saving" @click="submitModal">
            {{ editingTaskId ? "Guardar cambios" : "Agregar a la cola" }}
          </PcButton>
        </div>
      </div>
    </div>
  </Teleport>
</template>

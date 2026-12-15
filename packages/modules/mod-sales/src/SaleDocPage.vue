<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import { useRoute, useRouter } from "vue-router";
import {
  api,
  formatDateShort,
  formatMoney,
  formatPercent,
  formatQty,
  type ContactDto,
  type DocumentMode,
  type DocumentSpecialAction,
  type InvoicingStatus,
  type PaymentMethod,
  type PrintAudience,
  type QuotationSummaryDto,
  type SaleDoc,
  type SaleStatus,
} from "@pingu/core-contracts";
import {
  Callout,
  DocRefChip,
  DocumentPageTemplate,
  ImageAttachmentField,
  InternalPanel,
  MoneyInput,
  MoneyText,
  PcBadge,
  PcButton,
  PcInlineInput,
  PropertyRow,
  QtyInput,
  RelationPicker,
  SelectPill,
  usePageShell,
  type PillOption,
  type RelationOption,
} from "@pingu/design-system";

const route = useRoute();
const router = useRouter();
const { setPageMeta, setSaveStatus, refreshSidebar } = usePageShell();

const mode = ref<DocumentMode>("view");
const printAudience = ref<PrintAudience>("client");
const saving = ref(false);
const isEdit = computed(() => mode.value === "edit");

const sale = ref<SaleDoc | null>(null);
const contacts = ref<ContactDto[]>([]);
const quotations = ref<QuotationSummaryDto[]>([]);
const loading = ref(true);

// Payment form (special method)
const payAmountScaled = ref(0);
const payMethod = ref<PaymentMethod>("cash");
const payRef = ref("");
const payNotes = ref("");
const showPayForm = ref(false);

// Add quotation item modal (special method)
const addQModalOpen = ref(false);
const addQId = ref<string | null>(null);
const addQQtyScaled = ref(10000);

const STATUS_OPTIONS: PillOption[] = [
  { value: "open", label: "Abierta", tone: "blue" },
  { value: "partial_paid", label: "Pago parcial", tone: "amber" },
  { value: "paid", label: "Pagada", tone: "green" },
  { value: "delivered", label: "Entregada", tone: "green" },
  { value: "cancelled", label: "Cancelada", tone: "red" },
];

const INVOICING_OPTIONS: PillOption[] = [
  { value: "not_invoiced", label: "Sin facturar", tone: "neutral" },
  { value: "pending_invoice", label: "Pendiente factura", tone: "amber" },
  { value: "invoiced", label: "Facturada", tone: "green" },
];

const METHOD_LABELS: Record<PaymentMethod, string> = {
  cash: "Efectivo",
  transfer: "Transferencia",
  card: "Tarjeta",
  other: "Otro",
};

const contactOptions = computed<RelationOption[]>(() =>
  contacts.value.map((c) => ({
    id: c.id,
    icon: c.icon,
    title: c.displayName,
    subtitle: c.phone,
  })),
);

const quotationOptions = computed<RelationOption[]>(() =>
  quotations.value.map((q) => ({
    id: q.id,
    icon: q.icon,
    title: `${q.folio} · ${q.title}`,
    subtitle: formatMoney(q.unitPriceWithTaxScaled),
  })),
);

const linkedContactRef = computed(() => {
  if (!sale.value?.contactId) return null;
  const c = contacts.value.find((x) => x.id === sale.value?.contactId);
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

const specialActions = computed<DocumentSpecialAction[]>(() => {
  if (!sale.value) return [];
  return [
    {
      id: "register-payment",
      label: "Registrar pago",
      icon: "💵",
      onSelect: () => {
        if (!sale.value) return;
        payAmountScaled.value = sale.value.balanceDueScaled;
        showPayForm.value = true;
      },
    },
    {
      id: "add-quotation",
      label: "Agregar cotización",
      icon: "📄",
      onSelect: () => {
        addQId.value = quotations.value[0]?.id ?? null;
        addQQtyScaled.value = 10000;
        addQModalOpen.value = true;
      },
    },
  ];
});

function pillLabel(options: PillOption[], val: string) {
  return options.find((o) => o.value === val)?.label ?? val;
}
function pillTone(options: PillOption[], val: string) {
  return options.find((o) => o.value === val)?.tone ?? "neutral";
}

function syncMeta() {
  if (!sale.value) return;
  const s = sale.value;
  setPageMeta({
    breadcrumbs: [
      { icon: "🧾", label: "Ventas", to: "/ventas" },
      { icon: s.icon, label: s.saleNoteFolio },
    ],
    saveStatus: "idle",
    menuActions: [
      {
        label: "Enviar a papelera",
        icon: "🗑️",
        danger: true,
        onClick: async () => {
          await api.sales.delete(s.id);
          refreshSidebar();
          await router.push("/ventas");
        },
      },
    ],
  });
}

async function load(id: string) {
  loading.value = true;
  const [s, ct, qs] = await Promise.all([
    api.sales.get(id),
    api.contacts.list(),
    api.quotations.list(),
  ]);
  sale.value = s;
  contacts.value = ct;
  quotations.value = qs;
  payAmountScaled.value = s.balanceDueScaled;
  mode.value = route.query.mode === "edit" ? "edit" : "view";
  loading.value = false;
  syncMeta();
}

async function handleSave() {
  if (!sale.value || saving.value) return;
  saving.value = true;
  setSaveStatus("saving");
  try {
    sale.value = await api.sales.updateMeta(sale.value.id, {
      icon: sale.value.icon,
      contactId: sale.value.contactId ?? undefined,
      clearContact: !sale.value.contactId,
      status: sale.value.status,
      invoicingStatus: sale.value.invoicingStatus,
      notesForCustomer: sale.value.notesForCustomer ?? "",
      imagePath: sale.value.imagePath ?? undefined,
      clearImage: !sale.value.imagePath,
    });
    syncMeta();
    setSaveStatus("saved");
    refreshSidebar();
    mode.value = "view";
    if (route.query.mode === "edit") {
      await router.replace({
        path: `/ventas/${sale.value.id}`,
        query: { mode: "view" },
      });
    }
  } finally {
    saving.value = false;
  }
}

async function handleCancel() {
  if (!sale.value) return;
  mode.value = "view";
  if (route.query.mode === "edit") {
    await router.replace({
      path: `/ventas/${sale.value.id}`,
      query: { mode: "view" },
    });
  }
  await load(sale.value.id);
}

async function submitPayment() {
  if (!sale.value || payAmountScaled.value <= 0) return;
  const updated = await api.sales.addPayment(
    sale.value.id,
    payAmountScaled.value,
    payMethod.value,
    payRef.value || null,
    payNotes.value || null,
  );
  sale.value = updated;
  payAmountScaled.value = updated.balanceDueScaled;
  payRef.value = "";
  payNotes.value = "";
  showPayForm.value = false;
  syncMeta();
  refreshSidebar();
}

async function submitAddQuotation() {
  if (!sale.value || !addQId.value) return;
  const updated = await api.sales.addItemFromQuotation(
    sale.value.id,
    addQId.value,
    addQQtyScaled.value,
  );
  sale.value = updated;
  payAmountScaled.value = updated.balanceDueScaled;
  addQModalOpen.value = false;
  syncMeta();
  refreshSidebar();
}

onMounted(() => load(String(route.params.id)));
watch(
  () => [route.params.id, route.query.mode],
  ([id]) => {
    if (id) load(String(id));
  },
);
</script>

<template>
  <div v-if="loading || !sale" class="p-10 text-sm text-pc-muted">
    Cargando nota de venta...
  </div>

  <DocumentPageTemplate
    v-else
    v-model:mode="mode"
    v-model:print-audience="printAudience"
    :icon="sale.icon"
    :title="sale.saleNoteFolio"
    :subtitle="`Nota de venta · ${formatDateShort(sale.saleDate)}`"
    :readonly-title="true"
    :supports-client-print="true"
    :can-duplicate="false"
    :saving="saving"
    :special-actions="specialActions"
    :doc-ref="{
      module: 'sales',
      kind: sale.status,
      id: sale.id,
      icon: sale.icon,
      title: sale.saleNoteFolio,
      subtitle: sale.customerNameSnapshot ?? null,
      updatedAt: sale.updatedAt,
    }"
    @update:icon="sale.icon = $event"
    @save="handleSave"
    @cancel="handleCancel"
  >
    <template #properties>
      <PropertyRow icon="📅" label="Fecha">
        <span class="text-sm text-pc-text px-2">{{ formatDateShort(sale.saleDate) }}</span>
      </PropertyRow>

      <PropertyRow icon="👤" label="Cliente">
        <div v-if="isEdit" class="flex items-center gap-2 w-full">
          <div class="flex-1 min-w-0">
            <RelationPicker
              :model-value="sale.contactId"
              :options="contactOptions"
              placeholder="Público en general"
              @update:model-value="sale.contactId = $event"
            />
          </div>
          <DocRefChip v-if="linkedContactRef" :doc-ref="linkedContactRef" />
        </div>
        <div v-else class="px-2 text-sm text-pc-text">
          <DocRefChip v-if="linkedContactRef" :doc-ref="linkedContactRef" />
          <span v-else class="text-pc-muted">
            {{ sale.customerNameSnapshot || "Público en general" }}
          </span>
        </div>
      </PropertyRow>

      <PropertyRow icon="🚦" label="Estado">
        <SelectPill
          v-if="isEdit"
          :model-value="sale.status"
          :options="STATUS_OPTIONS"
          @update:model-value="sale.status = $event as SaleStatus"
        />
        <div v-else class="px-2">
          <PcBadge :tone="pillTone(STATUS_OPTIONS, sale.status)">
            {{ pillLabel(STATUS_OPTIONS, sale.status) }}
          </PcBadge>
        </div>
      </PropertyRow>

      <PropertyRow icon="🏛️" label="Facturación (futura)">
        <SelectPill
          v-if="isEdit"
          :model-value="sale.invoicingStatus"
          :options="INVOICING_OPTIONS"
          @update:model-value="sale.invoicingStatus = $event as InvoicingStatus"
        />
        <div v-else class="px-2">
          <PcBadge :tone="pillTone(INVOICING_OPTIONS, sale.invoicingStatus)">
            {{ pillLabel(INVOICING_OPTIONS, sale.invoicingStatus) }}
          </PcBadge>
        </div>
      </PropertyRow>

      <PropertyRow icon="💵" label="Pagado / Saldo">
        <div class="flex items-center gap-3 px-2 text-sm">
          <span class="text-pc-success font-medium">
            <MoneyText :scaled="sale.paidTotalScaled" />
          </span>
          <span class="text-pc-faint">/</span>
          <span class="text-pc-warn font-medium">
            Saldo: <MoneyText :scaled="sale.balanceDueScaled" />
          </span>
        </div>
      </PropertyRow>

      <PropertyRow icon="📝" label="Nota para cliente">
        <PcInlineInput
          v-if="isEdit"
          :model-value="sale.notesForCustomer ?? ''"
          placeholder="Mensaje visible en la nota..."
          @update:model-value="sale.notesForCustomer = $event"
        />
        <span v-else class="px-2 text-sm text-pc-text">
          {{ sale.notesForCustomer || "—" }}
        </span>
      </PropertyRow>

      <PropertyRow v-if="isEdit || sale.imagePath" icon="🖼️" label="Imagen">
        <ImageAttachmentField
          :model-value="sale.imagePath"
          :readonly="!isEdit"
          @update:model-value="sale.imagePath = $event"
        />
      </PropertyRow>
    </template>

    <!-- Conceptos de la Nota -->
    <section class="flex flex-col gap-2">
      <div class="flex items-center justify-between border-b border-pc-border pb-1.5">
        <h2 class="text-base font-semibold text-pc-text">Conceptos de la Nota</h2>
        <PcButton
          class="pc-no-print"
          size="sm"
          variant="soft"
          @click="addQId = quotations[0]?.id ?? null; addQQtyScaled = 10000; addQModalOpen = true"
        >
          + Agregar cotización
        </PcButton>
      </div>

      <div class="overflow-x-auto">
        <table class="w-full border-collapse text-sm">
          <thead>
            <tr class="border-b border-pc-border text-xs text-pc-muted">
              <th class="py-1.5 px-2 text-left font-medium">Concepto / Origen</th>
              <th class="py-1.5 px-2 text-right font-medium">Cant.</th>
              <th class="py-1.5 px-2 text-right font-medium">Unit. s/IVA</th>
              <th class="py-1.5 px-2 text-right font-medium">IVA</th>
              <th class="py-1.5 px-2 text-right font-medium">Subtotal s/IVA</th>
              <th class="py-1.5 px-2 text-right font-medium">Total c/IVA</th>
            </tr>
          </thead>
          <tbody>
            <tr
              v-for="item in sale.items"
              :key="item.id"
              class="border-b border-pc-border/60 hover:bg-pc-hover/40"
            >
              <td class="py-2 px-2">
                <div class="font-medium text-pc-text">{{ item.description }}</div>
                <div
                  v-if="item.quotationRef && (isEdit || printAudience === 'internal')"
                  class="mt-0.5 pc-no-print"
                >
                  <DocRefChip :doc-ref="item.quotationRef" :show-subtitle="true" />
                </div>
              </td>
              <td class="py-2 px-2 text-right tabular-nums">{{ formatQty(item.qtyScaled) }}</td>
              <td class="py-2 px-2 text-right">
                <MoneyText :scaled="item.unitPriceWithoutTaxScaled" muted />
              </td>
              <td class="py-2 px-2 text-right text-xs text-pc-muted">
                {{ formatPercent(item.taxRateBps) }}
              </td>
              <td class="py-2 px-2 text-right">
                <MoneyText :scaled="item.lineSubtotalWithoutTaxScaled" muted />
              </td>
              <td class="py-2 px-2 text-right font-semibold">
                <MoneyText :scaled="item.lineTotalWithTaxScaled" />
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </section>

    <!-- Desglose de Nota -->
    <Callout icon="🧾" tone="blue">
      <div class="grid grid-cols-2 sm:grid-cols-5 gap-3">
        <div>
          <div class="text-[11px] text-pc-muted">Subtotal sin IVA</div>
          <div class="text-base font-semibold text-pc-text">
            <MoneyText :scaled="sale.subtotalWithoutTaxScaled" />
          </div>
        </div>
        <div>
          <div class="text-[11px] text-pc-muted">IVA</div>
          <div class="text-base font-semibold text-pc-text">
            <MoneyText :scaled="sale.taxTotalScaled" />
          </div>
        </div>
        <div>
          <div class="text-[11px] text-pc-accent-strong font-medium">Total con IVA</div>
          <div class="text-lg font-bold text-pc-text">
            <MoneyText :scaled="sale.totalWithTaxScaled" />
          </div>
        </div>
        <div>
          <div class="text-[11px] text-pc-success font-medium">Pagado</div>
          <div class="text-base font-semibold text-pc-success">
            <MoneyText :scaled="sale.paidTotalScaled" />
          </div>
        </div>
        <div>
          <div class="text-[11px] text-pc-warn font-medium">Saldo pendiente</div>
          <div class="text-base font-semibold text-pc-warn">
            <MoneyText :scaled="sale.balanceDueScaled" />
          </div>
        </div>
      </div>
    </Callout>

    <!-- Pagos y Anticipos -->
    <section class="flex flex-col gap-2">
      <div class="flex items-center justify-between border-b border-pc-border pb-1.5">
        <h2 class="text-base font-semibold text-pc-text">💵 Pagos y Anticipos</h2>
        <PcButton
          class="pc-no-print"
          size="sm"
          variant="ink"
          @click="payAmountScaled = sale.balanceDueScaled; showPayForm = !showPayForm"
        >
          + Registrar pago
        </PcButton>
      </div>

      <div
        v-if="showPayForm"
        class="pc-no-print bg-pc-sidebar border border-pc-border rounded-[8px] p-3 flex flex-wrap items-end gap-3"
      >
        <div class="w-32">
          <label class="block text-[11px] text-pc-muted mb-1">Monto</label>
          <div class="bg-pc-bg border border-pc-border rounded-[6px] px-1">
            <MoneyInput
              :model-value="payAmountScaled"
              size="sm"
              @update:model-value="payAmountScaled = $event"
            />
          </div>
        </div>
        <div>
          <label class="block text-[11px] text-pc-muted mb-1">Método</label>
          <select
            v-model="payMethod"
            class="bg-pc-bg border border-pc-border rounded-[6px] px-2 py-1 text-xs outline-none cursor-pointer"
          >
            <option value="cash">Efectivo</option>
            <option value="transfer">Transferencia</option>
            <option value="card">Tarjeta</option>
            <option value="other">Otro</option>
          </select>
        </div>
        <div class="flex-1 min-w-[140px]">
          <label class="block text-[11px] text-pc-muted mb-1">Referencia</label>
          <input
            v-model="payRef"
            type="text"
            placeholder="Folio / últimos 4 dígitos"
            class="w-full bg-pc-bg border border-pc-border rounded-[6px] px-2 py-1 text-xs outline-none"
          />
        </div>
        <PcButton size="sm" variant="ink" @click="submitPayment">Guardar abono</PcButton>
      </div>

      <div v-if="sale.payments.length === 0" class="text-xs text-pc-faint py-2">
        Sin abonos registrados todavía.
      </div>
      <div v-else class="overflow-x-auto">
        <table class="w-full border-collapse text-sm">
          <thead>
            <tr class="border-b border-pc-border text-xs text-pc-muted">
              <th class="py-1.5 px-2 text-left font-medium">Fecha</th>
              <th class="py-1.5 px-2 text-left font-medium">Método</th>
              <th class="py-1.5 px-2 text-left font-medium">Referencia</th>
              <th class="py-1.5 px-2 text-right font-medium">Monto</th>
            </tr>
          </thead>
          <tbody>
            <tr v-for="p in sale.payments" :key="p.id" class="border-b border-pc-border/60">
              <td class="py-1.5 px-2 text-xs text-pc-muted">{{ formatDateShort(p.paidAt) }}</td>
              <td class="py-1.5 px-2 text-xs">{{ METHOD_LABELS[p.paymentMethod] }}</td>
              <td class="py-1.5 px-2 text-xs text-pc-muted">{{ p.referenceNumber || "—" }}</td>
              <td class="py-1.5 px-2 text-right font-medium text-pc-success">
                <MoneyText :scaled="p.amountScaled" />
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </section>

    <!-- Panel Interno de Ganancia Real (oculto en Versión Cliente) -->
    <template #internal>
      <InternalPanel
        :direct-cost-total-scaled="sale.totalCostScaled"
        :breakdown-items="[
          { label: 'Costo real congelado', amountScaled: sale.totalCostScaled },
          { label: 'Ingreso neto (s/IVA)', amountScaled: sale.subtotalWithoutTaxScaled },
        ]"
        :profit-margin-bps="sale.effectiveMarginBps"
        :effective-margin-bps="sale.effectiveMarginBps"
        :profit-amount-scaled="sale.grossProfitScaled"
        :editable-margin="false"
      />
    </template>

    <!-- Modal agregar cotización a la nota -->
    <Teleport to="body">
      <div
        v-if="addQModalOpen"
        class="pc-no-print fixed inset-0 z-50 bg-black/25 flex items-center justify-center px-4"
        @click.self="addQModalOpen = false"
      >
        <div class="w-full max-w-[420px] bg-pc-bg border border-pc-border rounded-[10px] shadow-xl p-5 flex flex-col gap-4">
          <div class="flex items-center justify-between">
            <h3 class="text-base font-semibold text-pc-text">Agregar cotización a la nota</h3>
            <button type="button" @click="addQModalOpen = false" class="text-pc-muted cursor-pointer">
              ✕
            </button>
          </div>
          <div class="flex flex-col gap-3">
            <div class="border border-pc-border rounded-[6px]">
              <RelationPicker
                :model-value="addQId"
                :options="quotationOptions"
                :allow-clear="false"
                placeholder="Elegir cotización..."
                @update:model-value="addQId = $event"
              />
            </div>
            <div>
              <label class="block text-xs text-pc-muted mb-1">Cantidad</label>
              <div class="border border-pc-border rounded-[6px] px-1">
                <QtyInput :model-value="addQQtyScaled" @update:model-value="addQQtyScaled = $event" />
              </div>
            </div>
          </div>
          <div class="flex justify-end gap-2">
            <PcButton variant="ghost" @click="addQModalOpen = false">Cancelar</PcButton>
            <PcButton variant="ink" :disabled="!addQId" @click="submitAddQuotation">Agregar</PcButton>
          </div>
        </div>
      </div>
    </Teleport>
  </DocumentPageTemplate>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { useRouter } from "vue-router";
import {
  api,
  formatDateShort,
  formatMoney,
  type ContactDto,
  type QuotationSummaryDto,
  type SalesKpiSummaryDto,
  type SaleSummaryDto,
} from "@pingu/core-contracts";
import {
  Callout,
  ModuleHomeTemplate,
  MoneyText,
  PcBadge,
  PcButton,
  QtyInput,
  RelationPicker,
  usePageShell,
  type ModuleHomeGroup,
  type RelationOption,
} from "@pingu/design-system";

const router = useRouter();
const { setPageMeta, refreshSidebar } = usePageShell();

const sales = ref<SaleSummaryDto[]>([]);
const summary = ref<SalesKpiSummaryDto>({
  revenueWithoutTaxScaled: 0,
  taxTotalScaled: 0,
  revenueWithTaxScaled: 0,
  grossProfitScaled: 0,
  receivablesScaled: 0,
  count: 0,
});

const modalOpen = ref(false);
const quotations = ref<QuotationSummaryDto[]>([]);
const contacts = ref<ContactDto[]>([]);
const pickedQuotationId = ref<string | null>(null);
const pickedContactId = ref<string | null>(null);
const qtyScaled = ref(10000);

const quotationOptions = computed<RelationOption[]>(() =>
  quotations.value.map((q) => ({
    id: q.id,
    icon: q.icon,
    title: `${q.folio} · ${q.title}`,
    subtitle: formatMoney(q.unitPriceWithTaxScaled),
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

const STATUS_META: Record<string, { label: string; tone: "neutral" | "blue" | "green" | "amber" | "red" }> = {
  open: { label: "Abierta", tone: "blue" },
  partial_paid: { label: "Pago parcial", tone: "amber" },
  paid: { label: "Pagada", tone: "green" },
  delivered: { label: "Entregada", tone: "green" },
  cancelled: { label: "Cancelada", tone: "red" },
};

const groups = computed<ModuleHomeGroup[]>(() => {
  const mk = (status: string, title: string): ModuleHomeGroup => ({
    key: status,
    title,
    items: sales.value
      .filter((s) => s.status === status)
      .map((s) => ({
        id: s.id,
        icon: s.icon,
        title: `${s.saleNoteFolio} · ${s.customerNameSnapshot || "Público en general"}`,
        meta: formatMoney(s.totalWithTaxScaled),
        badge: s.balanceDueScaled > 0 ? `Saldo ${formatMoney(s.balanceDueScaled)}` : "Liquidada",
        badgeTone: s.balanceDueScaled > 0 ? "amber" : "green",
        to: `/ventas/${s.id}`,
        docRef: {
          module: "sales",
          kind: s.status,
          id: s.id,
          icon: s.icon,
          title: s.saleNoteFolio,
          subtitle: s.customerNameSnapshot ?? null,
          updatedAt: s.updatedAt,
        },
      })),
  });
  return [
    mk("open", "🔵 Abiertas"),
    mk("partial_paid", "🟡 Pago parcial"),
    mk("paid", "🟢 Pagadas"),
    mk("delivered", "📦 Entregadas"),
  ];
});

async function load() {
  const now = new Date();
  const fromMs = new Date(now.getFullYear(), now.getMonth(), 1).getTime();
  const toMs = new Date(now.getFullYear(), now.getMonth() + 1, 0, 23, 59, 59, 999).getTime();

  const [list, kpi] = await Promise.all([
    api.sales.list(),
    api.sales.summary(fromMs, toMs),
  ]);
  sales.value = list;
  summary.value = kpi;
}

async function openModal() {
  const [qs, cs] = await Promise.all([api.quotations.list(), api.contacts.list()]);
  quotations.value = qs;
  contacts.value = cs;
  pickedQuotationId.value = qs[0]?.id ?? null;
  pickedContactId.value = qs[0]?.contactId ?? null;
  qtyScaled.value = 10000;
  modalOpen.value = true;
}

async function confirmCreate() {
  if (!pickedQuotationId.value) return;
  const sale = await api.sales.createFromQuotation(
    pickedQuotationId.value,
    qtyScaled.value,
    pickedContactId.value,
  );
  modalOpen.value = false;
  refreshSidebar();
  await router.push(`/ventas/${sale.id}`);
}

onMounted(() => {
  setPageMeta({
    breadcrumbs: [{ icon: "🧾", label: "Ventas" }],
  });
  load();
});
</script>

<template>
  <ModuleHomeTemplate
    icon="🧾"
    title="Ventas y Notas"
    description="Notas de venta generadas desde cotizaciones, control de abonos y ganancia bruta real"
    :groups="groups"
    @changed="load"
  >
    <template #actions>
      <PcButton variant="ink" size="sm" @click="openModal">
        + Nueva venta desde cotización
      </PcButton>
    </template>

    <template #summary>
      <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-3">
        <Callout icon="🧾" tone="blue">
          <div class="text-[11px] text-pc-muted">Ventas del mes (c/IVA)</div>
          <div class="text-lg font-bold text-pc-text mt-0.5">
            <MoneyText :scaled="summary.revenueWithTaxScaled" />
          </div>
          <div class="text-[11px] text-pc-faint">{{ summary.count }} notas</div>
        </Callout>

        <Callout icon="🧮" tone="neutral">
          <div class="text-[11px] text-pc-muted">Ingreso neto (s/IVA)</div>
          <div class="text-lg font-semibold text-pc-text mt-0.5">
            <MoneyText :scaled="summary.revenueWithoutTaxScaled" />
          </div>
          <div class="text-[11px] text-pc-faint">
            IVA: <MoneyText :scaled="summary.taxTotalScaled" muted />
          </div>
        </Callout>

        <Callout icon="📈" tone="green">
          <div class="text-[11px] text-pc-success font-medium">Ganancia bruta real</div>
          <div class="text-lg font-bold text-pc-success mt-0.5">
            <MoneyText :scaled="summary.grossProfitScaled" />
          </div>
          <div class="text-[11px] text-pc-muted">Sobre montos sin IVA</div>
        </Callout>

        <Callout icon="⏳" tone="amber">
          <div class="text-[11px] text-pc-warn font-medium">Por cobrar</div>
          <div class="text-lg font-bold text-pc-warn mt-0.5">
            <MoneyText :scaled="summary.receivablesScaled" />
          </div>
          <div class="text-[11px] text-pc-muted">Saldo pendiente del mes</div>
        </Callout>
      </div>
    </template>

    <template #table>
      <div class="border border-pc-border rounded-[8px] overflow-hidden">
        <table class="w-full text-sm border-collapse">
          <thead>
            <tr class="bg-pc-sidebar border-b border-pc-border text-xs text-pc-muted">
              <th class="py-2 px-3 text-left font-medium">Folio</th>
              <th class="py-2 px-3 text-left font-medium">Cliente</th>
              <th class="py-2 px-3 text-left font-medium">Estado</th>
              <th class="py-2 px-3 text-right font-medium">Subtotal s/IVA</th>
              <th class="py-2 px-3 text-right font-medium">Total c/IVA</th>
              <th class="py-2 px-3 text-right font-medium">Ganancia</th>
              <th class="py-2 px-3 text-right font-medium">Saldo</th>
              <th class="py-2 px-3 text-right font-medium">Fecha</th>
            </tr>
          </thead>
          <tbody>
            <tr
              v-for="s in sales"
              :key="s.id"
              @click="router.push(`/ventas/${s.id}`)"
              class="border-b border-pc-border/60 hover:bg-pc-hover/50 cursor-pointer transition-colors"
            >
              <td class="py-2 px-3 font-medium text-pc-text">
                <span class="mr-2">{{ s.icon }}</span>{{ s.saleNoteFolio }}
              </td>
              <td class="py-2 px-3 text-pc-muted">{{ s.customerNameSnapshot || "Público en general" }}</td>
              <td class="py-2 px-3">
                <PcBadge :tone="STATUS_META[s.status]?.tone ?? 'neutral'">
                  {{ STATUS_META[s.status]?.label ?? s.status }}
                </PcBadge>
              </td>
              <td class="py-2 px-3 text-right tabular-nums text-pc-muted">
                {{ formatMoney(s.subtotalWithoutTaxScaled) }}
              </td>
              <td class="py-2 px-3 text-right tabular-nums font-semibold">
                {{ formatMoney(s.totalWithTaxScaled) }}
              </td>
              <td class="py-2 px-3 text-right tabular-nums text-pc-success font-medium">
                {{ formatMoney(s.grossProfitScaled) }}
              </td>
              <td class="py-2 px-3 text-right tabular-nums text-pc-warn">
                {{ formatMoney(s.balanceDueScaled) }}
              </td>
              <td class="py-2 px-3 text-right text-xs text-pc-faint">
                {{ formatDateShort(s.saleDate) }}
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </template>
  </ModuleHomeTemplate>

  <Teleport to="body">
    <div
      v-if="modalOpen"
      class="fixed inset-0 z-50 bg-black/25 flex items-center justify-center px-4"
      @click.self="modalOpen = false"
    >
      <div class="w-full max-w-[440px] bg-pc-bg border border-pc-border rounded-[10px] shadow-xl p-5 flex flex-col gap-4">
        <div class="flex items-center justify-between">
          <h3 class="text-base font-semibold text-pc-text">🧾 Nueva venta desde cotización</h3>
          <button type="button" @click="modalOpen = false" class="text-pc-muted cursor-pointer">✕</button>
        </div>

        <div class="flex flex-col gap-3">
          <div>
            <label class="block text-xs text-pc-muted mb-1">Cotización origen</label>
            <div class="border border-pc-border rounded-[6px]">
              <RelationPicker
                :model-value="pickedQuotationId"
                :options="quotationOptions"
                :allow-clear="false"
                placeholder="Elegir cotización..."
                @update:model-value="pickedQuotationId = $event"
              />
            </div>
          </div>

          <div>
            <label class="block text-xs text-pc-muted mb-1">Cantidad</label>
            <div class="border border-pc-border rounded-[6px] px-1">
              <QtyInput :model-value="qtyScaled" @update:model-value="qtyScaled = $event" />
            </div>
          </div>

          <div>
            <label class="block text-xs text-pc-muted mb-1">Cliente (opcional)</label>
            <div class="border border-pc-border rounded-[6px]">
              <RelationPicker
                :model-value="pickedContactId"
                :options="contactOptions"
                placeholder="Público en general"
                @update:model-value="pickedContactId = $event"
              />
            </div>
          </div>
        </div>

        <div class="flex justify-end gap-2 pt-2">
          <PcButton variant="ghost" @click="modalOpen = false">Cancelar</PcButton>
          <PcButton variant="ink" :disabled="!pickedQuotationId" @click="confirmCreate">
            Crear Nota
          </PcButton>
        </div>
      </div>
    </div>
  </Teleport>
</template>

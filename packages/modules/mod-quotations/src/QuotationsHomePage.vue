<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { useRouter } from "vue-router";
import {
  api,
  formatDateShort,
  formatMoney,
  type QuotationSummaryDto,
  type QuotationType,
} from "@pingu/core-contracts";
import {
  ModuleHomeTemplate,
  PcBadge,
  PcButton,
  usePageShell,
  type ModuleHomeGroup,
} from "@pingu/design-system";

const router = useRouter();
const { setPageMeta } = usePageShell();

const quotations = ref<QuotationSummaryDto[]>([]);

const STATUS_BADGE: Record<string, { label: string; tone: "neutral" | "blue" | "green" | "amber" }> = {
  draft: { label: "Borrador", tone: "neutral" },
  ready: { label: "Lista", tone: "blue" },
  sent: { label: "Enviada", tone: "green" },
  archived: { label: "Archivada", tone: "amber" },
};

const groups = computed<ModuleHomeGroup[]>(() => {
  const mapGroup = (type: QuotationType, key: string, title: string): ModuleHomeGroup => ({
    key,
    title,
    items: quotations.value
      .filter((q) => q.quotationType === type)
      .map((q) => ({
        id: q.id,
        icon: q.icon,
        title: q.title,
        meta: formatMoney(q.totalWithTaxScaled),
        badge: STATUS_BADGE[q.status]?.label ?? q.status,
        badgeTone: STATUS_BADGE[q.status]?.tone ?? "neutral",
        to: `/cotizaciones/${q.id}`,
        docRef: {
          module: "quotations",
          kind: q.quotationType,
          id: q.id,
          icon: q.icon,
          title: q.title,
          subtitle: q.folio,
          updatedAt: q.updatedAt,
        },
      })),
  });

  return [
    mapGroup("product_sale", "product_sale", "🛒 Productos"),
    mapGroup("production", "production", "🏭 Producción"),
    mapGroup("service", "service", "🛠️ Servicios"),
  ];
});

async function load() {
  quotations.value = await api.quotations.list();
}

async function createQuotation(type: QuotationType) {
  await router.push({
    path: "/cotizaciones/nuevo",
    query: { mode: "edit", type },
  });
}

onMounted(() => {
  setPageMeta({
    breadcrumbs: [{ icon: "📄", label: "Cotizaciones" }],
  });
  load();
});
</script>

<template>
  <ModuleHomeTemplate
    icon="📄"
    title="Cotizaciones"
    description="Cotiza venta directa de productos, fabricación por lote/pieza o servicios, y convierte a ventas en 1 clic"
    :groups="groups"
    @changed="load"
  >
    <template #actions>
      <PcButton variant="soft" size="sm" @click="createQuotation('product_sale')">
        + Productos
      </PcButton>
      <PcButton variant="ink" size="sm" @click="createQuotation('production')">
        + Producción
      </PcButton>
      <PcButton variant="soft" size="sm" @click="createQuotation('service')">
        + Servicio
      </PcButton>
    </template>

    <template #table>
      <div class="border border-pc-border rounded-[8px] overflow-hidden">
        <table class="w-full text-sm border-collapse">
          <thead>
            <tr class="bg-pc-sidebar border-b border-pc-border text-xs text-pc-muted">
              <th class="py-2 px-3 text-left font-medium">Folio</th>
              <th class="py-2 px-3 text-left font-medium">Título</th>
              <th class="py-2 px-3 text-left font-medium">Tipo</th>
              <th class="py-2 px-3 text-left font-medium">Cliente</th>
              <th class="py-2 px-3 text-left font-medium">Estado</th>
              <th class="py-2 px-3 text-right font-medium">Total c/IVA</th>
              <th class="py-2 px-3 text-right font-medium">Actualizado</th>
            </tr>
          </thead>
          <tbody>
            <tr
              v-for="q in quotations"
              :key="q.id"
              @click="router.push(`/cotizaciones/${q.id}`)"
              class="border-b border-pc-border/60 hover:bg-pc-hover/50 cursor-pointer transition-colors"
            >
              <td class="py-2 px-3 text-xs text-pc-muted font-mono">{{ q.folio }}</td>
              <td class="py-2 px-3 font-medium text-pc-text">
                <span class="mr-2">{{ q.icon }}</span>{{ q.title }}
              </td>
              <td class="py-2 px-3 text-xs text-pc-muted">
                {{ q.quotationType === 'production' ? 'Producción' : q.quotationType === 'service' ? 'Servicio' : 'Productos' }}
              </td>
              <td class="py-2 px-3 text-pc-muted">{{ q.contactName || "Sin cliente (reutilizable)" }}</td>
              <td class="py-2 px-3">
                <PcBadge :tone="STATUS_BADGE[q.status]?.tone ?? 'neutral'">
                  {{ STATUS_BADGE[q.status]?.label ?? q.status }}
                </PcBadge>
              </td>
              <td class="py-2 px-3 text-right font-semibold tabular-nums">
                {{ formatMoney(q.totalWithTaxScaled) }}
              </td>
              <td class="py-2 px-3 text-right text-xs text-pc-faint">
                {{ formatDateShort(q.updatedAt) }}
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </template>
  </ModuleHomeTemplate>
</template>

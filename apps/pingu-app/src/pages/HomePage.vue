<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { useRouter } from "vue-router";
import {
  api,
  formatDateShort,
  type DocRef,
  type QuotationType,
} from "@pingu/core-contracts";
import { DocRefChip, usePageShell } from "@pingu/design-system";

const router = useRouter();
const { setPageMeta } = usePageShell();

const businessName = ref("Mi Negocio");
const syncModeLabel = ref("Espacio 100% Local");
const recentDocs = ref<DocRef[]>([]);

const greeting = computed(() => {
  const hr = new Date().getHours();
  if (hr < 12) return "Buenos días";
  if (hr < 19) return "Buenas tardes";
  return "Buenas noches";
});

async function quickQuotation(type: QuotationType) {
  await router.push({
    path: "/cotizaciones/nuevo",
    query: { mode: "edit", type },
  });
}

async function quickContact() {
  await router.push({
    path: "/contactos/nuevo",
    query: { mode: "edit", type: "customer" },
  });
}

onMounted(async () => {
  setPageMeta({
    breadcrumbs: [{ icon: "🏠", label: "Inicio" }],
  });
  const boot = await api.app.bootstrap();
  businessName.value = boot.settings.businessDisplayName || boot.settings.name;
  syncModeLabel.value =
    boot.settings.syncMode === "hybrid_cloud" ? "Espacio en la Nube" : "Espacio 100% Local";
  recentDocs.value = boot.recentDocs;
});
</script>

<template>
  <div class="max-w-[920px] mx-auto px-4 sm:px-8 py-6 sm:py-12">
    <div class="mb-7 sm:mb-9">
      <div class="text-xs font-medium text-pc-muted mb-1">{{ businessName }} · {{ syncModeLabel }}</div>
      <h1 class="text-2xl sm:text-3xl font-bold tracking-tight text-pc-text">
        {{ greeting }} 🐧
      </h1>
      <p class="text-sm text-pc-muted mt-1">
        Cada módulo organiza sus documentos de trabajo y enlaza cotizaciones con notas de venta.
      </p>
    </div>

    <!-- Acciones rápidas -->
    <section class="mb-8 sm:mb-10">
      <h2 class="text-xs font-semibold uppercase tracking-wider text-pc-faint mb-3">
        Crear documento
      </h2>
      <div class="grid grid-cols-2 lg:grid-cols-3 gap-2.5 sm:gap-3">
        <button
          type="button"
          @click="quickQuotation('production')"
          class="text-left p-3 sm:p-4 rounded-[8px] border border-pc-border bg-pc-sidebar/60 hover:bg-pc-hover transition-colors cursor-pointer"
        >
          <div class="text-xl sm:text-2xl mb-1.5 sm:mb-2">🏭</div>
          <div class="text-xs sm:text-sm font-semibold text-pc-text">Cotización de Producción</div>
          <div class="text-[11px] sm:text-xs text-pc-muted mt-0.5 line-clamp-2 sm:line-clamp-none">
            Materiales (g/kg), máquinas, electricidad, mano de obra y % beneficio
          </div>
        </button>

        <button
          type="button"
          @click="quickQuotation('product_sale')"
          class="text-left p-3 sm:p-4 rounded-[8px] border border-pc-border bg-pc-sidebar/60 hover:bg-pc-hover transition-colors cursor-pointer"
        >
          <div class="text-xl sm:text-2xl mb-1.5 sm:mb-2">🛒</div>
          <div class="text-xs sm:text-sm font-semibold text-pc-text">Cotización de Productos</div>
          <div class="text-[11px] sm:text-xs text-pc-muted mt-0.5 line-clamp-2 sm:line-clamp-none">
            Venta directa de productos terminados con desglose s/IVA y c/IVA
          </div>
        </button>

        <button
          type="button"
          @click="quickQuotation('service')"
          class="text-left p-3 sm:p-4 rounded-[8px] border border-pc-border bg-pc-sidebar/60 hover:bg-pc-hover transition-colors cursor-pointer"
        >
          <div class="text-xl sm:text-2xl mb-1.5 sm:mb-2">🛠️</div>
          <div class="text-xs sm:text-sm font-semibold text-pc-text">Cotización de Servicio</div>
          <div class="text-[11px] sm:text-xs text-pc-muted mt-0.5 line-clamp-2 sm:line-clamp-none">
            Reparaciones, diseño o comisiones con actividades y refacciones
          </div>
        </button>

        <button
          type="button"
          @click="router.push('/tareas')"
          class="text-left p-3 sm:p-4 rounded-[8px] border border-pc-border bg-pc-bg hover:bg-pc-hover transition-colors cursor-pointer"
        >
          <div class="text-xl sm:text-2xl mb-1.5 sm:mb-2">📋</div>
          <div class="text-xs sm:text-sm font-semibold text-pc-text">Cola de Producción</div>
          <div class="text-[11px] sm:text-xs text-pc-muted mt-0.5 line-clamp-2 sm:line-clamp-none">
            Gestor de pedidos activos priorizados por pago, venta, entrega y cliente
          </div>
        </button>

        <button
          type="button"
          @click="router.push('/ventas')"
          class="text-left p-3 sm:p-4 rounded-[8px] border border-pc-border bg-pc-bg hover:bg-pc-hover transition-colors cursor-pointer"
        >
          <div class="text-xl sm:text-2xl mb-1.5 sm:mb-2">🧾</div>
          <div class="text-xs sm:text-sm font-semibold text-pc-text">Ventas y Notas</div>
          <div class="text-[11px] sm:text-xs text-pc-muted mt-0.5 line-clamp-2 sm:line-clamp-none">
            Notas de venta, abonos y ganancias reales del mes
          </div>
        </button>

        <button
          type="button"
          @click="quickContact"
          class="text-left p-3 sm:p-4 rounded-[8px] border border-pc-border bg-pc-bg hover:bg-pc-hover transition-colors cursor-pointer"
        >
          <div class="text-xl sm:text-2xl mb-1.5 sm:mb-2">👤</div>
          <div class="text-xs sm:text-sm font-semibold text-pc-text">Nuevo Contacto</div>
          <div class="text-[11px] sm:text-xs text-pc-muted mt-0.5 line-clamp-2 sm:line-clamp-none">
            Registrar un cliente o proveedor
          </div>
        </button>

        <button
          type="button"
          @click="router.push('/catalogo')"
          class="text-left p-3 sm:p-4 rounded-[8px] border border-pc-border bg-pc-bg hover:bg-pc-hover transition-colors cursor-pointer"
        >
          <div class="text-xl sm:text-2xl mb-1.5 sm:mb-2">📦</div>
          <div class="text-xs sm:text-sm font-semibold text-pc-text">Explorar Catálogo</div>
          <div class="text-[11px] sm:text-xs text-pc-muted mt-0.5 line-clamp-2 sm:line-clamp-none">
            Materiales, máquinas, productos y tarifas base
          </div>
        </button>
      </div>
    </section>

    <!-- Visitados recientemente -->
    <section>
      <h2 class="text-xs font-semibold uppercase tracking-wider text-pc-faint mb-3">
        Documentos recientes
      </h2>
      <div v-if="recentDocs.length === 0" class="text-sm text-pc-faint py-4">
        Sin documentos recientes todavía.
      </div>
      <div v-else class="grid grid-cols-1 sm:grid-cols-2 gap-2">
        <div
          v-for="doc in recentDocs"
          :key="doc.module + ':' + doc.id"
          class="flex items-center justify-between px-3 py-2 rounded-[8px] border border-pc-border/70 hover:bg-pc-hover/50 transition-colors"
        >
          <DocRefChip :doc-ref="doc" :show-subtitle="true" />
          <span class="text-[11px] text-pc-faint shrink-0 ml-2">
            {{ formatDateShort(doc.updatedAt) }}
          </span>
        </div>
      </div>
    </section>
  </div>
</template>

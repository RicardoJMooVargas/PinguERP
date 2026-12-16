<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { useRouter } from "vue-router";
import {
  api,
  formatDateShort,
  formatMoney,
  type CategoryDto,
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
const categories = ref<CategoryDto[]>([]);

const searchQuery = ref("");
const selectedCategoryId = ref<string>("");
const selectedType = ref<string>("");
const selectedStatus = ref<string>("");

const creatingCategory = ref(false);
const newCategoryName = ref("");
const categoryBusy = ref(false);
const categoryError = ref<string | null>(null);
const confirmDeleteCatId = ref<string | null>(null);

const STATUS_BADGE: Record<string, { label: string; tone: "neutral" | "blue" | "green" | "amber" }> = {
  draft: { label: "Borrador", tone: "neutral" },
  ready: { label: "Lista", tone: "blue" },
  sent: { label: "Enviada", tone: "green" },
  archived: { label: "Archivada", tone: "amber" },
};

const filteredQuotations = computed(() => {
  const q = searchQuery.value.trim().toLowerCase();
  return quotations.value.filter((item) => {
    if (selectedType.value && item.quotationType !== selectedType.value) return false;
    if (selectedStatus.value && item.status !== selectedStatus.value) return false;
    if (selectedCategoryId.value === "__none__") {
      if (item.categoryId) return false;
    } else if (selectedCategoryId.value) {
      if (item.categoryId !== selectedCategoryId.value) return false;
    }
    if (q) {
      const hay = [
        item.folio,
        item.title,
        item.contactName ?? "",
        item.categoryName ?? "",
      ]
        .join(" ")
        .toLowerCase();
      if (!hay.includes(q)) return false;
    }
    return true;
  });
});

const hasActiveFilters = computed(
  () =>
    Boolean(
      searchQuery.value.trim() ||
        selectedCategoryId.value ||
        selectedType.value ||
        selectedStatus.value,
    ),
);

function clearFilters() {
  searchQuery.value = "";
  selectedCategoryId.value = "";
  selectedType.value = "";
  selectedStatus.value = "";
}

const groups = computed<ModuleHomeGroup[]>(() => {
  const mapGroup = (type: QuotationType, key: string, title: string): ModuleHomeGroup => ({
    key,
    title,
    items: filteredQuotations.value
      .filter((q) => q.quotationType === type)
      .map((q) => ({
        id: q.id,
        icon: q.icon,
        title: q.title,
        meta: q.categoryName
          ? `${q.categoryName} · ${formatMoney(q.totalWithTaxScaled)}`
          : formatMoney(q.totalWithTaxScaled),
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

  const allGroups: ModuleHomeGroup[] = [
    mapGroup("product_sale", "product_sale", "🛒 Productos"),
    mapGroup("production", "production", "🏭 Producción"),
    mapGroup("service", "service", "🛠️ Servicios"),
  ];
  return selectedType.value
    ? allGroups.filter((g) => g.key === selectedType.value)
    : allGroups;
});

async function load() {
  const [list, cats] = await Promise.all([
    api.quotations.list(),
    api.quotations.listCategories(),
  ]);
  quotations.value = list;
  categories.value = cats;
}

async function handleCreateCategory() {
  const trimmed = newCategoryName.value.trim();
  if (!trimmed || categoryBusy.value) return;
  categoryBusy.value = true;
  categoryError.value = null;
  try {
    const created = await api.quotations.createCategory(trimmed, "quotation");
    if (!categories.value.some((c) => c.id === created.id)) {
      categories.value.push(created);
      categories.value.sort((a, b) => a.name.localeCompare(b.name));
    }
    selectedCategoryId.value = created.id;
    newCategoryName.value = "";
    creatingCategory.value = false;
  } catch (e) {
    categoryError.value = String(e);
  } finally {
    categoryBusy.value = false;
  }
}

async function handleDeleteCategory(id: string) {
  if (confirmDeleteCatId.value !== id) {
    confirmDeleteCatId.value = id;
    return;
  }
  categoryBusy.value = true;
  categoryError.value = null;
  try {
    await api.quotations.deleteCategory(id);
    if (selectedCategoryId.value === id) selectedCategoryId.value = "";
    confirmDeleteCatId.value = null;
    await load();
  } catch (e) {
    categoryError.value = String(e);
  } finally {
    categoryBusy.value = false;
  }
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

    <template #summary>
      <div class="flex flex-col gap-3 p-3.5 rounded-[10px] border border-pc-border bg-pc-sidebar/40">
        <!-- Búsqueda y selects -->
        <div class="flex flex-wrap items-center gap-2">
          <input
            v-model="searchQuery"
            type="text"
            placeholder="Buscar por folio, título, cliente o categoría..."
            class="flex-1 min-w-[200px] px-3 py-1.5 text-sm bg-pc-bg border border-pc-border rounded-[7px] text-pc-text placeholder:text-pc-faint outline-none focus:border-pc-accent-strong"
          />

          <select
            v-model="selectedType"
            class="px-2.5 py-1.5 text-xs bg-pc-bg border border-pc-border rounded-[7px] text-pc-text outline-none cursor-pointer"
          >
            <option value="">Todos los tipos</option>
            <option value="production">🏭 Producción</option>
            <option value="product_sale">🛒 Productos</option>
            <option value="service">🛠️ Servicio</option>
          </select>

          <select
            v-model="selectedStatus"
            class="px-2.5 py-1.5 text-xs bg-pc-bg border border-pc-border rounded-[7px] text-pc-text outline-none cursor-pointer"
          >
            <option value="">Todos los estados</option>
            <option value="draft">Borrador</option>
            <option value="ready">Lista</option>
            <option value="sent">Enviada</option>
            <option value="archived">Archivada</option>
          </select>

          <PcButton
            v-if="hasActiveFilters"
            size="sm"
            variant="ghost"
            @click="clearFilters"
          >
            Limpiar filtros
          </PcButton>

          <span class="text-xs text-pc-muted ml-auto tabular-nums">
            {{ filteredQuotations.length }} de {{ quotations.length }}
          </span>
        </div>

        <!-- Categorías (pills + creación inline) -->
        <div class="flex flex-wrap items-center gap-1.5">
          <span class="text-xs text-pc-muted mr-1">🏷️ Categorías:</span>

          <button
            type="button"
            @click="selectedCategoryId = ''"
            class="px-2.5 py-1 rounded-full text-xs font-medium border transition-colors cursor-pointer"
            :class="
              selectedCategoryId === ''
                ? 'bg-pc-accent text-pc-text border-pc-accent-strong'
                : 'bg-pc-bg text-pc-muted border-pc-border hover:text-pc-text'
            "
          >
            Todas
          </button>

          <button
            type="button"
            @click="selectedCategoryId = '__none__'"
            class="px-2.5 py-1 rounded-full text-xs font-medium border transition-colors cursor-pointer"
            :class="
              selectedCategoryId === '__none__'
                ? 'bg-pc-accent text-pc-text border-pc-accent-strong'
                : 'bg-pc-bg text-pc-muted border-pc-border hover:text-pc-text'
            "
          >
            Sin categoría
          </button>

          <div
            v-for="cat in categories"
            :key="cat.id"
            class="group inline-flex items-center rounded-full border text-xs transition-colors"
            :class="
              selectedCategoryId === cat.id
                ? 'bg-pc-accent text-pc-text border-pc-accent-strong font-medium'
                : 'bg-pc-bg text-pc-muted border-pc-border hover:text-pc-text'
            "
          >
            <button
              type="button"
              @click="selectedCategoryId = selectedCategoryId === cat.id ? '' : cat.id"
              class="pl-2.5 pr-1.5 py-1 cursor-pointer"
            >
              {{ cat.name }}
            </button>
            <button
              type="button"
              :title="confirmDeleteCatId === cat.id ? 'Clic de nuevo para confirmar eliminación' : 'Eliminar categoría'"
              @click="handleDeleteCategory(cat.id)"
              class="pr-2 pl-0.5 py-1 text-[11px] opacity-60 hover:opacity-100 cursor-pointer"
              :class="confirmDeleteCatId === cat.id ? 'text-red-500 opacity-100 font-bold' : ''"
            >
              {{ confirmDeleteCatId === cat.id ? '✓?' : '×' }}
            </button>
          </div>

          <form
            v-if="creatingCategory"
            @submit.prevent="handleCreateCategory"
            class="inline-flex items-center gap-1"
          >
            <input
              v-model="newCategoryName"
              type="text"
              placeholder="Nueva categoría..."
              autofocus
              class="w-36 px-2 py-0.5 text-xs bg-pc-bg border border-pc-accent-strong rounded-md text-pc-text outline-none"
            />
            <PcButton size="sm" variant="ink" type="submit" :disabled="categoryBusy">
              Guardar
            </PcButton>
            <PcButton
              size="sm"
              variant="ghost"
              type="button"
              @click="creatingCategory = false; newCategoryName = ''"
            >
              Cancelar
            </PcButton>
          </form>

          <button
            v-else
            type="button"
            @click="creatingCategory = true"
            class="px-2.5 py-1 rounded-full text-xs border border-dashed border-pc-border text-pc-muted hover:text-pc-text hover:border-pc-accent-strong transition-colors cursor-pointer"
          >
            + Categoría
          </button>
        </div>

        <p v-if="categoryError" class="text-xs text-red-500">{{ categoryError }}</p>
      </div>
    </template>

    <template #table>
      <div class="border border-pc-border rounded-[8px] overflow-x-auto">
        <table class="w-full min-w-[740px] text-sm border-collapse">
          <thead>
            <tr class="bg-pc-sidebar border-b border-pc-border text-xs text-pc-muted">
              <th class="py-2 px-3 text-left font-medium">Folio</th>
              <th class="py-2 px-3 text-left font-medium">Título</th>
              <th class="py-2 px-3 text-left font-medium">Tipo</th>
              <th class="py-2 px-3 text-left font-medium">Categoría</th>
              <th class="py-2 px-3 text-left font-medium">Cliente</th>
              <th class="py-2 px-3 text-left font-medium">Estado</th>
              <th class="py-2 px-3 text-right font-medium">Total c/IVA</th>
              <th class="py-2 px-3 text-right font-medium">Actualizado</th>
            </tr>
          </thead>
          <tbody>
            <tr
              v-for="q in filteredQuotations"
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
              <td class="py-2 px-3">
                <PcBadge v-if="q.categoryName" tone="blue">{{ q.categoryName }}</PcBadge>
                <span v-else class="text-xs text-pc-faint">—</span>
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
            <tr v-if="filteredQuotations.length === 0">
              <td colspan="8" class="py-6 text-center text-xs text-pc-muted">
                No hay cotizaciones que coincidan con los filtros activos.
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </template>
  </ModuleHomeTemplate>
</template>

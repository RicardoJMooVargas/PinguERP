<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import { useRoute, useRouter } from "vue-router";
import {
  api,
  formatPercent,
  formatQty,
  type CatalogItemDetailDto,
  type CatalogItemKind,
  type ContactDto,
  type DocumentMode,
  type PricingMode,
  type UnitDto,
} from "@pingu/core-contracts";
import {
  Callout,
  DocRefChip,
  DocumentPageTemplate,
  MoneyInput,
  MoneyText,
  PcBadge,
  PcInlineInput,
  PercentInput,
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

const isNew = computed(() => route.name === "catalog-item-new" || !route.params.id);
const mode = ref<DocumentMode>("view");
const saving = ref(false);
const isEdit = computed(() => mode.value === "edit");

const item = ref<CatalogItemDetailDto | null>(null);
const units = ref<UnitDto[]>([]);
const suppliers = ref<ContactDto[]>([]);
const loading = ref(true);

const KIND_OPTIONS: PillOption[] = [
  { value: "product", label: "Producto", tone: "blue" },
  { value: "material", label: "Material", tone: "green" },
  { value: "supply", label: "Insumo", tone: "amber" },
  { value: "service", label: "Servicio", tone: "neutral" },
];

const PRICING_MODE_OPTIONS: PillOption[] = [
  { value: "cost_plus_margin", label: "Costo + % Beneficio", tone: "blue" },
  { value: "fixed_price", label: "Precio fijo s/IVA", tone: "neutral" },
];

const KIND_ICON: Record<CatalogItemKind, string> = {
  product: "🛍️",
  material: "🧵",
  supply: "📦",
  service: "🛠️",
};

const supplierOptions = computed<RelationOption[]>(() =>
  suppliers.value.map((s) => ({
    id: s.id,
    icon: s.icon,
    title: s.displayName,
    subtitle: s.phone,
  })),
);

const supplierName = computed(() => {
  if (!item.value?.supplierContactId) return null;
  return suppliers.value.find((s) => s.id === item.value?.supplierContactId)?.displayName ?? null;
});

function unitLabel(id: string) {
  const u = units.value.find((x) => x.id === id);
  return u ? `${u.name} (${u.code})` : id;
}

function pillLabel(options: PillOption[], val: string) {
  return options.find((o) => o.value === val)?.label ?? val;
}
function pillTone(options: PillOption[], val: string) {
  return options.find((o) => o.value === val)?.tone ?? "neutral";
}

function createBlankItem(kind: CatalogItemKind): CatalogItemDetailDto {
  const now = Date.now();
  return {
    id: "",
    itemKind: kind,
    icon: KIND_ICON[kind] ?? "📦",
    sku: null,
    barcode: null,
    name: "",
    description: null,
    supplierContactId: null,
    purchaseUnitId: kind === "material" ? "kg" : "unit",
    purchasePackQtyScaled: 10000,
    purchaseCostScaled: 0,
    defaultUsageUnitId: kind === "material" ? "g" : "unit",
    pricingMode: "cost_plus_margin",
    defaultProfitMarginBps: 10000,
    taxRateBps: 1600,
    salePriceWithoutTaxScaled: 0,
    salePriceWithTaxScaled: 0,
    trackInventory: false,
    minStockScaled: 0,
    isActive: true,
    version: 1,
    createdAt: now,
    updatedAt: now,
    usedIn: [],
  };
}

function syncMeta() {
  if (!item.value) return;
  setPageMeta({
    breadcrumbs: [
      { icon: "📦", label: "Catálogo", to: "/catalogo" },
      {
        icon: item.value.icon,
        label: item.value.name || (isNew.value ? "Nuevo recurso" : "Sin nombre"),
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
              if (!item.value) return;
              await api.catalog.deleteItem(item.value.id);
              refreshSidebar();
              await router.push("/catalogo");
            },
          },
        ],
  });
}

async function loadFromRoute() {
  loading.value = true;
  const [un, sup] = await Promise.all([
    api.settings.listUnits(),
    api.contacts.list("supplier"),
  ]);
  units.value = un;
  suppliers.value = sup;

  if (isNew.value) {
    mode.value = "edit";
    const fromId =
      typeof route.query.from === "string" && route.query.from
        ? route.query.from
        : null;
    if (fromId) {
      const src = await api.catalog.getItem(fromId);
      item.value = {
        ...src,
        id: "",
        name: `${src.name} (copia)`,
        usedIn: [],
      };
    } else {
      const rawKind = route.query.kind;
      const kind: CatalogItemKind =
        rawKind === "product" ||
        rawKind === "material" ||
        rawKind === "supply" ||
        rawKind === "service"
          ? rawKind
          : "product";
      item.value = createBlankItem(kind);
    }
  } else {
    item.value = await api.catalog.getItem(String(route.params.id));
    mode.value = route.query.mode === "edit" ? "edit" : "view";
  }

  loading.value = false;
  syncMeta();
}

async function handleSave() {
  if (!item.value || saving.value) return;
  saving.value = true;
  setSaveStatus("saving");
  const current = item.value;
  try {
    if (isNew.value) {
      const created = await api.catalog.createItem({
        itemKind: current.itemKind,
        icon: current.icon,
        sku: current.sku ?? null,
        barcode: current.barcode ?? null,
        name: current.name.trim() || "Sin nombre",
        description: current.description ?? null,
        supplierContactId: current.supplierContactId ?? null,
        purchaseUnitId: current.purchaseUnitId,
        purchasePackQtyScaled: current.purchasePackQtyScaled,
        purchaseCostScaled: current.purchaseCostScaled,
        defaultUsageUnitId: current.defaultUsageUnitId,
        pricingMode: current.pricingMode,
        defaultProfitMarginBps: current.defaultProfitMarginBps,
        taxRateBps: current.taxRateBps,
        salePriceWithoutTaxScaled: current.salePriceWithoutTaxScaled,
        trackInventory: current.trackInventory,
        minStockScaled: current.minStockScaled,
      });
      refreshSidebar();
      setSaveStatus("saved");
      mode.value = "view";
      await router.replace({
        path: `/catalogo/item/${created.id}`,
        query: { mode: "view" },
      });
    } else {
      const updated = await api.catalog.updateItem(current.id, {
        itemKind: current.itemKind,
        icon: current.icon,
        sku: current.sku ?? null,
        barcode: current.barcode ?? null,
        name: current.name.trim() || "Sin nombre",
        description: current.description ?? null,
        supplierContactId: current.supplierContactId ?? null,
        purchaseUnitId: current.purchaseUnitId,
        purchasePackQtyScaled: current.purchasePackQtyScaled,
        purchaseCostScaled: current.purchaseCostScaled,
        defaultUsageUnitId: current.defaultUsageUnitId,
        pricingMode: current.pricingMode,
        defaultProfitMarginBps: current.defaultProfitMarginBps,
        taxRateBps: current.taxRateBps,
        salePriceWithoutTaxScaled: current.salePriceWithoutTaxScaled,
        trackInventory: current.trackInventory,
        minStockScaled: current.minStockScaled,
        isActive: current.isActive,
      });
      item.value = updated;
      refreshSidebar();
      setSaveStatus("saved");
      mode.value = "view";
      if (route.query.mode === "edit") {
        await router.replace({
          path: `/catalogo/item/${updated.id}`,
          query: { mode: "view" },
        });
      }
      syncMeta();
    }
  } finally {
    saving.value = false;
  }
}

async function handleCancel() {
  if (isNew.value) {
    await router.push("/catalogo");
    return;
  }
  mode.value = "view";
  if (route.query.mode === "edit" && item.value) {
    await router.replace({
      path: `/catalogo/item/${item.value.id}`,
      query: { mode: "view" },
    });
  }
  await loadFromRoute();
}

onMounted(() => loadFromRoute());
watch(
  () => [route.name, route.params.id, route.query.mode, route.query.from, route.query.kind],
  () => loadFromRoute(),
);
</script>

<template>
  <div v-if="loading || !item" class="p-10 text-sm text-pc-muted">Cargando ítem...</div>

  <DocumentPageTemplate
    v-else
    v-model:mode="mode"
    :is-new="isNew"
    :icon="item.icon"
    :title="item.name"
    :subtitle="
      isNew
        ? 'Nuevo elemento de catálogo · Aún no guardado'
        : 'Elemento de catálogo referenciable en cotizaciones'
    "
    :saving="saving"
    :doc-ref="
      isNew
        ? undefined
        : {
            module: 'catalog',
            kind: 'item',
            id: item.id,
            icon: item.icon,
            title: item.name,
            subtitle: item.itemKind,
            updatedAt: item.updatedAt,
          }
    "
    @update:icon="item.icon = $event"
    @update:title="item.name = $event"
    @save="handleSave"
    @cancel="handleCancel"
  >
    <template #properties>
      <PropertyRow icon="🏷️" label="Tipo">
        <SelectPill
          v-if="isEdit"
          :model-value="item.itemKind"
          :options="KIND_OPTIONS"
          @update:model-value="item.itemKind = $event as CatalogItemKind"
        />
        <div v-else class="px-2">
          <PcBadge :tone="pillTone(KIND_OPTIONS, item.itemKind)">
            {{ pillLabel(KIND_OPTIONS, item.itemKind) }}
          </PcBadge>
        </div>
      </PropertyRow>

      <PropertyRow icon="🔖" label="SKU">
        <PcInlineInput
          v-if="isEdit"
          :model-value="item.sku ?? ''"
          placeholder="Opcional"
          @update:model-value="item.sku = $event"
        />
        <span v-else class="px-2 text-sm text-pc-text">{{ item.sku || "—" }}</span>
      </PropertyRow>

      <PropertyRow icon="🏭" label="Proveedor habitual">
        <RelationPicker
          v-if="isEdit"
          :model-value="item.supplierContactId"
          :options="supplierOptions"
          placeholder="Seleccionar proveedor..."
          @update:model-value="item.supplierContactId = $event"
        />
        <span v-else class="px-2 text-sm text-pc-text">{{ supplierName || "—" }}</span>
      </PropertyRow>

      <PropertyRow icon="📦" label="Presentación compra">
        <div v-if="isEdit" class="w-48">
          <QtyInput
            :model-value="item.purchasePackQtyScaled"
            :unit-id="item.purchaseUnitId"
            :units="units"
            @update:model-value="item.purchasePackQtyScaled = $event"
            @update:unit-id="item.purchaseUnitId = $event"
          />
        </div>
        <span v-else class="px-2 text-sm text-pc-text tabular-nums">
          {{ formatQty(item.purchasePackQtyScaled) }} {{ item.purchaseUnitId }}
        </span>
      </PropertyRow>

      <PropertyRow icon="💵" label="Costo de compra">
        <div v-if="isEdit" class="w-36">
          <MoneyInput
            :model-value="item.purchaseCostScaled"
            @update:model-value="item.purchaseCostScaled = $event"
          />
        </div>
        <span v-else class="px-2 text-sm text-pc-text">
          <MoneyText :scaled="item.purchaseCostScaled" />
        </span>
      </PropertyRow>

      <PropertyRow icon="📏" label="Unidad de uso">
        <select
          v-if="isEdit"
          :value="item.defaultUsageUnitId"
          @change="item.defaultUsageUnitId = ($event.target as HTMLSelectElement).value"
          class="bg-pc-sidebar border border-pc-border rounded-[6px] text-xs px-2 py-1 text-pc-text outline-none cursor-pointer"
        >
          <option v-for="u in units" :key="u.id" :value="u.id">
            {{ u.name }} ({{ u.code }})
          </option>
        </select>
        <span v-else class="px-2 text-sm text-pc-text">
          {{ unitLabel(item.defaultUsageUnitId) }}
        </span>
      </PropertyRow>

      <PropertyRow icon="📝" label="Descripción">
        <PcInlineInput
          v-if="isEdit"
          :model-value="item.description ?? ''"
          placeholder="Descripción opcional..."
          @update:model-value="item.description = $event"
        />
        <span v-else class="px-2 text-sm text-pc-text">{{ item.description || "—" }}</span>
      </PropertyRow>
    </template>

    <!-- Product Pricing Section -->
    <section v-if="item.itemKind === 'product'" class="flex flex-col gap-3">
      <h2 class="text-base font-semibold text-pc-text border-b border-pc-border pb-1.5">
        Precio de venta e impuestos
      </h2>

      <div class="flex flex-col gap-0.5">
        <PropertyRow icon="⚙️" label="Modo de precio">
          <SelectPill
            v-if="isEdit"
            :model-value="item.pricingMode"
            :options="PRICING_MODE_OPTIONS"
            @update:model-value="item.pricingMode = $event as PricingMode"
          />
          <span v-else class="px-2 text-sm text-pc-text">
            {{ pillLabel(PRICING_MODE_OPTIONS, item.pricingMode) }}
          </span>
        </PropertyRow>

        <PropertyRow
          v-if="item.pricingMode === 'cost_plus_margin'"
          icon="🔒"
          label="% Beneficio interno"
        >
          <div v-if="isEdit" class="w-28">
            <PercentInput
              :model-value="item.defaultProfitMarginBps"
              @update:model-value="item.defaultProfitMarginBps = $event"
            />
          </div>
          <span v-else class="px-2 text-sm text-pc-text">
            {{ formatPercent(item.defaultProfitMarginBps) }}
          </span>
        </PropertyRow>

        <PropertyRow v-else icon="💲" label="Precio fijo s/IVA">
          <div v-if="isEdit" class="w-36">
            <MoneyInput
              :model-value="item.salePriceWithoutTaxScaled"
              @update:model-value="item.salePriceWithoutTaxScaled = $event"
            />
          </div>
          <span v-else class="px-2 text-sm text-pc-text">
            <MoneyText :scaled="item.salePriceWithoutTaxScaled" />
          </span>
        </PropertyRow>

        <PropertyRow icon="🧾" label="IVA aplicado">
          <div v-if="isEdit" class="w-28">
            <PercentInput
              :model-value="item.taxRateBps"
              @update:model-value="item.taxRateBps = $event"
            />
          </div>
          <span v-else class="px-2 text-sm text-pc-text">
            {{ formatPercent(item.taxRateBps) }}
          </span>
        </PropertyRow>
      </div>

      <Callout icon="🏷️" tone="blue">
        <div class="grid grid-cols-2 gap-4">
          <div>
            <div class="text-xs text-pc-muted">Precio unitario sin IVA</div>
            <div class="text-lg font-semibold text-pc-text">
              <MoneyText :scaled="item.salePriceWithoutTaxScaled" />
            </div>
          </div>
          <div>
            <div class="text-xs text-pc-accent-strong font-medium">Precio unitario con IVA</div>
            <div class="text-lg font-bold text-pc-text">
              <MoneyText :scaled="item.salePriceWithTaxScaled" />
            </div>
          </div>
        </div>
      </Callout>
    </section>

    <!-- Used In Quotations -->
    <section v-if="!isNew" class="pc-no-print flex flex-col gap-2">
      <h2 class="text-base font-semibold text-pc-text border-b border-pc-border pb-1.5">
        Usado en cotizaciones
      </h2>
      <div v-if="item.usedIn.length === 0" class="text-xs text-pc-faint py-2">
        Ninguna cotización referencia este elemento todavía.
      </div>
      <div v-else class="flex flex-wrap gap-2 py-1">
        <DocRefChip
          v-for="q in item.usedIn"
          :key="q.id"
          :doc-ref="q"
          :show-subtitle="true"
        />
      </div>
    </section>
  </DocumentPageTemplate>
</template>

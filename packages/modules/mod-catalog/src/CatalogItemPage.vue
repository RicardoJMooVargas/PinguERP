<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import { useRoute, useRouter } from "vue-router";
import {
  api,
  type CatalogItemDetailDto,
  type CatalogItemKind,
  type ContactDto,
  type PricingMode,
  type UnitDto,
} from "@pingu/core-contracts";
import {
  Callout,
  DocRefChip,
  DocumentPageTemplate,
  MoneyInput,
  MoneyText,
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

const supplierOptions = computed<RelationOption[]>(() =>
  suppliers.value.map((s) => ({
    id: s.id,
    icon: s.icon,
    title: s.displayName,
    subtitle: s.phone,
  })),
);

let timer: ReturnType<typeof setTimeout> | null = null;

function syncMeta() {
  if (!item.value) return;
  setPageMeta({
    breadcrumbs: [
      { icon: "📦", label: "Catálogo", to: "/catalogo" },
      { icon: item.value.icon, label: item.value.name || "Sin nombre" },
    ],
    saveStatus: "idle",
    menuActions: [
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

async function load(id: string) {
  loading.value = true;
  const [it, un, sup] = await Promise.all([
    api.catalog.getItem(id),
    api.settings.listUnits(),
    api.contacts.list("supplier"),
  ]);
  item.value = it;
  units.value = un;
  suppliers.value = sup;
  loading.value = false;
  syncMeta();
}

function scheduleSave() {
  if (!item.value || loading.value) return;
  setSaveStatus("saving");
  if (timer) clearTimeout(timer);
  const current = item.value;
  timer = setTimeout(async () => {
    try {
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
      syncMeta();
      setSaveStatus("saved");
      refreshSidebar();
    } catch (e) {
      console.error(e);
      setSaveStatus("idle");
    }
  }, 600);
}

onMounted(() => load(String(route.params.id)));
watch(
  () => route.params.id,
  (id) => {
    if (id) load(String(id));
  },
);
</script>

<template>
  <div v-if="loading || !item" class="p-10 text-sm text-pc-muted">Cargando ítem...</div>

  <DocumentPageTemplate
    v-else
    :icon="item.icon"
    :title="item.name"
    subtitle="Elemento de catálogo referenciable en cotizaciones"
    @update:icon="item.icon = $event; scheduleSave()"
    @update:title="item.name = $event; scheduleSave()"
  >
    <template #properties>
      <PropertyRow icon="🏷️" label="Tipo">
        <SelectPill
          :model-value="item.itemKind"
          :options="KIND_OPTIONS"
          @update:model-value="item.itemKind = $event as CatalogItemKind; scheduleSave()"
        />
      </PropertyRow>
      <PropertyRow icon="🔖" label="SKU">
        <PcInlineInput
          :model-value="item.sku ?? ''"
          placeholder="Opcional"
          @update:model-value="item.sku = $event; scheduleSave()"
        />
      </PropertyRow>
      <PropertyRow icon="🏭" label="Proveedor habitual">
        <RelationPicker
          :model-value="item.supplierContactId"
          :options="supplierOptions"
          placeholder="Seleccionar proveedor..."
          @update:model-value="item.supplierContactId = $event; scheduleSave()"
        />
      </PropertyRow>
      <PropertyRow icon="📦" label="Presentación compra">
        <div class="w-48">
          <QtyInput
            :model-value="item.purchasePackQtyScaled"
            :unit-id="item.purchaseUnitId"
            :units="units"
            @update:model-value="item.purchasePackQtyScaled = $event; scheduleSave()"
            @update:unit-id="item.purchaseUnitId = $event; scheduleSave()"
          />
        </div>
      </PropertyRow>
      <PropertyRow icon="💵" label="Costo de compra">
        <div class="w-36">
          <MoneyInput
            :model-value="item.purchaseCostScaled"
            @update:model-value="item.purchaseCostScaled = $event; scheduleSave()"
          />
        </div>
      </PropertyRow>
      <PropertyRow icon="📏" label="Unidad de uso">
        <select
          :value="item.defaultUsageUnitId"
          @change="item.defaultUsageUnitId = ($event.target as HTMLSelectElement).value; scheduleSave()"
          class="bg-pc-sidebar border border-pc-border rounded-[6px] text-xs px-2 py-1 text-pc-text outline-none cursor-pointer"
        >
          <option v-for="u in units" :key="u.id" :value="u.id">
            {{ u.name }} ({{ u.code }})
          </option>
        </select>
      </PropertyRow>
      <PropertyRow icon="📝" label="Descripción">
        <PcInlineInput
          :model-value="item.description ?? ''"
          placeholder="Descripción opcional..."
          @update:model-value="item.description = $event; scheduleSave()"
        />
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
            :model-value="item.pricingMode"
            :options="PRICING_MODE_OPTIONS"
            @update:model-value="item.pricingMode = $event as PricingMode; scheduleSave()"
          />
        </PropertyRow>
        <PropertyRow
          v-if="item.pricingMode === 'cost_plus_margin'"
          icon="🔒"
          label="% Beneficio interno"
        >
          <div class="w-28">
            <PercentInput
              :model-value="item.defaultProfitMarginBps"
              @update:model-value="item.defaultProfitMarginBps = $event; scheduleSave()"
            />
          </div>
        </PropertyRow>
        <PropertyRow v-else icon="💲" label="Precio fijo s/IVA">
          <div class="w-36">
            <MoneyInput
              :model-value="item.salePriceWithoutTaxScaled"
              @update:model-value="item.salePriceWithoutTaxScaled = $event; scheduleSave()"
            />
          </div>
        </PropertyRow>
        <PropertyRow icon="🧾" label="IVA aplicado">
          <div class="w-28">
            <PercentInput
              :model-value="item.taxRateBps"
              @update:model-value="item.taxRateBps = $event; scheduleSave()"
            />
          </div>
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
    <section class="flex flex-col gap-2">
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

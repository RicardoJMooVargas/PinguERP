<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import { useRoute, useRouter } from "vue-router";
import {
  api,
  type ContactDetailDto,
  type ContactType,
  type DocumentMode,
  type DocumentSpecialAction,
} from "@pingu/core-contracts";
import {
  DocRefChip,
  DocumentPageTemplate,
  PcBadge,
  PcButton,
  PcInlineInput,
  PropertyRow,
  SelectPill,
  usePageShell,
  type PillOption,
} from "@pingu/design-system";

const route = useRoute();
const router = useRouter();
const { setPageMeta, setSaveStatus, refreshSidebar } = usePageShell();

const isNew = computed(() => route.name === "contact-new" || !route.params.id);
const mode = ref<DocumentMode>("view");
const saving = ref(false);
const isEdit = computed(() => mode.value === "edit");

const contact = ref<ContactDetailDto | null>(null);
const loading = ref(true);

const TYPE_OPTIONS: PillOption[] = [
  { value: "customer", label: "Cliente", tone: "blue" },
  { value: "supplier", label: "Proveedor", tone: "amber" },
  { value: "both", label: "Cliente y Proveedor", tone: "green" },
];

function pillLabel(options: PillOption[], val: string) {
  return options.find((o) => o.value === val)?.label ?? val;
}
function pillTone(options: PillOption[], val: string) {
  return options.find((o) => o.value === val)?.tone ?? "neutral";
}

function createBlankContact(type: ContactType): ContactDetailDto {
  const now = Date.now();
  return {
    id: "",
    contactType: type,
    icon: type === "supplier" ? "🏭" : "👤",
    displayName: "",
    legalName: null,
    taxId: null,
    taxRegime: null,
    email: null,
    phone: null,
    address: null,
    notes: null,
    isActive: true,
    version: 1,
    createdAt: now,
    updatedAt: now,
    quotations: [],
    sales: [],
  };
}

const specialActions = computed<DocumentSpecialAction[]>(() => {
  if (!contact.value || isNew.value) return [];
  return [
    {
      id: "new-quotation",
      label: "Nueva cotización",
      icon: "📄",
      onSelect: () => createQuotationForContact(),
    },
  ];
});

function syncPageMeta() {
  if (!contact.value) return;
  setPageMeta({
    breadcrumbs: [
      { icon: "👥", label: "Contactos", to: "/contactos" },
      {
        icon: contact.value.icon,
        label: contact.value.displayName || (isNew.value ? "Nuevo contacto" : "Sin nombre"),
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
              if (!contact.value) return;
              await api.contacts.delete(contact.value.id);
              refreshSidebar();
              await router.push("/contactos");
            },
          },
        ],
  });
}

async function loadFromRoute() {
  loading.value = true;
  if (isNew.value) {
    mode.value = "edit";
    const fromId =
      typeof route.query.from === "string" && route.query.from
        ? route.query.from
        : null;
    if (fromId) {
      const src = await api.contacts.get(fromId);
      contact.value = {
        ...src,
        id: "",
        displayName: `${src.displayName} (copia)`,
        quotations: [],
        sales: [],
      };
    } else {
      const rawType = route.query.type;
      const cType: ContactType =
        rawType === "customer" || rawType === "supplier" || rawType === "both"
          ? rawType
          : "customer";
      contact.value = createBlankContact(cType);
    }
  } else {
    contact.value = await api.contacts.get(String(route.params.id));
    mode.value = route.query.mode === "edit" ? "edit" : "view";
  }
  loading.value = false;
  syncPageMeta();
}

async function handleSave() {
  if (!contact.value || saving.value) return;
  saving.value = true;
  setSaveStatus("saving");
  const current = contact.value;
  try {
    if (isNew.value) {
      const created = await api.contacts.create({
        contactType: current.contactType,
        icon: current.icon,
        displayName: current.displayName.trim() || "Sin nombre",
        legalName: current.legalName ?? null,
        taxId: current.taxId ?? null,
        taxRegime: current.taxRegime ?? null,
        email: current.email ?? null,
        phone: current.phone ?? null,
        address: current.address ?? null,
        notes: current.notes ?? null,
      });
      refreshSidebar();
      setSaveStatus("saved");
      mode.value = "view";
      await router.replace({
        path: `/contactos/${created.id}`,
        query: { mode: "view" },
      });
    } else {
      const updated = await api.contacts.update(current.id, {
        contactType: current.contactType,
        icon: current.icon,
        displayName: current.displayName.trim() || "Sin nombre",
        legalName: current.legalName ?? null,
        taxId: current.taxId ?? null,
        taxRegime: current.taxRegime ?? null,
        email: current.email ?? null,
        phone: current.phone ?? null,
        address: current.address ?? null,
        notes: current.notes ?? null,
        isActive: current.isActive,
      });
      contact.value = updated;
      refreshSidebar();
      setSaveStatus("saved");
      mode.value = "view";
      if (route.query.mode === "edit") {
        await router.replace({
          path: `/contactos/${updated.id}`,
          query: { mode: "view" },
        });
      }
      syncPageMeta();
    }
  } finally {
    saving.value = false;
  }
}

async function handleCancel() {
  if (isNew.value) {
    await router.push("/contactos");
    return;
  }
  mode.value = "view";
  if (route.query.mode === "edit" && contact.value) {
    await router.replace({
      path: `/contactos/${contact.value.id}`,
      query: { mode: "view" },
    });
  }
  await loadFromRoute();
}

async function createQuotationForContact() {
  if (!contact.value) return;
  await router.push({
    path: "/cotizaciones/nuevo",
    query: { mode: "edit", type: "production", contactId: contact.value.id },
  });
}

onMounted(() => loadFromRoute());
watch(
  () => [route.name, route.params.id, route.query.mode, route.query.from, route.query.type],
  () => loadFromRoute(),
);
</script>

<template>
  <div v-if="loading || !contact" class="p-10 text-sm text-pc-muted">Cargando contacto...</div>

  <DocumentPageTemplate
    v-else
    v-model:mode="mode"
    :is-new="isNew"
    :icon="contact.icon"
    :title="contact.displayName"
    :subtitle="
      isNew
        ? 'Nuevo contacto · Aún no guardado'
        : 'Contacto vinculado a cotizaciones y notas de venta'
    "
    :saving="saving"
    :special-actions="specialActions"
    :doc-ref="
      isNew
        ? undefined
        : {
            module: 'contacts',
            kind: contact.contactType,
            id: contact.id,
            icon: contact.icon,
            title: contact.displayName,
            subtitle: contact.phone || contact.email || null,
            updatedAt: contact.updatedAt,
          }
    "
    @update:icon="contact.icon = $event"
    @update:title="contact.displayName = $event"
    @save="handleSave"
    @cancel="handleCancel"
  >
    <template #properties>
      <PropertyRow icon="🏷️" label="Tipo">
        <SelectPill
          v-if="isEdit"
          :model-value="contact.contactType"
          :options="TYPE_OPTIONS"
          @update:model-value="contact.contactType = $event as ContactType"
        />
        <div v-else class="px-2">
          <PcBadge :tone="pillTone(TYPE_OPTIONS, contact.contactType)">
            {{ pillLabel(TYPE_OPTIONS, contact.contactType) }}
          </PcBadge>
        </div>
      </PropertyRow>

      <PropertyRow icon="📞" label="Teléfono">
        <PcInlineInput
          v-if="isEdit"
          :model-value="contact.phone ?? ''"
          placeholder="Agregar teléfono..."
          @update:model-value="contact.phone = $event"
        />
        <span v-else class="px-2 text-sm text-pc-text">{{ contact.phone || "—" }}</span>
      </PropertyRow>

      <PropertyRow icon="✉️" label="Email">
        <PcInlineInput
          v-if="isEdit"
          :model-value="contact.email ?? ''"
          placeholder="correo@ejemplo.com"
          @update:model-value="contact.email = $event"
        />
        <span v-else class="px-2 text-sm text-pc-text">{{ contact.email || "—" }}</span>
      </PropertyRow>

      <PropertyRow icon="🏢" label="Razón social">
        <PcInlineInput
          v-if="isEdit"
          :model-value="contact.legalName ?? ''"
          placeholder="Opcional (para facturación futura)"
          @update:model-value="contact.legalName = $event"
        />
        <span v-else class="px-2 text-sm text-pc-text">{{ contact.legalName || "—" }}</span>
      </PropertyRow>

      <PropertyRow icon="🪪" label="RFC / Tax ID">
        <PcInlineInput
          v-if="isEdit"
          :model-value="contact.taxId ?? ''"
          placeholder="Opcional"
          @update:model-value="contact.taxId = $event"
        />
        <span v-else class="px-2 text-sm text-pc-text">{{ contact.taxId || "—" }}</span>
      </PropertyRow>

      <PropertyRow icon="📍" label="Dirección">
        <PcInlineInput
          v-if="isEdit"
          :model-value="contact.address ?? ''"
          placeholder="Calle, colonia, ciudad..."
          @update:model-value="contact.address = $event"
        />
        <span v-else class="px-2 text-sm text-pc-text">{{ contact.address || "—" }}</span>
      </PropertyRow>

      <PropertyRow icon="📝" label="Notas">
        <PcInlineInput
          v-if="isEdit"
          :model-value="contact.notes ?? ''"
          placeholder="Notas internas del contacto..."
          @update:model-value="contact.notes = $event"
        />
        <span v-else class="px-2 text-sm text-pc-text">{{ contact.notes || "—" }}</span>
      </PropertyRow>
    </template>

    <!-- Linked Quotations -->
    <section v-if="!isNew" class="flex flex-col gap-2">
      <div class="flex items-center justify-between border-b border-pc-border pb-1.5">
        <h2 class="text-base font-semibold text-pc-text">Cotizaciones vinculadas</h2>
        <PcButton class="pc-no-print" size="sm" variant="soft" @click="createQuotationForContact">
          + Nueva cotización para este contacto
        </PcButton>
      </div>
      <div v-if="contact.quotations.length === 0" class="text-xs text-pc-faint py-2">
        Sin cotizaciones vinculadas todavía.
      </div>
      <div v-else class="flex flex-wrap gap-2 py-1">
        <DocRefChip
          v-for="q in contact.quotations"
          :key="q.id"
          :doc-ref="q"
          :show-subtitle="true"
        />
      </div>
    </section>

    <!-- Linked Sales -->
    <section v-if="!isNew" class="flex flex-col gap-2">
      <h2 class="text-base font-semibold text-pc-text border-b border-pc-border pb-1.5">
        Notas de venta
      </h2>
      <div v-if="contact.sales.length === 0" class="text-xs text-pc-faint py-2">
        Sin notas de venta registradas para este contacto.
      </div>
      <div v-else class="flex flex-wrap gap-2 py-1">
        <DocRefChip
          v-for="s in contact.sales"
          :key="s.id"
          :doc-ref="s"
          :show-subtitle="true"
        />
      </div>
    </section>
  </DocumentPageTemplate>
</template>

<script setup lang="ts">
import { onMounted, ref, watch } from "vue";
import { useRoute, useRouter } from "vue-router";
import {
  api,
  type ContactDetailDto,
  type ContactType,
} from "@pingu/core-contracts";
import {
  DocRefChip,
  DocumentPageTemplate,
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

const contact = ref<ContactDetailDto | null>(null);
const loading = ref(true);

const TYPE_OPTIONS: PillOption[] = [
  { value: "customer", label: "Cliente", tone: "blue" },
  { value: "supplier", label: "Proveedor", tone: "amber" },
  { value: "both", label: "Cliente y Proveedor", tone: "green" },
];

let timer: ReturnType<typeof setTimeout> | null = null;

function syncPageMeta() {
  if (!contact.value) return;
  setPageMeta({
    breadcrumbs: [
      { icon: "👥", label: "Contactos", to: "/contactos" },
      { icon: contact.value.icon, label: contact.value.displayName || "Sin nombre" },
    ],
    saveStatus: "idle",
    menuActions: [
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

async function load(id: string) {
  loading.value = true;
  contact.value = await api.contacts.get(id);
  loading.value = false;
  syncPageMeta();
}

function scheduleSave() {
  if (!contact.value || loading.value) return;
  setSaveStatus("saving");
  if (timer) clearTimeout(timer);
  const current = contact.value;
  timer = setTimeout(async () => {
    try {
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
      setSaveStatus("saved");
      syncPageMeta();
      setSaveStatus("saved");
      refreshSidebar();
    } catch (e) {
      console.error(e);
      setSaveStatus("idle");
    }
  }, 600);
}

async function createQuotationForContact() {
  if (!contact.value) return;
  const q = await api.quotations.create("production", contact.value.id);
  refreshSidebar();
  await router.push(`/cotizaciones/${q.id}`);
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
  <div v-if="loading || !contact" class="p-10 text-sm text-pc-muted">Cargando contacto...</div>

  <DocumentPageTemplate
    v-else
    :icon="contact.icon"
    :title="contact.displayName"
    subtitle="Contacto vinculado a cotizaciones y notas de venta"
    @update:icon="contact.icon = $event; scheduleSave()"
    @update:title="contact.displayName = $event; scheduleSave()"
  >
    <template #properties>
      <PropertyRow icon="🏷️" label="Tipo">
        <SelectPill
          :model-value="contact.contactType"
          :options="TYPE_OPTIONS"
          @update:model-value="contact.contactType = $event as ContactType; scheduleSave()"
        />
      </PropertyRow>
      <PropertyRow icon="📞" label="Teléfono">
        <PcInlineInput
          :model-value="contact.phone ?? ''"
          placeholder="Agregar teléfono..."
          @update:model-value="contact.phone = $event; scheduleSave()"
        />
      </PropertyRow>
      <PropertyRow icon="✉️" label="Email">
        <PcInlineInput
          :model-value="contact.email ?? ''"
          placeholder="correo@ejemplo.com"
          @update:model-value="contact.email = $event; scheduleSave()"
        />
      </PropertyRow>
      <PropertyRow icon="🏢" label="Razón social">
        <PcInlineInput
          :model-value="contact.legalName ?? ''"
          placeholder="Opcional (para facturación futura)"
          @update:model-value="contact.legalName = $event; scheduleSave()"
        />
      </PropertyRow>
      <PropertyRow icon="🪪" label="RFC / Tax ID">
        <PcInlineInput
          :model-value="contact.taxId ?? ''"
          placeholder="Opcional"
          @update:model-value="contact.taxId = $event; scheduleSave()"
        />
      </PropertyRow>
      <PropertyRow icon="📍" label="Dirección">
        <PcInlineInput
          :model-value="contact.address ?? ''"
          placeholder="Calle, colonia, ciudad..."
          @update:model-value="contact.address = $event; scheduleSave()"
        />
      </PropertyRow>
      <PropertyRow icon="📝" label="Notas">
        <PcInlineInput
          :model-value="contact.notes ?? ''"
          placeholder="Notas internas del contacto..."
          @update:model-value="contact.notes = $event; scheduleSave()"
        />
      </PropertyRow>
    </template>

    <!-- Linked Quotations -->
    <section class="flex flex-col gap-2">
      <div class="flex items-center justify-between border-b border-pc-border pb-1.5">
        <h2 class="text-base font-semibold text-pc-text">Cotizaciones vinculadas</h2>
        <PcButton size="sm" variant="soft" @click="createQuotationForContact">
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
    <section class="flex flex-col gap-2">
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

<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { useRouter } from "vue-router";
import {
  api,
  formatDateShort,
  type ContactDto,
  type ContactType,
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

const contacts = ref<ContactDto[]>([]);
const loading = ref(true);

const groups = computed<ModuleHomeGroup[]>(() => {
  const customers = contacts.value.filter(
    (c) => c.contactType === "customer" || c.contactType === "both",
  );
  const suppliers = contacts.value.filter(
    (c) => c.contactType === "supplier" || c.contactType === "both",
  );
  return [
    {
      key: "customers",
      title: "👤 Clientes",
      items: customers.map((c) => ({
        id: c.id,
        icon: c.icon || "👤",
        title: c.displayName,
        meta: c.phone || c.email || undefined,
        badge: c.contactType === "both" ? "Ambos" : undefined,
        badgeTone: "blue",
        to: `/contactos/${c.id}`,
        docRef: {
          module: "contacts",
          kind: c.contactType,
          id: c.id,
          icon: c.icon || "👤",
          title: c.displayName,
          subtitle: c.phone || c.email || null,
          updatedAt: c.updatedAt,
        },
      })),
    },
    {
      key: "suppliers",
      title: "🏭 Proveedores",
      items: suppliers.map((c) => ({
        id: c.id,
        icon: c.icon || "🏭",
        title: c.displayName,
        meta: c.phone || c.email || undefined,
        badge: c.contactType === "both" ? "Ambos" : undefined,
        badgeTone: "blue",
        to: `/contactos/${c.id}`,
        docRef: {
          module: "contacts",
          kind: c.contactType,
          id: c.id,
          icon: c.icon || "🏭",
          title: c.displayName,
          subtitle: c.phone || c.email || null,
          updatedAt: c.updatedAt,
        },
      })),
    },
  ];
});

async function load() {
  loading.value = true;
  contacts.value = await api.contacts.list();
  loading.value = false;
}

async function createNew(type: ContactType) {
  await router.push({
    path: "/contactos/nuevo",
    query: { mode: "edit", type },
  });
}

onMounted(() => {
  setPageMeta({
    breadcrumbs: [{ icon: "👥", label: "Contactos" }],
  });
  load();
});
</script>

<template>
  <ModuleHomeTemplate
    icon="👥"
    title="Contactos"
    description="Directorio unificado de clientes y proveedores con historial de cotizaciones y notas"
    :groups="groups"
    @changed="load"
  >
    <template #actions>
      <PcButton variant="soft" size="sm" @click="createNew('supplier')">
        + Proveedor
      </PcButton>
      <PcButton variant="ink" size="sm" @click="createNew('customer')">
        + Cliente
      </PcButton>
    </template>

    <template #table>
      <div class="border border-pc-border rounded-[8px] overflow-hidden">
        <table class="w-full text-sm border-collapse">
          <thead>
            <tr class="bg-pc-sidebar border-b border-pc-border text-xs text-pc-muted">
              <th class="py-2 px-3 text-left font-medium">Nombre</th>
              <th class="py-2 px-3 text-left font-medium">Tipo</th>
              <th class="py-2 px-3 text-left font-medium">Teléfono</th>
              <th class="py-2 px-3 text-left font-medium">Email</th>
              <th class="py-2 px-3 text-left font-medium">RFC / Tax ID</th>
              <th class="py-2 px-3 text-right font-medium">Actualizado</th>
            </tr>
          </thead>
          <tbody>
            <tr
              v-for="c in contacts"
              :key="c.id"
              @click="router.push(`/contactos/${c.id}`)"
              class="border-b border-pc-border/60 hover:bg-pc-hover/50 cursor-pointer transition-colors"
            >
              <td class="py-2 px-3 font-medium text-pc-text">
                <span class="mr-2">{{ c.icon }}</span>{{ c.displayName }}
              </td>
              <td class="py-2 px-3">
                <PcBadge :tone="c.contactType === 'supplier' ? 'amber' : 'blue'">
                  {{ c.contactType === 'customer' ? 'Cliente' : c.contactType === 'supplier' ? 'Proveedor' : 'Ambos' }}
                </PcBadge>
              </td>
              <td class="py-2 px-3 text-pc-muted">{{ c.phone || "—" }}</td>
              <td class="py-2 px-3 text-pc-muted">{{ c.email || "—" }}</td>
              <td class="py-2 px-3 text-pc-muted">{{ c.taxId || "—" }}</td>
              <td class="py-2 px-3 text-right text-xs text-pc-faint">
                {{ formatDateShort(c.updatedAt) }}
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </template>
  </ModuleHomeTemplate>
</template>

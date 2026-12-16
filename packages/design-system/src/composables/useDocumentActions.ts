import { useRoute, useRouter } from "vue-router";
import {
  api,
  docCreateLocation,
  docDuplicateLocation,
  docEditLocation,
  docViewPath,
  type DocRef,
} from "@pingu/core-contracts";
import {
  useContextMenu,
  type ContextMenuEntry,
  type ContextMenuItem,
} from "./useContextMenu";
import { usePageShell, type TopBarMenuAction } from "./usePageShell";

export interface DocumentActionCallbacks {
  onChanged?: () => void | Promise<void>;
}

const MODULE_BASE_PATH: Record<string, string> = {
  quotations: "/cotizaciones",
  sales: "/ventas",
  catalog: "/catalogo",
  contacts: "/contactos",
  settings: "/configuracion",
  tasks: "/tareas",
};

export function canDuplicateDoc(doc: DocRef): boolean {
  return (
    doc.module === "quotations" ||
    doc.module === "contacts" ||
    doc.module === "catalog"
  );
}

export function useDocumentActions(callbacks?: DocumentActionCallbacks) {
  const router = useRouter();
  const route = useRoute();
  const { openContextMenu } = useContextMenu();
  const { refreshSidebar } = usePageShell();

  async function notifyChanged() {
    refreshSidebar();
    if (callbacks?.onChanged) {
      await callbacks.onChanged();
    }
  }

  /** Generic: open document in read-only / print-ready view mode */
  async function viewDoc(doc: DocRef) {
    await router.push({
      path: docViewPath(doc),
      query: { mode: "view" },
    });
  }

  /** Generic: open document in edit mode */
  async function editDoc(doc: DocRef) {
    await router.push(docEditLocation(doc));
  }

  /** Generic: open an empty unsaved document (no id yet) in edit mode */
  async function createDoc(
    module: string,
    kind?: string | null,
    extraQuery: Record<string, string> = {},
  ) {
    await router.push(docCreateLocation(module, kind, extraQuery));
  }

  /** Generic: open a new unsaved document (no id yet) pre-filled with source data in edit mode */
  async function duplicateDoc(doc: DocRef) {
    if (!canDuplicateDoc(doc)) return;
    await router.push(docDuplicateLocation(doc));
  }

  /** Generic: soft-delete document to Trash */
  async function deleteDoc(doc: DocRef) {
    const currentPath = docViewPath(doc);
    switch (doc.module) {
      case "quotations":
        await api.quotations.delete(doc.id);
        break;
      case "sales":
        await api.sales.delete(doc.id);
        break;
      case "contacts":
        await api.contacts.delete(doc.id);
        break;
      case "catalog":
        if (doc.kind === "machine") {
          await api.catalog.deleteMachine(doc.id);
        } else if (doc.kind === "rate") {
          await api.catalog.deleteRate(doc.id);
        } else {
          await api.catalog.deleteItem(doc.id);
        }
        break;
      case "tasks":
        await api.tasks.delete(doc.id);
        break;
    }
    await notifyChanged();
    if (route.path === currentPath) {
      await router.push(MODULE_BASE_PATH[doc.module] ?? "/");
    }
  }

  function getCommonQuickActions(doc: DocRef): ContextMenuItem[] {
    const actions: ContextMenuItem[] = [
      {
        id: "view",
        label: "Ver / Imprimir",
        icon: "👁️",
        shortcut: "Enter",
        onSelect: () => viewDoc(doc),
      },
      {
        id: "edit",
        label: "Editar",
        icon: "✏️",
        onSelect: () => editDoc(doc),
      },
    ];
    if (canDuplicateDoc(doc)) {
      actions.push({
        id: "duplicate",
        label: "Duplicar",
        icon: "📋",
        onSelect: () => duplicateDoc(doc),
      });
    }
    actions.push({
      id: "delete",
      label: "Eliminar",
      icon: "🗑️",
      danger: true,
      onSelect: () => deleteDoc(doc),
    });
    return actions;
  }

  function getSpecificDocumentEntries(doc: DocRef): ContextMenuEntry[] {
    if (doc.module === "quotations") {
      const entries: ContextMenuEntry[] = [
        {
          id: "register-sale",
          label: "Registrar venta (1 u.)",
          icon: "🧾",
          onSelect: async () => {
            const q = await api.quotations.get(doc.id);
            const sale = await api.sales.createFromQuotation(
              q.id,
              10000,
              q.contactId ?? null,
            );
            await notifyChanged();
            await router.push(`/ventas/${sale.id}`);
          },
        },
        {
          id: "send-to-queue",
          label: "Enviar a cola de producción",
          icon: "📋",
          onSelect: async () => {
            await api.tasks.create({ quotationId: doc.id });
            await notifyChanged();
            await router.push("/tareas");
          },
        },
      ];
      if (doc.kind === "production") {
        entries.push({
          id: "publish-product",
          label: "Publicar como producto",
          icon: "🛍️",
          onSelect: async () => {
            await api.quotations.publishAsProduct(doc.id);
            await notifyChanged();
          },
        });
      }
      return entries;
    }

    if (doc.module === "sales") {
      return [
        {
          id: "send-to-queue",
          label: "Enviar a cola de producción",
          icon: "📋",
          onSelect: async () => {
            await api.tasks.create({ saleId: doc.id });
            await notifyChanged();
            await router.push("/tareas");
          },
        },
      ];
    }

    if (doc.module === "contacts") {
      return [
        {
          id: "new-quotation-for-contact",
          label: "Nueva cotización para este contacto",
          icon: "📄",
          onSelect: () =>
            createDoc("quotations", "production", { contactId: doc.id }),
        },
      ];
    }

    return [];
  }

  function openDocumentContextMenu(
    event: MouseEvent,
    doc: DocRef,
    extraEntries?: ContextMenuEntry[],
  ) {
    const quickActions = getCommonQuickActions(doc);
    const items = extraEntries ?? getSpecificDocumentEntries(doc);
    openContextMenu(event, items, {
      header: doc.title,
      quickActions,
    });
  }

  function getDocumentTopBarActions(
    doc: DocRef,
    extraActions: TopBarMenuAction[] = [],
  ): TopBarMenuAction[] {
    const actions: TopBarMenuAction[] = [];
    if (canDuplicateDoc(doc)) {
      actions.push({
        label: "Duplicar (nuevo borrador)",
        icon: "📋",
        onClick: () => duplicateDoc(doc),
      });
    }
    actions.push(...extraActions);
    actions.push({
      label: "Enviar a papelera",
      icon: "🗑️",
      danger: true,
      onClick: () => deleteDoc(doc),
    });
    return actions;
  }

  return {
    viewDoc,
    editDoc,
    createDoc,
    duplicateDoc,
    deleteDoc,
    canDuplicateDoc,
    getCommonQuickActions,
    getSpecificDocumentEntries,
    openDocumentContextMenu,
    getDocumentTopBarActions,
  };
}

import { api, type ErpUiModule } from "@pingu/core-contracts";
import CatalogHomePage from "./CatalogHomePage.vue";
import CatalogItemPage from "./CatalogItemPage.vue";
import MachineDocPage from "./MachineDocPage.vue";
import RateDocPage from "./RateDocPage.vue";

export const module: ErpUiModule = {
  id: "catalog",
  name: "Catálogo",
  icon: "📦",
  basePath: "/catalogo",
  mainDocument: {
    singular: "Recurso",
    plural: "Recursos",
  },
  routes: [
    {
      path: "/catalogo",
      name: "catalog-home",
      component: CatalogHomePage,
    },
    {
      path: "/catalogo/item/nuevo",
      name: "catalog-item-new",
      component: CatalogItemPage,
    },
    {
      path: "/catalogo/item/:id",
      name: "catalog-item",
      component: CatalogItemPage,
    },
    {
      path: "/catalogo/maquina/nuevo",
      name: "catalog-machine-new",
      component: MachineDocPage,
    },
    {
      path: "/catalogo/maquina/:id",
      name: "catalog-machine",
      component: MachineDocPage,
    },
    {
      path: "/catalogo/tarifa/nuevo",
      name: "catalog-rate-new",
      component: RateDocPage,
    },
    {
      path: "/catalogo/tarifa/:id",
      name: "catalog-rate",
      component: RateDocPage,
    },
  ],
  async listRecent() {
    return api.app.listRecentDocs("catalog", 5);
  },
  createActions: [
    {
      label: "Nuevo producto",
      icon: "🛍️",
      async run() {
        return "/catalogo/item/nuevo?mode=edit&kind=product";
      },
    },
    {
      label: "Nuevo material",
      icon: "🧵",
      async run() {
        return "/catalogo/item/nuevo?mode=edit&kind=material";
      },
    },
    {
      label: "Nueva máquina",
      icon: "🖨️",
      async run() {
        return "/catalogo/maquina/nuevo?mode=edit";
      },
    },
    {
      label: "Nueva tarifa",
      icon: "🔧",
      async run() {
        return "/catalogo/tarifa/nuevo?mode=edit";
      },
    },
  ],
};

export { CatalogHomePage, CatalogItemPage, MachineDocPage, RateDocPage };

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
      path: "/catalogo/item/:id",
      name: "catalog-item",
      component: CatalogItemPage,
    },
    {
      path: "/catalogo/maquina/:id",
      name: "catalog-machine",
      component: MachineDocPage,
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
        const created = await api.catalog.createItem({
          itemKind: "product",
          name: "Nuevo producto",
          purchaseUnitId: "unit",
          purchasePackQtyScaled: 10000,
          purchaseCostScaled: 0,
          defaultUsageUnitId: "unit",
          pricingMode: "cost_plus_margin",
          defaultProfitMarginBps: 10000,
          taxRateBps: 1600,
          salePriceWithoutTaxScaled: 0,
        });
        return `/catalogo/item/${created.id}`;
      },
    },
    {
      label: "Nuevo material",
      icon: "🧵",
      async run() {
        const created = await api.catalog.createItem({
          itemKind: "material",
          name: "Nuevo material",
          purchaseUnitId: "kg",
          purchasePackQtyScaled: 10000,
          purchaseCostScaled: 0,
          defaultUsageUnitId: "g",
          pricingMode: "cost_plus_margin",
          defaultProfitMarginBps: 10000,
          taxRateBps: 1600,
          salePriceWithoutTaxScaled: 0,
        });
        return `/catalogo/item/${created.id}`;
      },
    },
  ],
};

export { CatalogHomePage, CatalogItemPage, MachineDocPage, RateDocPage };

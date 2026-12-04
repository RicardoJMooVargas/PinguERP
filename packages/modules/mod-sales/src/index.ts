import { api, type ErpUiModule } from "@pingu/core-contracts";
import SalesHomePage from "./SalesHomePage.vue";
import SaleDocPage from "./SaleDocPage.vue";

export const module: ErpUiModule = {
  id: "sales",
  name: "Ventas",
  icon: "🧾",
  basePath: "/ventas",
  mainDocument: {
    singular: "Nota de venta",
    plural: "Notas de venta",
  },
  routes: [
    {
      path: "/ventas",
      name: "sales-home",
      component: SalesHomePage,
    },
    {
      path: "/ventas/:id",
      name: "sale-doc",
      component: SaleDocPage,
    },
  ],
  async listRecent() {
    return api.app.listRecentDocs("sales", 5);
  },
  createActions: [],
};

export { SalesHomePage, SaleDocPage };

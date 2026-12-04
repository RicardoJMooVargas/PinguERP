import { api, type ErpUiModule } from "@pingu/core-contracts";
import QuotationsHomePage from "./QuotationsHomePage.vue";
import QuotationDocPage from "./QuotationDocPage.vue";

export const module: ErpUiModule = {
  id: "quotations",
  name: "Cotizaciones",
  icon: "📄",
  basePath: "/cotizaciones",
  mainDocument: {
    singular: "Cotización",
    plural: "Cotizaciones",
  },
  routes: [
    {
      path: "/cotizaciones",
      name: "quotations-home",
      component: QuotationsHomePage,
    },
    {
      path: "/cotizaciones/:id",
      name: "quotation-doc",
      component: QuotationDocPage,
    },
  ],
  async listRecent() {
    return api.app.listRecentDocs("quotations", 5);
  },
  createActions: [
    {
      label: "Cotización de Producción",
      icon: "🏭",
      async run() {
        const created = await api.quotations.create("production", null);
        return `/cotizaciones/${created.id}`;
      },
    },
    {
      label: "Cotización de Productos",
      icon: "🛒",
      async run() {
        const created = await api.quotations.create("product_sale", null);
        return `/cotizaciones/${created.id}`;
      },
    },
    {
      label: "Cotización de Servicio",
      icon: "🛠️",
      async run() {
        const created = await api.quotations.create("service", null);
        return `/cotizaciones/${created.id}`;
      },
    },
  ],
};

export { QuotationsHomePage, QuotationDocPage };

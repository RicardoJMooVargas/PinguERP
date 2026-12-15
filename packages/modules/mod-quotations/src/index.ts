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
      path: "/cotizaciones/nuevo",
      name: "quotation-new",
      component: QuotationDocPage,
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
        return "/cotizaciones/nuevo?mode=edit&type=production";
      },
    },
    {
      label: "Cotización de Productos",
      icon: "🛒",
      async run() {
        return "/cotizaciones/nuevo?mode=edit&type=product_sale";
      },
    },
    {
      label: "Cotización de Servicio",
      icon: "🛠️",
      async run() {
        return "/cotizaciones/nuevo?mode=edit&type=service";
      },
    },
  ],
};

export { QuotationsHomePage, QuotationDocPage };

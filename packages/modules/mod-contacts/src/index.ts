import { api, type ErpUiModule } from "@pingu/core-contracts";
import ContactsHomePage from "./ContactsHomePage.vue";
import ContactDocPage from "./ContactDocPage.vue";

export const module: ErpUiModule = {
  id: "contacts",
  name: "Contactos",
  icon: "👥",
  basePath: "/contactos",
  mainDocument: {
    singular: "Contacto",
    plural: "Contactos",
  },
  routes: [
    {
      path: "/contactos",
      name: "contacts-home",
      component: ContactsHomePage,
    },
    {
      path: "/contactos/nuevo",
      name: "contact-new",
      component: ContactDocPage,
    },
    {
      path: "/contactos/:id",
      name: "contact-doc",
      component: ContactDocPage,
    },
  ],
  async listRecent() {
    return api.app.listRecentDocs("contacts", 5);
  },
  createActions: [
    {
      label: "Nuevo cliente",
      icon: "👤",
      async run() {
        return "/contactos/nuevo?mode=edit&type=customer";
      },
    },
    {
      label: "Nuevo proveedor",
      icon: "🏭",
      async run() {
        return "/contactos/nuevo?mode=edit&type=supplier";
      },
    },
  ],
};

export { ContactsHomePage, ContactDocPage };

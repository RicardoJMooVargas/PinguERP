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
        const created = await api.contacts.create({
          contactType: "customer",
          icon: "👤",
          displayName: "Nuevo cliente",
        });
        return `/contactos/${created.id}`;
      },
    },
    {
      label: "Nuevo proveedor",
      icon: "🏭",
      async run() {
        const created = await api.contacts.create({
          contactType: "supplier",
          icon: "🏭",
          displayName: "Nuevo proveedor",
        });
        return `/contactos/${created.id}`;
      },
    },
  ],
};

export { ContactsHomePage, ContactDocPage };

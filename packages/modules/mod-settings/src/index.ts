import type { ErpUiModule } from "@pingu/core-contracts";
import SettingsPage from "./SettingsPage.vue";

export const module: ErpUiModule = {
  id: "settings",
  name: "Configuración",
  icon: "⚙️",
  basePath: "/configuracion",
  mainDocument: {
    singular: "Configuración",
    plural: "Configuraciones",
  },
  routes: [
    {
      path: "/configuracion",
      name: "settings-home",
      component: SettingsPage,
    },
  ],
  async listRecent() {
    return [];
  },
  createActions: [],
};

export { SettingsPage };

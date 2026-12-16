import { api, type ErpUiModule } from "@pingu/core-contracts";
import FilesHomePage from "./FilesHomePage.vue";

export const module: ErpUiModule = {
  id: "files",
  name: "Archivos",
  icon: "📁",
  basePath: "/archivos",
  mainDocument: {
    singular: "Archivo",
    plural: "Archivos",
  },
  routes: [
    {
      path: "/archivos",
      name: "files-home",
      component: FilesHomePage,
    },
  ],
  async listRecent() {
    return api.app.listRecentDocs("files", 5);
  },
  createActions: [
    {
      label: "Adjuntar archivos a cotización",
      icon: "📁",
      async run() {
        return "/archivos?upload=1";
      },
    },
  ],
};

export { FilesHomePage };

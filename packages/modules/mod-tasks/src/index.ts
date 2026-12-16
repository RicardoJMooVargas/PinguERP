import { api, type ErpUiModule } from "@pingu/core-contracts";
import TasksHomePage from "./TasksHomePage.vue";

export const module: ErpUiModule = {
  id: "tasks",
  name: "Tareas",
  icon: "📋",
  basePath: "/tareas",
  mainDocument: {
    singular: "Pedido",
    plural: "Pedidos",
  },
  routes: [
    {
      path: "/tareas",
      name: "tasks-home",
      component: TasksHomePage,
    },
  ],
  async listRecent() {
    return api.app.listRecentDocs("tasks", 5);
  },
  createActions: [
    {
      label: "Nuevo pedido en cola",
      icon: "📋",
      async run() {
        return "/tareas?new=1";
      },
    },
  ],
};

export { TasksHomePage };

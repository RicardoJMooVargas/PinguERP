import { createApp } from "vue";
import { createPinia } from "pinia";
import { setIpcTransport, type ErpUiModule } from "@pingu/core-contracts";
import { module as modQuotations } from "@pingu/mod-quotations";
import { module as modSales } from "@pingu/mod-sales";
import { module as modCatalog } from "@pingu/mod-catalog";
import { module as modContacts } from "@pingu/mod-contacts";
import { module as modSettings } from "@pingu/mod-settings";
import { module as modTasks } from "@pingu/mod-tasks";
import { module as modFiles } from "@pingu/mod-files";
import { initTheme } from "@pingu/design-system";
import "./styles/main.css";
import App from "./App.vue";
import { buildRouter } from "./router";

const sidebarModules: ErpUiModule[] = [
  modTasks,
  modQuotations,
  modSales,
  modFiles,
  modCatalog,
  modContacts,
];

const allModules: ErpUiModule[] = [...sidebarModules, modSettings];

async function bootstrap() {
  initTheme();
  if (import.meta.env.DEV && !("__TAURI_INTERNALS__" in window)) {
    const { mockTransport } = await import("./dev/mock-ipc");
    setIpcTransport(mockTransport);
  }

  const app = createApp(App, { modules: sidebarModules });
  app.use(createPinia());
  app.use(buildRouter(allModules));
  app.mount("#app");
}

bootstrap();

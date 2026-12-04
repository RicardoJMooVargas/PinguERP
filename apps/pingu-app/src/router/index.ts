import { createRouter, createWebHashHistory, type RouteRecordRaw } from "vue-router";
import type { ErpUiModule } from "@pingu/core-contracts";
import HomePage from "../pages/HomePage.vue";

export function buildRouter(modules: ErpUiModule[]) {
  const routes: RouteRecordRaw[] = [
    {
      path: "/",
      name: "home",
      component: HomePage,
    },
    ...modules.flatMap((m) => m.routes),
  ];

  return createRouter({
    history: createWebHashHistory(),
    routes,
  });
}

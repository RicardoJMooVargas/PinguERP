import type { RouteRecordRaw } from "vue-router";
import type { DocRef } from "./types";

export interface ModuleCreateAction {
  label: string;
  icon: string;
  run(): Promise<string>;
}

export interface ErpUiModule {
  readonly id: string;
  readonly name: string;
  readonly icon: string;
  readonly basePath: string;
  readonly mainDocument: {
    singular: string;
    plural: string;
  };
  readonly routes: RouteRecordRaw[];
  listRecent(): Promise<DocRef[]>;
  readonly createActions: ModuleCreateAction[];
}

export function docRefToPath(ref: DocRef): string {
  switch (ref.module) {
    case "quotations":
      return `/cotizaciones/${ref.id}`;
    case "sales":
      return `/ventas/${ref.id}`;
    case "contacts":
      return `/contactos/${ref.id}`;
    case "catalog":
      if (ref.kind === "machine") return `/catalogo/maquina/${ref.id}`;
      if (ref.kind === "rate") return `/catalogo/tarifa/${ref.id}`;
      return `/catalogo/item/${ref.id}`;
    case "settings":
      return "/configuracion";
    case "tasks":
      return "/tareas";
    case "files":
      return "/archivos";
    default:
      return "/";
  }
}

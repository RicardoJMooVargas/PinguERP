import type { DocRef } from "./types";

export type DocumentMode = "view" | "edit";
export type PrintAudience = "client" | "internal";

export interface DocumentSpecialAction {
  id: string;
  label: string;
  icon?: string;
  shortcut?: string;
  danger?: boolean;
  disabled?: boolean;
  onSelect: () => void | Promise<void>;
}

export interface DocumentRouteHelper {
  viewPath(doc: DocRef): string;
  editPath(doc: DocRef): string;
  createPath(module: string, kind?: string | null, query?: Record<string, string>): string;
  duplicatePath(doc: DocRef): string;
}

export function docViewPath(doc: DocRef): string {
  switch (doc.module) {
    case "quotations":
      return `/cotizaciones/${doc.id}`;
    case "sales":
      return `/ventas/${doc.id}`;
    case "contacts":
      return `/contactos/${doc.id}`;
    case "catalog":
      if (doc.kind === "machine") return `/catalogo/maquina/${doc.id}`;
      if (doc.kind === "rate") return `/catalogo/tarifa/${doc.id}`;
      return `/catalogo/item/${doc.id}`;
    case "settings":
      return "/configuracion";
    case "tasks":
      return "/tareas";
    default:
      return "/";
  }
}

export function docEditLocation(doc: DocRef) {
  return {
    path: docViewPath(doc),
    query: { mode: "edit" as const },
  };
}

export function docCreateLocation(
  module: string,
  kind?: string | null,
  extraQuery: Record<string, string> = {},
) {
  const query: Record<string, string> = { mode: "edit", ...extraQuery };
  switch (module) {
    case "quotations":
      if (kind) query.type = kind;
      return { path: "/cotizaciones/nuevo", query };
    case "contacts":
      if (kind) query.type = kind;
      return { path: "/contactos/nuevo", query };
    case "catalog":
      if (kind === "machine") return { path: "/catalogo/maquina/nuevo", query };
      if (kind === "rate") return { path: "/catalogo/tarifa/nuevo", query };
      if (kind && kind !== "item") query.kind = kind;
      return { path: "/catalogo/item/nuevo", query };
    default:
      return { path: "/" };
  }
}

export function docDuplicateLocation(doc: DocRef) {
  const query: Record<string, string> = { mode: "edit", from: doc.id };
  switch (doc.module) {
    case "quotations":
      return { path: "/cotizaciones/nuevo", query };
    case "contacts":
      return { path: "/contactos/nuevo", query };
    case "catalog":
      if (doc.kind === "machine") return { path: "/catalogo/maquina/nuevo", query };
      if (doc.kind === "rate") return { path: "/catalogo/tarifa/nuevo", query };
      return { path: "/catalogo/item/nuevo", query };
    default:
      return { path: docViewPath(doc) };
  }
}

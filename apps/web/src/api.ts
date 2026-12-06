// Client HTTP de l'API locale. Aucune donnée métier n'est codée ici : tout
// vient des réponses du serveur.

import { toWireElements } from "./composition";
import type { BitmapSettings } from "./state";
import type {
  ApiErrorBody,
  ComposeElement,
  EditOperation,
  EnginesPayload,
  ExportFormat,
  MotifPayload,
  OptimizeResponse,
  Presets,
} from "./types";

async function readError(response: Response): Promise<string> {
  try {
    const body = (await response.json()) as ApiErrorBody;
    if (body && typeof body.message === "string" && body.message.trim() !== "") {
      return body.message;
    }
  } catch {
    // Corps non JSON : message générique ci-dessous.
  }
  return `Le serveur a répondu ${response.status}. Réessayez dans un instant.`;
}

async function getJson<T>(url: string): Promise<T> {
  const response = await fetch(url);
  if (!response.ok) {
    throw new Error(await readError(response));
  }
  return (await response.json()) as T;
}

export function fetchPresets(): Promise<Presets> {
  return getJson<Presets>("/api/presets");
}

export function fetchDemo(): Promise<MotifPayload> {
  return getJson<MotifPayload>("/api/demo-motif");
}

export function fetchEngines(): Promise<EnginesPayload> {
  return getJson<EnginesPayload>("/api/engines");
}

export function generate(
  artwork: File,
  machineId: string,
  fabricId: string,
  bitmap: BitmapSettings,
  engineId?: string,
): Promise<MotifPayload> {
  const form = new FormData();
  form.append("artwork", artwork, artwork.name);
  form.append("machine_id", machineId);
  form.append("fabric_id", fabricId);
  if (engineId) {
    form.append("digitizer", engineId);
  }
  form.append("max_colors", String(bitmap.maxColors));
  form.append("target_width_mm", String(bitmap.targetWidthMm));
  form.append("simplify_mm", String(bitmap.simplifyMm));
  form.append("background_mode", bitmap.backgroundMode);
  if (bitmap.backgroundMode === "color") {
    form.append("background_color", bitmap.backgroundColor);
  }
  form.append("background_tolerance", String(bitmap.backgroundTolerance));
  if (bitmap.backgroundScope !== "auto") {
    form.append("background_scope", bitmap.backgroundScope);
  }
  const excludeColors = (bitmap.excludeColors ?? "")
    .split(",")
    .map((color) => color.trim())
    .filter(Boolean)
    .join(",");
  if (excludeColors) {
    form.append("exclude_colors", excludeColors);
  }
  return fetch("/api/generate", { method: "POST", body: form }).then(async (response) => {
    if (!response.ok) {
      throw new Error(await readError(response));
    }
    return (await response.json()) as MotifPayload;
  });
}

export function correct(
  payload: MotifPayload,
  rule: string,
  indices: number[],
): Promise<MotifPayload> {
  return fetch("/api/correct", {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify({
      motif: payload.motif,
      machine_id: payload.machine.id,
      fabric_id: payload.fabric.id,
      rule,
      indices,
    }),
  }).then(async (response) => {
    if (!response.ok) {
      throw new Error(await readError(response));
    }
    return (await response.json()) as MotifPayload;
  });
}

export async function optimize(payload: MotifPayload): Promise<OptimizeResponse> {
  const response = await fetch("/api/optimize", {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify({
      motif: payload.motif,
      machine_id: payload.machine.id,
      fabric_id: payload.fabric.id,
    }),
  });
  if (!response.ok) {
    throw new Error(await readError(response));
  }
  return (await response.json()) as OptimizeResponse;
}

export async function composeMotif(
  elements: ComposeElement[],
  name: string,
  machineId: string,
  fabricId: string,
): Promise<MotifPayload> {
  const response = await fetch("/api/compose", {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify({
      name,
      machine_id: machineId,
      fabric_id: fabricId,
      elements: toWireElements(elements),
    }),
  });
  if (!response.ok) {
    throw new Error(await readError(response));
  }
  return (await response.json()) as MotifPayload;
}

export async function editMotif(
  payload: MotifPayload,
  operation: EditOperation,
  machineId: string = payload.machine.id,
  fabricId: string = payload.fabric.id,
): Promise<MotifPayload> {
  const response = await fetch("/api/edit", {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify({
      motif: payload.motif,
      machine_id: machineId,
      fabric_id: fabricId,
      operation,
    }),
  });
  if (!response.ok) {
    throw new Error(await readError(response));
  }
  return (await response.json()) as MotifPayload;
}

export interface ExportDownload {
  format: ExportFormat;
  blob: Blob;
  /** Enregistrements machine (DST uniquement). */
  records: number;
  bytes: number;
  points: number;
  /** Couleurs de la table (PES uniquement). */
  colors: number;
  filename: string;
}

export async function exportMotif(
  payload: MotifPayload,
  format: ExportFormat,
): Promise<ExportDownload> {
  const response = await fetch(`/api/export/${format}`, {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify({ motif: payload.motif, machine_id: payload.machine.id }),
  });
  if (!response.ok) {
    throw new Error(await readError(response));
  }
  const header = (name: string) => Number(response.headers.get(`x-${format}-${name}`) ?? "0");
  const disposition = response.headers.get("content-disposition") ?? "";
  const match = /filename="([^"]+)"/.exec(disposition);
  const blob = await response.blob();
  return {
    format,
    blob,
    records: format === "dst" ? header("records") : 0,
    bytes: header("bytes"),
    points: header("points"),
    colors: format === "pes" ? header("colors") : 0,
    filename: match ? match[1] : `motif.${format}`,
  };
}

export function download(blob: Blob, filename: string): void {
  const url = URL.createObjectURL(blob);
  const link = document.createElement("a");
  link.href = url;
  link.download = filename;
  document.body.appendChild(link);
  link.click();
  link.remove();
  setTimeout(() => URL.revokeObjectURL(url), 2000);
}

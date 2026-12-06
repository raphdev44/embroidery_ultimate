// État de la vue et règles d'interface, sans dépendance à React (testables).

import type {
  ExportFormat,
  Indicators,
  MachineProfile,
  Motif,
  MotifPayload,
  OptimizeReport,
  RuleResult,
} from "./types";

export interface ViewState {
  scale: number;
  offsetX: number;
  offsetY: number;
}

export const INITIAL_VIEW: ViewState = { scale: 1, offsetX: 0, offsetY: 0 };

export interface HoopView {
  widthMm: number;
  heightMm: number;
  label: string;
}

/** Cadre affiché tant que les presets ne sont pas chargés. */
export const DEFAULT_HOOP: HoopView = {
  widthMm: 120,
  heightMm: 120,
  label: "120 Square 120 × 120 mm",
};

/** Cadre réel d'un profil machine, s'il est correctement dimensionné. */
export function hoopFromMachine(machine: MachineProfile | null | undefined): HoopView | null {
  if (!machine || !machine.max_width_mm || !machine.max_height_mm) return null;
  return {
    widthMm: machine.max_width_mm,
    heightMm: machine.max_height_mm,
    label: machine.hoop_label,
  };
}

/** Cadre Pfaff du profil machine courant, avec repli sur le 120 × 120. */
export function hoopFor(payload: MotifPayload | null): HoopView {
  return hoopFromMachine(payload?.machine) ?? DEFAULT_HOOP;
}

export const MIN_SCALE = 0.2;
export const MAX_SCALE = 60;

function clamp(value: number, low: number, high: number): number {
  return Math.max(low, Math.min(high, value));
}

/**
 * Zoom centré sur le curseur : le point du motif sous le curseur reste sous le
 * curseur après le zoom.
 */
export function zoomAt(
  view: ViewState,
  factor: number,
  cursor: { x: number; y: number },
): ViewState {
  const scale = clamp(view.scale * factor, MIN_SCALE, MAX_SCALE);
  if (scale === view.scale) return view;
  const k = scale / view.scale;
  return {
    scale,
    offsetX: cursor.x - k * (cursor.x - view.offsetX),
    offsetY: cursor.y - k * (cursor.y - view.offsetY),
  };
}

export function pan(view: ViewState, dx: number, dy: number): ViewState {
  return { ...view, offsetX: view.offsetX + dx, offsetY: view.offsetY + dy };
}

/** Point monde -> point écran. */
export function worldToScreen(
  view: ViewState,
  point: { x: number; y: number },
): { x: number; y: number } {
  return { x: point.x * view.scale + view.offsetX, y: point.y * view.scale + view.offsetY };
}

/** Point écran -> point monde. */
export function screenToWorld(
  view: ViewState,
  point: { x: number; y: number },
): { x: number; y: number } {
  return { x: (point.x - view.offsetX) / view.scale, y: (point.y - view.offsetY) / view.scale };
}

/** Cadre le motif dans la zone visible (le Y du motif va vers le bas). */
export function fitView(motif: Motif, width: number, height: number, padding = 24): ViewState {
  if (motif.stitches.length === 0 || width <= 0 || height <= 0) return INITIAL_VIEW;
  let minX = Infinity;
  let minY = Infinity;
  let maxX = -Infinity;
  let maxY = -Infinity;
  for (const s of motif.stitches) {
    minX = Math.min(minX, s.x);
    minY = Math.min(minY, s.y);
    maxX = Math.max(maxX, s.x);
    maxY = Math.max(maxY, s.y);
  }
  const spanX = Math.max(maxX - minX, 0.001);
  const spanY = Math.max(maxY - minY, 0.001);
  const scale = Math.min((width - 2 * padding) / spanX, (height - 2 * padding) / spanY);
  const safeScale = clamp(scale, MIN_SCALE, MAX_SCALE);
  return {
    scale: safeScale,
    offsetX: (width - spanX * safeScale) / 2 - minX * safeScale,
    offsetY: (height - spanY * safeScale) / 2 - minY * safeScale,
  };
}

/** L'export n'est possible que si un motif existe et qu'aucune alerte ne bloque. */
export function canExport(payload: MotifPayload | null): boolean {
  if (!payload) return false;
  if (payload.motif.stitches.length === 0) return false;
  return !payload.quality.blocking;
}

/** Seules les règles découpables ou sous-couchables ont une correction 1-clic. */
export function correctableRule(rule: RuleResult): boolean {
  return !rule.ok && rule.applicable && ["T1", "T4", "T10"].includes(rule.id);
}

/** Formats d'export proposés par le profil machine courant. */
export function availableFormats(payload: MotifPayload | null): ExportFormat[] {
  if (!payload) return [];
  const formats = (payload.machine.export_formats ?? []).filter(
    (format): format is ExportFormat => format === "dst" || format === "pes",
  );
  return formats.length > 0 ? formats : ["dst"];
}

/** Résumé lisible du gain d'optimisation, construit depuis le rapport API. */
export function optimizeSummary(report: OptimizeReport): string {
  if (!report.improved) {
    return "Le motif est déjà optimal pour cette machine : aucun gain mesurable.";
  }
  const mm = (value: number) => `${value.toFixed(1).replace(".", ",")} mm`;
  const details = [
    `${report.before.points} → ${report.after.points} points`,
    `${report.before.jumps} → ${report.after.jumps} saut(s)`,
    `${report.before.trims} → ${report.after.trims} coupe(s)`,
    `déplacements ${mm(report.before.travel_mm)} → ${mm(report.after.travel_mm)}`,
  ];
  return `Motif optimisé : ${details.join(", ")}.`;
}

/** Raison lisible d'un export désactivé. */
export function exportDisabledReason(payload: MotifPayload | null): string | null {
  if (!payload) return "Générez d'abord un motif (ou chargez le motif de démonstration).";
  if (payload.motif.stitches.length === 0) return "Le motif ne contient aucun point.";
  if (payload.quality.blocking) {
    return payload.quality.blocking_message ?? "Une alerte bloquante empêche l'export.";
  }
  return null;
}

function escapeHtml(value: string): string {
  return value
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function formatMm(value: number): string {
  return `${value.toFixed(1).replace(".", ",")} mm`;
}

function formatMinutes(seconds: number): string {
  const minutes = Math.floor(seconds / 60);
  const rest = Math.round(seconds % 60);
  return minutes > 0 ? `${minutes} min ${rest} s` : `${rest} s`;
}

/** Fiche de production HTML, construite uniquement à partir des données API. */
export function productionSheetHtml(payload: MotifPayload): string {
  const { motif, indicators, quality, machine, fabric } = payload;
  const colors = indicators.colors
    .map(
      (color) =>
        `<tr><td>${escapeHtml(color.label)}</td><td>${color.stitch_count}</td>` +
        `<td>${(color.thread_mm / 1000).toFixed(2).replace(".", ",")} m</td></tr>`,
    )
    .join("");
  const rules = quality.results
    .map(
      (rule) =>
        `<tr><td>${rule.id}</td><td>${escapeHtml(rule.label)}</td>` +
        `<td>${!rule.applicable ? "non applicable" : rule.ok ? "OK" : "KO — " + escapeHtml(rule.message)}</td></tr>`,
    )
    .join("");
  const warnings = payload.warnings.length
    ? `<h2>Avertissements d'import</h2><ul>${payload.warnings
        .map((w) => `<li>${escapeHtml(w)}</li>`)
        .join("")}</ul>`
    : "";
  return `<!doctype html>
<html lang="fr"><head><meta charset="utf-8"><title>Fiche de production — ${escapeHtml(motif.name)}</title>
<style>
body{font-family:system-ui,sans-serif;margin:32px;color:#222}
h1{font-size:22px;margin:0 0 4px}
table{border-collapse:collapse;margin:12px 0;width:100%}
th,td{border:1px solid #ccc;padding:6px 8px;text-align:left;font-size:14px}
th{background:#f2efe6}
.meta{color:#555;font-size:13px}
</style></head><body>
<h1>Fiche de production — ${escapeHtml(motif.name)}</h1>
<p class="meta">Machine : ${escapeHtml(machine.name)} (${escapeHtml(machine.hoop_label)}) ·
Tissu : ${escapeHtml(fabric.name)}<br>
Stabilisateur recommandé : ${escapeHtml(fabric.stabilizer)} — ${escapeHtml(fabric.stabilizer_reason)}<br>
Aiguille : ${escapeHtml(fabric.needle)}</p>
<h2>Dimensions et indicateurs</h2>
<table>
<tr><th>Largeur</th><td>${formatMm(motif.width_mm)}</td><th>Hauteur</th><td>${formatMm(motif.height_mm)}</td></tr>
<tr><th>Points</th><td>${indicators.total_points}</td><th>Changements de couleur</th><td>${indicators.color_changes}</td></tr>
<tr><th>Satin / Fill / Run</th><td>${indicators.satin_points} / ${indicators.fill_points} / ${indicators.run_points}</td>
<th>Sauts / Coupes</th><td>${indicators.jump_points} / ${indicators.trim_points}</td></tr>
<tr><th>Temps estimé</th><td>${formatMinutes(indicators.estimated_time_s)}</td>
<th>Fil total</th><td>${(indicators.thread_mm / 1000).toFixed(2).replace(".", ",")} m</td></tr>
</table>
<h2>Ordre des couleurs</h2>
<table><tr><th>Fil</th><th>Points</th><th>Fil consommé</th></tr>${colors}</table>
<h2>Contrôle qualité T1–T11</h2>
<table><tr><th>Règle</th><th>Libellé</th><th>Verdict</th></tr>${rules}</table>
${warnings}
<p class="meta">Fiche générée localement — aucune donnée n'est envoyée sur Internet.</p>
</body></html>`;
}

/** Résumé des indicateurs pour l'interface (libellés fournis par l'API). */
export function indicatorRows(indicators: Indicators): { label: string; value: string }[] {
  const mm = (value: number) => `${value.toFixed(1).replace(".", ",")} mm`;
  return [
    { label: "Points", value: String(indicators.total_points) },
    { label: "Points satin", value: String(indicators.satin_points) },
    { label: "Points de remplissage", value: String(indicators.fill_points) },
    { label: "Points de liaison", value: String(indicators.run_points) },
    { label: "Sous-couche", value: String(indicators.underlay_points) },
    { label: "Sauts", value: String(indicators.jump_points) },
    { label: "Coupes", value: String(indicators.trim_points) },
    { label: "Changements de couleur", value: String(indicators.color_changes) },
    { label: "Fil estimé", value: `${(indicators.thread_mm / 1000).toFixed(2).replace(".", ",")} m` },
    { label: "Temps estimé", value: formatMinutes(indicators.estimated_time_s) },
    { label: "Dimensions", value: `${mm(indicators.width_mm)} × ${mm(indicators.height_mm)}` },
  ];
}

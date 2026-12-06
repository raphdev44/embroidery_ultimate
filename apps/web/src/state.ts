// État de la vue et règles d'interface, sans dépendance à React (testables).

import type {
  Assignment,
  ExportFormat,
  Indicators,
  MachineProfile,
  Motif,
  MotifPayload,
  OptimizeReport,
  RuleResult,
  Stitch,
  StitchType,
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

export type ArtworkKind = "svg" | "image";

export type BitmapBackgroundMode = "none" | "auto_borders" | "color";
export type BitmapBackgroundScope = "auto" | "connected" | "all";

/** Réglages de digitalisation d'une image raster. */
export interface BitmapSettings {
  maxColors: number;
  targetWidthMm: number;
  simplifyMm: number;
  backgroundMode: BitmapBackgroundMode;
  backgroundColor: string;
  backgroundTolerance: number;
  backgroundScope: BitmapBackgroundScope;
  /** Liste de couleurs #rrggbb séparées par des virgules. */
  excludeColors: string;
}

export const BITMAP_SETTINGS_DEFAULTS: BitmapSettings = {
  maxColors: 8,
  targetWidthMm: 100,
  simplifyMm: 0.4,
  backgroundMode: "auto_borders",
  backgroundColor: "#ffffff",
  backgroundTolerance: 18,
  backgroundScope: "auto",
  excludeColors: "",
};

export const BITMAP_LIMITS = {
  maxColors: { min: 2, max: 16 },
  targetWidthMm: { min: 20, max: 360 },
  simplifyMm: { min: 0.1, max: 1.5 },
  backgroundTolerance: { min: 0, max: 60 },
} as const;

export const BITMAP_BACKGROUND_MODES: { value: BitmapBackgroundMode; label: string }[] = [
  { value: "none", label: "Aucun" },
  { value: "auto_borders", label: "Automatique (bords)" },
  { value: "color", label: "Couleur choisie" },
];

export const BITMAP_BACKGROUND_SCOPES: { value: BitmapBackgroundScope; label: string }[] = [
  { value: "auto", label: "Automatique (selon le mode)" },
  { value: "connected", label: "Connectées aux bords" },
  { value: "all", label: "Toutes zones" },
];

/** Choix de simplification proposés dans l'interface, en millimètres. */
export const BITMAP_SIMPLIFY_OPTIONS = [
  { value: 0.2, label: "Faible — 0,2 mm" },
  { value: 0.4, label: "Moyenne — 0,4 mm" },
  { value: 0.8, label: "Forte — 0,8 mm" },
] as const;

/** Applique les bornes des réglages bitmap, y compris aux valeurs saisies. */
export function normalizeBitmapSettings(settings: Partial<BitmapSettings>): BitmapSettings {
  const finite = (value: number | undefined, fallback: number) =>
    typeof value === "number" && Number.isFinite(value) ? value : fallback;
  const maxColors = Math.round(
    clamp(
      finite(settings.maxColors, BITMAP_SETTINGS_DEFAULTS.maxColors),
      BITMAP_LIMITS.maxColors.min,
      BITMAP_LIMITS.maxColors.max,
    ),
  );
  const targetWidthMm = clamp(
    finite(settings.targetWidthMm, BITMAP_SETTINGS_DEFAULTS.targetWidthMm),
    BITMAP_LIMITS.targetWidthMm.min,
    BITMAP_LIMITS.targetWidthMm.max,
  );
  const simplifyMm = clamp(
    finite(settings.simplifyMm, BITMAP_SETTINGS_DEFAULTS.simplifyMm),
    BITMAP_LIMITS.simplifyMm.min,
    BITMAP_LIMITS.simplifyMm.max,
  );
  const backgroundTolerance = clamp(
    finite(settings.backgroundTolerance, BITMAP_SETTINGS_DEFAULTS.backgroundTolerance),
    BITMAP_LIMITS.backgroundTolerance.min,
    BITMAP_LIMITS.backgroundTolerance.max,
  );
  const backgroundMode = BITMAP_BACKGROUND_MODES.some(
    (option) => option.value === settings.backgroundMode,
  )
    ? (settings.backgroundMode as BitmapBackgroundMode)
    : BITMAP_SETTINGS_DEFAULTS.backgroundMode;
  const backgroundScope = BITMAP_BACKGROUND_SCOPES.some(
    (option) => option.value === settings.backgroundScope,
  )
    ? (settings.backgroundScope as BitmapBackgroundScope)
    : BITMAP_SETTINGS_DEFAULTS.backgroundScope;
  const backgroundColor = /^#[0-9a-f]{6}$/i.test(settings.backgroundColor ?? "")
    ? (settings.backgroundColor as string)
    : BITMAP_SETTINGS_DEFAULTS.backgroundColor;
  const excludeColors = (settings.excludeColors ?? "").trim();
  return {
    maxColors,
    targetWidthMm,
    simplifyMm,
    backgroundMode,
    backgroundColor,
    backgroundTolerance,
    backgroundScope,
    excludeColors,
  };
}

/** Un SVG comme une image raster peuvent désormais être générés. */
export function canGenerateArtwork(artwork: { kind: ArtworkKind } | null): boolean {
  return artwork !== null;
}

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

// ---------------------------------------------------------------------------
// Aperçu rapide / réaliste : mode global, couleurs et progression.
// ---------------------------------------------------------------------------

/** Mode d'aperçu partagé par tous les écrans affichant un motif. */
export type PreviewMode = "quick" | "realistic";

export const PREVIEW_MODE_KEY = "broderie.previewMode";
export const DEFAULT_PREVIEW_MODE: PreviewMode = "quick";

/** Sous-ensemble du stockage local utilisé pour la persistance du mode. */
export interface PreviewModeStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
}

/** Lecture défensive : toute valeur absente ou inconnue retombe sur « rapide ». */
export function parsePreviewMode(raw: unknown): PreviewMode {
  return raw === "realistic" ? "realistic" : DEFAULT_PREVIEW_MODE;
}

export function loadPreviewMode(storage?: PreviewModeStorage | null): PreviewMode {
  if (!storage) return DEFAULT_PREVIEW_MODE;
  try {
    return parsePreviewMode(storage.getItem(PREVIEW_MODE_KEY));
  } catch {
    return DEFAULT_PREVIEW_MODE;
  }
}

export function savePreviewMode(
  mode: PreviewMode,
  storage?: PreviewModeStorage | null,
): void {
  if (!storage) return;
  try {
    storage.setItem(PREVIEW_MODE_KEY, mode);
  } catch {
    // Stockage indisponible (navigation privée, quota) : le mode reste en mémoire.
  }
}

export function togglePreviewMode(mode: PreviewMode): PreviewMode {
  return mode === "quick" ? "realistic" : "quick";
}

/** Moteur de numérisation actif, persisté localement. */
export const ENGINE_STORAGE_KEY = "broderie.engine";

/** Lit l'identifiant du moteur ; toute valeur invalide est ignorée. */
export function loadEngine(
  storage?: PreviewModeStorage | null,
): string | null {
  if (!storage) return null;
  try {
    const raw = storage.getItem(ENGINE_STORAGE_KEY)?.trim() ?? "";
    return /^[a-z0-9][a-z0-9_-]{0,31}$/i.test(raw) ? raw : null;
  } catch {
    return null;
  }
}

export function saveEngine(
  id: string,
  storage?: PreviewModeStorage | null,
): void {
  if (!storage) return;
  try {
    storage.setItem(ENGINE_STORAGE_KEY, id);
  } catch {
    // Stockage indisponible : le moteur reste en mémoire pour la session.
  }
}

/** Palette technique du mode rapide, conservée par type de point. */
export const STITCH_TYPE_COLORS: Record<StitchType, string> = {
  satin: "#c0392b",
  fill: "#2c7fb8",
  run: "#1e8449",
  zigzag: "#8e44ad",
  jump: "#8a8a8a",
  trim: "#8a8a8a",
};

/** Part de blanc ajoutée à la teinte d'un type pour la sous-couche (rapide). */
export const UNDERLAY_LIGHTEN = 0.45;

function hexChannels(color: string): [number, number, number] | null {
  const match = /^#([0-9a-f]{3}|[0-9a-f]{6})$/i.exec(color.trim());
  if (!match) return null;
  const hex = match[1];
  const full =
    hex.length === 3
      ? hex
          .split("")
          .map((part) => part + part)
          .join("")
      : hex;
  return [
    Number.parseInt(full.slice(0, 2), 16),
    Number.parseInt(full.slice(2, 4), 16),
    Number.parseInt(full.slice(4, 6), 16),
  ];
}

/** Éclaircit une couleur hexadécimale ; toute autre notation est renvoyée telle quelle. */
export function lightenColor(color: string, amount = UNDERLAY_LIGHTEN): string {
  const channels = hexChannels(color);
  if (!channels) return color;
  const ratio = Math.max(0, Math.min(1, amount));
  const [r, g, b] = channels.map((channel) =>
    Math.round(channel + (255 - channel) * ratio),
  );
  const hex = (value: number) => value.toString(16).padStart(2, "0");
  return `#${hex(r)}${hex(g)}${hex(b)}`;
}

/**
 * Couleur effective d'un point.
 *
 * - Rapide : palette technique par type, sous-couche éclaircie.
 * - Réaliste : couleur du fil affecté (`assignment`), puis palette par type,
 *   puis noir — ordre strict, sans dépendance à l'API.
 */
export function stitchColor(
  stitch: Pick<Stitch, "stitch_type" | "underlayer" | "color_index">,
  assignment: Assignment[],
  mode: PreviewMode,
): string {
  if (mode === "realistic") {
    const entry = assignment.find(
      (item) => item.color_index === stitch.color_index && Boolean(item.color),
    );
    if (entry) return entry.color;
  }
  const base = STITCH_TYPE_COLORS[stitch.stitch_type] ?? "#000000";
  if (mode === "quick" && stitch.underlayer) {
    return lightenColor(base, UNDERLAY_LIGHTEN);
  }
  return base;
}

/**
 * Répartition des points à l'écran : le rapide tronque net, le réaliste
 * conserve la suite du motif en fantôme.
 */
export function simulationCounts(
  index: number,
  total: number,
  mode: PreviewMode,
): { solid: number; ghost: number } {
  const safeTotal = Math.max(0, Math.floor(total));
  const solid = Math.max(0, Math.min(safeTotal, Math.round(index)));
  return { solid, ghost: mode === "realistic" ? safeTotal - solid : 0 };
}

/** Sous-ensemble du profil tissu nécessaire à l'aperçu. */
export interface FabricLook {
  id?: string;
  preview_color?: string;
  weave_pitch_mm?: number;
}

export const FABRIC_PREVIEW_FALLBACK = "#e9dcc3";

const FABRIC_PREVIEW_COLORS: Record<string, string> = {
  coton: "#f3ecdd",
  jersey: "#e9e2d2",
  denim: "#66788f",
};

const FABRIC_WEAVE_MM: Record<string, number> = {
  coton: 0.5,
  jersey: 0.42,
  denim: 0.35,
};

/** Couleur d'aperçu du tissu : preset, puis table par identifiant, puis repli. */
export function fabricPreviewColor(fabric?: FabricLook | null): string {
  if (fabric?.preview_color) return fabric.preview_color;
  if (fabric?.id && FABRIC_PREVIEW_COLORS[fabric.id]) return FABRIC_PREVIEW_COLORS[fabric.id];
  return FABRIC_PREVIEW_FALLBACK;
}

/** Pas de trame du tissu, en millimètres. */
export function fabricWeavePitchMm(fabric?: FabricLook | null): number {
  if (typeof fabric?.weave_pitch_mm === "number" && fabric.weave_pitch_mm > 0) {
    return fabric.weave_pitch_mm;
  }
  if (fabric?.id && FABRIC_WEAVE_MM[fabric.id]) return FABRIC_WEAVE_MM[fabric.id];
  return FABRIC_WEAVE_MM.coton;
}

/** Couleur atténuée du mode rapide : même tissu, plus clair, sans trame. */
export function quickFabricColor(fabric?: FabricLook | null): string {
  return lightenColor(fabricPreviewColor(fabric), 0.2);
}

/** Échelle quantifiée en puissance de 2 (clé du cache de rendu réaliste). */
export function scaleBucket(scale: number): number {
  if (!Number.isFinite(scale) || scale <= 0) return 1;
  return 2 ** Math.ceil(Math.log2(scale));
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

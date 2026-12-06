// Types du contrat JSON renvoyé par l'API Rust.

export type StitchType = "run" | "satin" | "fill" | "zigzag" | "jump" | "trim";

/** Formats d'export réellement produits par le serveur. */
export type ExportFormat = "dst" | "pes";

export interface Stitch {
  x: number;
  y: number;
  length: number;
  width: number;
  spacing: number;
  stitch_type: StitchType;
  underlayer: boolean;
  density: number;
  jump: number;
  color_index: number;
  pull_compensation_mm: number;
}

export interface Motif {
  name: string;
  stitches: Stitch[];
  width_mm: number;
  height_mm: number;
  area_mm2: number;
  metadata_complete: boolean;
}

export interface RuleResult {
  id: string;
  label: string;
  ok: boolean;
  applicable: boolean;
  severity: string;
  message: string;
  observed: string;
  threshold: string;
  recommendation: string;
  stitch_indices: number[];
}

export interface QualityReport {
  results: RuleResult[];
  ok: boolean;
  blocking: boolean;
  blocking_message: string | null;
  failed_count: number;
}

export interface ColorIndicators {
  color_index: number;
  label: string;
  stitch_count: number;
  length_mm: number;
  thread_mm: number;
}

export interface Indicators {
  total_points: number;
  run_points: number;
  satin_points: number;
  fill_points: number;
  zigzag_points: number;
  jump_points: number;
  trim_points: number;
  underlay_points: number;
  color_count: number;
  color_changes: number;
  real_stitch_count: number;
  total_stitch_length_mm: number;
  thread_mm: number;
  estimated_time_s: number;
  estimated_time_min: number;
  width_mm: number;
  height_mm: number;
  density_per_cm2: number;
  colors: ColorIndicators[];
}

export interface Assignment {
  element: string;
  stitch_type: string;
  color_index: number;
  color: string;
  reason: string;
}

export interface MachineProfile {
  id: string;
  name: string;
  description: string;
  hoop_label: string;
  max_width_mm: number | null;
  max_height_mm: number | null;
  max_stitch_mm: number;
  max_trims: number;
  long_jump_mm: number;
  max_long_jumps: number;
  formats: string[];
  /** Formats que le serveur sait écrire pour ce profil. */
  export_formats: string[];
  notes: string[];
}

export interface FabricProfile {
  id: string;
  name: string;
  description: string;
  fill_spacing_mm: number;
  fill_stitch_length_mm: number;
  underlay: string;
  stabilizer: string;
  stabilizer_reason: string;
  needle: string;
  /** Couleur d'aperçu du tissu (hex sRGB) ; absente des anciens presets. */
  preview_color?: string;
  /** Pas de la trame d'aperçu en millimètres ; absent des anciens presets. */
  weave_pitch_mm?: number;
}

export interface OptimizeStats {
  points: number;
  jumps: number;
  trims: number;
  travel_mm: number;
  thread_mm: number;
  estimated_time_s: number;
}

export interface OptimizeReport {
  before: OptimizeStats;
  after: OptimizeStats;
  merged_stitches: number;
  removed_jumps: number;
  removed_trims: number;
  reordered_objects: number;
  improved: boolean;
}

export interface OptimizeResponse {
  payload: MotifPayload;
  report: OptimizeReport;
}

export interface MotifPayload {
  motif: Motif;
  quality: QualityReport;
  indicators: Indicators;
  warnings: string[];
  assignment: Assignment[];
  machine: MachineProfile;
  fabric: FabricProfile;
}

export interface EngineInfo {
  id: string;
  name: string;
  description: string;
}

export interface EnginesPayload {
  default_id: string;
  engines: EngineInfo[];
}

export interface Presets {
  machines: MachineProfile[];
  fabrics: FabricProfile[];
  default_machine_id: string;
  default_fabric_id: string;
}

export interface Placement {
  x: number;
  y: number;
  scale: number;
  rotation_deg: number;
  mirror_x: boolean;
  mirror_y: boolean;
}

/** Forme, lettrage ou motif placé dans l'atelier de composition. */
export type ElementKindPayload =
  | { type: "rectangle"; width_mm: number; height_mm: number }
  | { type: "ellipse"; width_mm: number; height_mm: number }
  | { type: "star"; outer_mm: number; inner_ratio: number; points: number }
  | { type: "frame"; width_mm: number; height_mm: number; thickness_mm: number }
  | { type: "line"; length_mm: number }
  | {
      type: "text";
      text: string;
      height_mm: number;
      stroke_width_mm: number;
      letter_spacing_mm: number;
      style: "satin" | "run";
    }
  | { type: "motif"; motif: Motif };

export interface ComposeElement {
  id: string;
  color_index: number;
  placement: Placement;
  kind: ElementKindPayload;
}

/** Élément tel qu'envoyé à `/api/compose` (sans identifiant d'interface). */
export type ComposeElementWire = ElementKindPayload & {
  placement: Placement;
  color_index: number;
};

export type EditOperation =
  | { op: "translate"; dx: number; dy: number }
  | { op: "rotate"; deg: number }
  | { op: "scale"; factor: number }
  | { op: "mirror"; axis: "x" | "y" }
  | { op: "delete_color"; color_index: number };

export interface ApiErrorBody {
  erreur?: boolean;
  message?: string;
}

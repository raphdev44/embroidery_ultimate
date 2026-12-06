import { describe, expect, it } from "vitest";

import { advance, clampIndex, nextIndex, progress } from "./simulation";
import {
  DEFAULT_HOOP,
  availableFormats,
  canExport,
  hoopFor,
  hoopFromMachine,
  exportDisabledReason,
  fitView,
  pan,
  screenToWorld,
  worldToScreen,
  zoomAt,
  productionSheetHtml,
  optimizeSummary,
} from "./state";
import type { Motif, MotifPayload } from "./types";

function motif(): Motif {
  return {
    name: "test",
    width_mm: 10,
    height_mm: 10,
    area_mm2: 0,
    metadata_complete: true,
    stitches: [
      {
        x: 0,
        y: 0,
        length: 1,
        width: 0,
        spacing: 0,
        stitch_type: "run",
        underlayer: false,
        density: 0,
        jump: 0,
        color_index: 0,
        pull_compensation_mm: 0,
      },
      {
        x: 10,
        y: 10,
        length: 1,
        width: 0,
        spacing: 0,
        stitch_type: "run",
        underlayer: false,
        density: 0,
        jump: 0,
        color_index: 0,
        pull_compensation_mm: 0,
      },
    ],
  };
}

function payload(blocking: boolean): MotifPayload {
  return {
    motif: motif(),
    quality: {
      results: [],
      ok: !blocking,
      blocking,
      blocking_message: blocking ? "Cadre dépassé." : null,
      failed_count: blocking ? 1 : 0,
    },
    indicators: {
      total_points: 2,
      run_points: 2,
      satin_points: 0,
      fill_points: 0,
      zigzag_points: 0,
      jump_points: 0,
      trim_points: 0,
      underlay_points: 0,
      color_count: 1,
      color_changes: 0,
      real_stitch_count: 2,
      total_stitch_length_mm: 2,
      thread_mm: 2.8,
      estimated_time_s: 65,
      estimated_time_min: 1.08,
      width_mm: 10,
      height_mm: 10,
      density_per_cm2: 2,
      colors: [
        { color_index: 0, label: "Fil 1", stitch_count: 2, length_mm: 2, thread_mm: 2.8 },
      ],
    },
    warnings: [],
    assignment: [],
    machine: {
      id: "m",
      name: "Machine test",
      description: "",
      hoop_label: "cadre",
      max_width_mm: 100,
      max_height_mm: 100,
      max_stitch_mm: 6,
      max_trims: 10,
      long_jump_mm: 5,
      max_long_jumps: 10,
      formats: ["DST", "PES"],
      export_formats: ["dst", "pes"],
      notes: [],
    },
    fabric: {
      id: "f",
      name: "Tissu test",
      description: "",
      fill_spacing_mm: 0.4,
      fill_stitch_length_mm: 3,
      underlay: "edge",
      stabilizer: "Stabilisateur test",
      stabilizer_reason: "Raison test",
      needle: "75/11",
    },
  };
}

describe("zoom centré sur le curseur", () => {
  it("garde le point du motif sous le curseur", () => {
    const cursor = { x: 120, y: 80 };
    const before = screenToWorld({ scale: 2, offsetX: 10, offsetY: 5 }, cursor);
    const zoomed = zoomAt({ scale: 2, offsetX: 10, offsetY: 5 }, 2, cursor);
    const after = screenToWorld(zoomed, cursor);
    expect(after.x).toBeCloseTo(before.x, 9);
    expect(after.y).toBeCloseTo(before.y, 9);
    expect(zoomed.scale).toBeCloseTo(4, 9);
  });

  it("borne le zoom", () => {
    const zoomed = zoomAt({ scale: 1, offsetX: 0, offsetY: 0 }, 1000, { x: 0, y: 0 });
    expect(zoomed.scale).toBe(60);
  });
});

describe("pan et transformations", () => {
  it("aller-retour écran/monde", () => {
    const view = pan({ scale: 3, offsetX: 7, offsetY: -4 }, 12, 8);
    const point = { x: 5.5, y: -2 };
    const screen = worldToScreen(view, point);
    const world = screenToWorld(view, screen);
    expect(world.x).toBeCloseTo(point.x, 9);
    expect(world.y).toBeCloseTo(point.y, 9);
  });

  it("fitView centre le motif", () => {
    const view = fitView(motif(), 400, 400, 20);
    const screen = worldToScreen(view, { x: 5, y: 5 });
    expect(screen.x).toBeCloseTo(200, 6);
    expect(screen.y).toBeCloseTo(200, 6);
  });
});

describe("simulation", () => {
  it("borne les pas", () => {
    expect(nextIndex(0, 100, -10)).toBe(0);
    expect(nextIndex(95, 100, 10)).toBe(100);
    expect(clampIndex(Number.NaN, 100)).toBe(0);
  });

  it("avance selon la vitesse", () => {
    expect(advance(0, 1000, 100, 500)).toBe(50);
    expect(advance(990, 1000, 100, 500)).toBe(1000);
  });

  it("progression entre 0 et 1", () => {
    expect(progress(50, 100)).toBe(0.5);
    expect(progress(50, 0)).toBe(0);
  });
});

describe("cadre", () => {
  it("a toujours un cadre 120 × 120 par défaut", () => {
    expect(hoopFor(null)).toEqual(DEFAULT_HOOP);
    expect(hoopFor(null)).toMatchObject({ widthMm: 120, heightMm: 120 });
    expect(hoopFromMachine(null)).toBeNull();
  });

  it("suit le cadre du profil machine", () => {
    expect(hoopFor(payload(false))).toMatchObject({
      widthMm: 100,
      heightMm: 100,
      label: "cadre",
    });
  });
});

describe("export", () => {
  it("bloque sans motif ou avec alerte bloquante", () => {
    expect(canExport(null)).toBe(false);
    expect(canExport(payload(true))).toBe(false);
    expect(canExport(payload(false))).toBe(true);
    expect(exportDisabledReason(payload(true))).toBe("Cadre dépassé.");
    expect(exportDisabledReason(null)).toContain("Générez");
  });
});

describe("formats d'export", () => {
  it("suit le profil machine", () => {
    expect(availableFormats(null)).toEqual([]);
    expect(availableFormats(payload(false))).toEqual(["dst", "pes"]);
    const limited = payload(false);
    limited.machine.export_formats = ["dst"];
    expect(availableFormats(limited)).toEqual(["dst"]);
    const unknown = payload(false);
    unknown.machine.export_formats = ["jef"];
    expect(availableFormats(unknown)).toEqual(["dst"]);
  });
});

describe("résumé d'optimisation", () => {
  it("chiffre le gain avant/après", () => {
    const summary = optimizeSummary({
      before: { points: 739, jumps: 1, trims: 0, travel_mm: 30.7, thread_mm: 3090, estimated_time_s: 62 },
      after: { points: 713, jumps: 1, trims: 0, travel_mm: 12.4, thread_mm: 3050, estimated_time_s: 58 },
      merged_stitches: 26,
      removed_jumps: 0,
      removed_trims: 0,
      reordered_objects: 0,
      improved: true,
    });
    expect(summary).toContain("739 → 713 points");
    expect(summary).toContain("30,7 mm → 12,4 mm");
    expect(summary).toContain("1 → 1 saut");
  });

  it("signale un motif déjà optimal", () => {
    const summary = optimizeSummary({
      before: { points: 10, jumps: 0, trims: 0, travel_mm: 0, thread_mm: 10, estimated_time_s: 1 },
      after: { points: 10, jumps: 0, trims: 0, travel_mm: 0, thread_mm: 10, estimated_time_s: 1 },
      merged_stitches: 0,
      removed_jumps: 0,
      removed_trims: 0,
      reordered_objects: 0,
      improved: false,
    });
    expect(summary).toContain("déjà optimal");
  });
});

describe("fiche de production", () => {
  it("reprend les données de l'API", () => {
    const html = productionSheetHtml(payload(false));
    expect(html).toContain("Machine test");
    expect(html).toContain("Tissu test");
    expect(html).toContain("Stabilisateur test");
    expect(html).toContain("Fil 1");
    expect(html).toContain("2");
  });
});

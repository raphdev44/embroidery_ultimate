import { useEffect, useMemo, useRef, useState } from "react";

import {
  DEFAULT_HOOP,
  INITIAL_VIEW,
  MAX_SCALE,
  MIN_SCALE,
  STITCH_TYPE_COLORS,
  fabricPreviewColor,
  fabricWeavePitchMm,
  fitView,
  pan,
  quickFabricColor,
  scaleBucket,
  stitchColor,
  zoomAt,
  type HoopView,
  type PreviewMode,
  type ViewState,
} from "../state";
import type { Assignment, FabricProfile, Motif } from "../types";

const ACCENT = "#b3542f";
const ALERT = "#b9770e";
const ALERT_STROKE = "#8a5606";
const GRID_MM = 10;

/** Diamètre de fil de l'aperçu réaliste, en millimètres (constante v1). */
const THREAD_DIAMETER_MM = 0.38;
/** Opacité des points non encore joués pendant la simulation réaliste. */
const GHOST_ALPHA = 0.12;
/** Fondu de la grille et du repère centre en réaliste. */
const REALISTIC_GRID_ALPHA = 0.35;
const REALISTIC_CENTER_ALPHA = 0.6;
/** Délai de stabilisation après un zoom/pan avant de repasser en réaliste. */
const SETTLE_MS = 120;
/** Nombre maximal de rendus réalistes conservés hors écran. */
const THREAD_CACHE_MAX = 3;
const THREAD_CACHE_MAX_PX = 4096;

interface Rect {
  x: number;
  y: number;
  width: number;
  height: number;
}

interface HoopGeometry {
  opening: Rect;
  outer: Rect;
  body: number;
  center: { x: number; y: number };
}

interface Props {
  motif: Motif | null;
  /** Cadre machine sélectionné (dimensions réelles, proportions conservées). */
  hoop?: HoopView | null;
  highlight?: number[];
  /** Nombre de points dessinés (lecture simulée). */
  visibleCount?: number;
  /** Affectations de couleur renvoyées par l'API (mode réaliste). */
  assignment?: Assignment[];
  /** Tissu du payload : couleur et trame de l'aperçu. */
  fabric?: FabricProfile | null;
  /** Mode d'aperçu global (une seule source de vérité, portée par App). */
  previewMode: PreviewMode;
  onPreviewModeChange: (mode: PreviewMode) => void;
  /** Miniature : hauteur réduite et légende masquée. */
  compact?: boolean;
  ariaLabel: string;
}

function clamp(value: number, low: number, high: number): number {
  return Math.max(low, Math.min(high, value));
}

function motifBounds(motif: Motif | null): Rect | null {
  if (!motif || motif.stitches.length === 0) return null;
  let minX = Infinity;
  let minY = Infinity;
  let maxX = -Infinity;
  let maxY = -Infinity;
  for (const stitch of motif.stitches) {
    minX = Math.min(minX, stitch.x);
    minY = Math.min(minY, stitch.y);
    maxX = Math.max(maxX, stitch.x);
    maxY = Math.max(maxY, stitch.y);
  }
  if (!Number.isFinite(minX) || !Number.isFinite(minY)) return null;
  return {
    x: minX,
    y: minY,
    width: Math.max(maxX - minX, 0.5),
    height: Math.max(maxY - minY, 0.5),
  };
}

/**
 * Cadre à l'échelle réelle : l'ouverture mesure exactement la zone de broderie
 * du cercle Pfaff (360 × 350 mm = 36 × 35 carreaux de 1 cm). Le motif est
 * centré dans le cercle ; la grille, elle, est ancrée au centre du cercle.
 */
function hoopGeometry(motif: Motif | null, hoop: HoopView | null): HoopGeometry | null {
  if (!hoop || hoop.widthMm <= 0 || hoop.heightMm <= 0) return null;
  const bounds = motifBounds(motif);
  const center = bounds
    ? { x: bounds.x + bounds.width / 2, y: bounds.y + bounds.height / 2 }
    : { x: 0, y: 0 };
  const openingWidth = hoop.widthMm;
  const openingHeight = hoop.heightMm;
  const body = Math.max(4, Math.min(16, Math.min(openingWidth, openingHeight) * 0.045));
  return {
    opening: {
      x: center.x - openingWidth / 2,
      y: center.y - openingHeight / 2,
      width: openingWidth,
      height: openingHeight,
    },
    outer: {
      x: center.x - openingWidth / 2 - body,
      y: center.y - openingHeight / 2 - body,
      width: openingWidth + body * 2,
      height: openingHeight + body * 2,
    },
    body,
    center,
  };
}

function roundedRectPath(
  ctx: CanvasRenderingContext2D,
  rect: Rect,
  radius: number,
): void {
  const r = Math.max(0, Math.min(radius, rect.width / 2, rect.height / 2));
  ctx.beginPath();
  ctx.moveTo(rect.x + r, rect.y);
  ctx.lineTo(rect.x + rect.width - r, rect.y);
  ctx.quadraticCurveTo(rect.x + rect.width, rect.y, rect.x + rect.width, rect.y + r);
  ctx.lineTo(rect.x + rect.width, rect.y + rect.height - r);
  ctx.quadraticCurveTo(
    rect.x + rect.width,
    rect.y + rect.height,
    rect.x + rect.width - r,
    rect.y + rect.height,
  );
  ctx.lineTo(rect.x + r, rect.y + rect.height);
  ctx.quadraticCurveTo(rect.x, rect.y + rect.height, rect.x, rect.y + rect.height - r);
  ctx.lineTo(rect.x, rect.y + r);
  ctx.quadraticCurveTo(rect.x, rect.y, rect.x + r, rect.y);
  ctx.closePath();
}

function drawGrid(
  ctx: CanvasRenderingContext2D,
  geometry: HoopGeometry,
  scale: number,
  alpha: number,
): void {
  if (alpha <= 0.01) return;
  const { opening, center } = geometry;
  const right = opening.x + opening.width;
  const bottom = opening.y + opening.height;
  ctx.save();
  ctx.globalAlpha = alpha;
  roundedRectPath(ctx, opening, Math.min(opening.width, opening.height) * 0.09);
  ctx.clip();

  ctx.lineWidth = 0.75 / scale;
  const majorXs: number[] = [];
  const firstX = center.x + Math.ceil((opening.x - center.x) / GRID_MM) * GRID_MM;
  for (let x = firstX; x <= right + 0.001; x += GRID_MM) {
    if (Math.abs(x - center.x) < 0.001) continue;
    const major = Math.round((x - center.x) / GRID_MM) % 5 === 0;
    if (major) majorXs.push(x);
    ctx.strokeStyle = major ? "rgba(74,60,45,0.34)" : "rgba(74,60,45,0.17)";
    ctx.beginPath();
    ctx.moveTo(x, opening.y);
    ctx.lineTo(x, bottom);
    ctx.stroke();
  }

  // Graduations en centimètres sur la ligne haute (une tous les 5 cm).
  ctx.font = `500 ${8.5 / scale}px "Segoe UI", system-ui, sans-serif`;
  ctx.fillStyle = "rgba(74,60,45,0.62)";
  ctx.textAlign = "center";
  ctx.textBaseline = "top";
  for (const x of majorXs) {
    const cm = Math.round((x - center.x) / GRID_MM);
    if (cm === 0) continue;
    ctx.fillText(`${cm}`, x, opening.y + 5 / scale);
  }
  ctx.textAlign = "left";
  ctx.fillStyle = "rgba(74,60,45,0.45)";
  ctx.fillText("cm", opening.x + 5 / scale, opening.y + 5 / scale);
  const firstY = center.y + Math.ceil((opening.y - center.y) / GRID_MM) * GRID_MM;
  for (let y = firstY; y <= bottom + 0.001; y += GRID_MM) {
    if (Math.abs(y - center.y) < 0.001) continue;
    const major = Math.round((y - center.y) / GRID_MM) % 5 === 0;
    ctx.strokeStyle = major ? "rgba(74,60,45,0.32)" : "rgba(74,60,45,0.16)";
    ctx.beginPath();
    ctx.moveTo(opening.x, y);
    ctx.lineTo(right, y);
    ctx.stroke();
  }

  // Axes du centre, discrets mais lisibles sur le tissu.
  ctx.setLineDash([4 / scale, 3 / scale]);
  ctx.lineWidth = 1 / scale;
  ctx.strokeStyle = "rgba(179, 84, 47, 0.42)";
  ctx.beginPath();
  ctx.moveTo(center.x, opening.y);
  ctx.lineTo(center.x, bottom);
  ctx.moveTo(opening.x, center.y);
  ctx.lineTo(right, center.y);
  ctx.stroke();
  ctx.setLineDash([]);
  ctx.restore();
}

/**
 * Trame tissée procédurale, ancrée dans le repère millimétrique du cadre.
 * Le pas vient du preset ; l'alpha s'annule sous ~1,5 px/mm pour éviter le
 * moiré d'un motif plus fin que le pixel.
 */
function drawWeave(
  ctx: CanvasRenderingContext2D,
  geometry: HoopGeometry,
  pitchMm: number,
  scale: number,
): void {
  const spacingPx = pitchMm * scale;
  if (!(spacingPx >= 1)) return;
  const alpha = Math.min(0.34, Math.max(0, ((scale - 1.5) / 1.5) * 0.34));
  if (alpha <= 0.01) return;

  const { opening } = geometry;
  // Borne le nombre de traits : un grand cadre à fort zoom resterait lisible
  // avec un pas élargi plutôt qu'avec des milliers de lignes.
  let pitch = pitchMm;
  const columns = opening.width / pitch;
  const rows = opening.height / pitch;
  const limit = 900;
  if (columns > limit) pitch = opening.width / limit;
  if (rows > limit && opening.height / pitch > limit) pitch = opening.height / limit;

  const right = opening.x + opening.width;
  const bottom = opening.y + opening.height;
  ctx.save();
  roundedRectPath(ctx, opening, Math.min(opening.width, opening.height) * 0.09);
  ctx.clip();
  const threads = new Path2D();
  for (let x = opening.x; x <= right + 0.001; x += pitch) {
    threads.moveTo(x, opening.y);
    threads.lineTo(x, bottom);
  }
  for (let y = opening.y; y <= bottom + 0.001; y += pitch) {
    threads.moveTo(opening.x, y);
    threads.lineTo(right, y);
  }

  // Sillon sombre entre les fils, puis arête éclairée : la trame lit comme du
  // tissu relief au lieu de simples lignes à plat.
  ctx.globalAlpha = alpha;
  ctx.lineWidth = 0.62 / scale;
  ctx.strokeStyle = "rgba(48, 38, 27, 0.5)";
  ctx.stroke(threads);
  ctx.save();
  ctx.translate(-0.42 / scale, -0.42 / scale);
  ctx.globalAlpha = alpha * 0.55;
  ctx.lineWidth = 0.3 / scale;
  ctx.strokeStyle = "rgba(255, 252, 244, 0.28)";
  ctx.stroke(threads);
  ctx.restore();
  ctx.restore();
}

let grainCanvas: HTMLCanvasElement | null = null;

/** Grain de tissu déterministe (bruit fin), mis en cache une fois. */
function grainTile(): HTMLCanvasElement {
  if (grainCanvas) return grainCanvas;
  const tile = document.createElement("canvas");
  tile.width = 96;
  tile.height = 96;
  const ctx = tile.getContext("2d");
  if (ctx) {
    let seed = 0x9e3779b9;
    const random = () => {
      seed = (seed * 1664525 + 1013904223) >>> 0;
      return seed / 0x100000000;
    };
    for (let i = 0; i < 3600; i += 1) {
      const x = Math.floor(random() * 96);
      const y = Math.floor(random() * 96);
      const light = random() > 0.5;
      ctx.fillStyle = light
        ? `rgba(255, 252, 245, ${0.04 + random() * 0.1})`
        : `rgba(40, 31, 22, ${0.03 + random() * 0.09})`;
      ctx.fillRect(x, y, 1, 1);
    }
  }
  grainCanvas = tile;
  return tile;
}

/** Grain textile par-dessus la trame, à l'échelle du millimètre. */
function drawGrain(
  ctx: CanvasRenderingContext2D,
  opening: Rect,
  scale: number,
): void {
  if (scale < 2.5) return;
  const pattern = ctx.createPattern(grainTile(), "repeat");
  if (!pattern) return;
  pattern.setTransform(new DOMMatrix([0.055, 0, 0, 0.055, 0, 0]));
  ctx.save();
  roundedRectPath(ctx, opening, Math.min(opening.width, opening.height) * 0.09);
  ctx.clip();
  ctx.globalAlpha = 0.55;
  ctx.fillStyle = pattern;
  ctx.fill();
  ctx.restore();
}

function drawHoop(
  ctx: CanvasRenderingContext2D,
  geometry: HoopGeometry,
  fabricColor: string,
  weavePitchMm: number,
  gridVisible: boolean,
  scale: number,
): void {
  const { opening, outer, body } = geometry;
  const radius = Math.min(outer.width, outer.height) * 0.075 + body * 0.45;

  // Ombre portée du cercle.
  ctx.save();
  ctx.shadowColor = "rgba(61, 43, 26, 0.32)";
  ctx.shadowBlur = 18 / scale;
  ctx.shadowOffsetY = 5 / scale;
  roundedRectPath(ctx, outer, radius);
  ctx.fillStyle = "#d8d0c2";
  ctx.fill();
  ctx.restore();

  // Corps plastique du cercle.
  const bodyGradient = ctx.createLinearGradient(outer.x, outer.y, outer.x, outer.y + outer.height);
  bodyGradient.addColorStop(0, "#fcfbf8");
  bodyGradient.addColorStop(0.42, "#ece6da");
  bodyGradient.addColorStop(0.78, "#d9d1c3");
  bodyGradient.addColorStop(1, "#c7beb0");
  roundedRectPath(ctx, outer, radius);
  ctx.fillStyle = bodyGradient;
  ctx.fill();

  // Rainure lumineuse sur le dessus du corps.
  ctx.save();
  ctx.globalAlpha = 0.55;
  roundedRectPath(
    ctx,
    {
      x: outer.x + body * 0.22,
      y: outer.y + body * 0.18,
      width: outer.width - body * 0.44,
      height: outer.height - body * 0.36,
    },
    radius * 0.85,
  );
  ctx.strokeStyle = "rgba(255, 255, 255, 0.9)";
  ctx.lineWidth = Math.max(0.6, body * 0.11);
  ctx.stroke();
  ctx.restore();

  // Tissu tendu dans l'ouverture.
  roundedRectPath(ctx, opening, Math.min(opening.width, opening.height) * 0.09);
  ctx.fillStyle = fabricColor;
  ctx.fill();
  if (weavePitchMm > 0) drawWeave(ctx, geometry, weavePitchMm, scale);
  drawGrain(ctx, opening, scale);

  // Le dégradé d'ombre reprend le tracé de l'ouverture (la trame l'a remplacé).
  roundedRectPath(ctx, opening, Math.min(opening.width, opening.height) * 0.09);
  const fabricShade = ctx.createLinearGradient(
    opening.x,
    opening.y,
    opening.x,
    opening.y + opening.height,
  );
  fabricShade.addColorStop(0, "rgba(255, 255, 255, 0.34)");
  fabricShade.addColorStop(0.45, "rgba(255, 255, 255, 0.04)");
  fabricShade.addColorStop(1, "rgba(74, 54, 36, 0.1)");
  ctx.fillStyle = fabricShade;
  ctx.fill();

  // La grille s'efface en réaliste pour laisser lire la matière.
  drawGrid(ctx, geometry, scale, gridVisible ? (weavePitchMm > 0 ? REALISTIC_GRID_ALPHA : 1) : 0);

  // Lèvre intérieure du cercle, par-dessus le tissu.
  roundedRectPath(ctx, opening, Math.min(opening.width, opening.height) * 0.09);
  ctx.strokeStyle = "rgba(255, 255, 255, 0.88)";
  ctx.lineWidth = 2.2 / scale;
  ctx.stroke();
  ctx.strokeStyle = "rgba(90, 78, 62, 0.34)";
  ctx.lineWidth = 0.9 / scale;
  ctx.stroke();
}

function drawHoopTrim(
  ctx: CanvasRenderingContext2D,
  geometry: HoopGeometry,
  scale: number,
): void {
  const { outer, body, center } = geometry;

  roundedRectPath(ctx, outer, Math.min(outer.width, outer.height) * 0.075 + body * 0.45);
  ctx.strokeStyle = "rgba(112, 99, 82, 0.42)";
  ctx.lineWidth = 1.1 / scale;
  ctx.stroke();

  // Bride métallique vissée, en haut du cercle.
  const clampWidth = Math.min(outer.width * 0.3, body * 4.6);
  const clampHeight = body * 1.5;
  const clamp: Rect = {
    x: center.x - clampWidth / 2,
    y: outer.y - body * 0.35,
    width: clampWidth,
    height: clampHeight,
  };
  roundedRectPath(ctx, clamp, body * 0.5);
  const metal = ctx.createLinearGradient(clamp.x, clamp.y, clamp.x, clamp.y + clamp.height);
  metal.addColorStop(0, "#fdfcf9");
  metal.addColorStop(0.35, "#d8d3c9");
  metal.addColorStop(0.65, "#aaa297");
  metal.addColorStop(1, "#e7e1d6");
  ctx.fillStyle = metal;
  ctx.fill();
  ctx.strokeStyle = "rgba(92, 82, 68, 0.55)";
  ctx.lineWidth = 0.9 / scale;
  ctx.stroke();

  const screw = {
    x: center.x,
    y: clamp.y + clamp.height * 0.52,
    r: body * 0.46,
  };
  const screwGradient = ctx.createRadialGradient(
    screw.x - screw.r * 0.3,
    screw.y - screw.r * 0.35,
    screw.r * 0.1,
    screw.x,
    screw.y,
    screw.r,
  );
  screwGradient.addColorStop(0, "#ffffff");
  screwGradient.addColorStop(0.6, "#c9c3b8");
  screwGradient.addColorStop(1, "#8e877b");
  ctx.beginPath();
  ctx.arc(screw.x, screw.y, screw.r, 0, Math.PI * 2);
  ctx.fillStyle = screwGradient;
  ctx.fill();
  ctx.strokeStyle = "rgba(82, 73, 61, 0.6)";
  ctx.lineWidth = 0.8 / scale;
  ctx.stroke();
  ctx.strokeStyle = "rgba(74, 67, 57, 0.7)";
  ctx.lineWidth = Math.max(0.5, screw.r * 0.16);
  ctx.beginPath();
  ctx.moveTo(screw.x - screw.r * 0.55, screw.y);
  ctx.lineTo(screw.x + screw.r * 0.55, screw.y);
  ctx.moveTo(screw.x, screw.y - screw.r * 0.55);
  ctx.lineTo(screw.x, screw.y + screw.r * 0.55);
  ctx.stroke();

  // Marquage du fabricant sur la partie basse du cercle.
  ctx.save();
  ctx.textAlign = "center";
  ctx.textBaseline = "middle";
  ctx.fillStyle = "rgba(94, 83, 68, 0.78)";
  ctx.font = `700 ${Math.max(9 / scale, body * 0.44)}px "Segoe UI", system-ui, sans-serif`;
  ctx.fillText("PFAFF", center.x, outer.y + outer.height - body * 0.52);
  ctx.restore();
}

function drawCenterMarker(
  ctx: CanvasRenderingContext2D,
  center: { x: number; y: number },
  scale: number,
  alpha = 1,
): void {
  const ring = 7 / scale;
  ctx.save();
  ctx.globalAlpha = alpha;
  ctx.strokeStyle = "rgba(255, 255, 255, 0.92)";
  ctx.lineWidth = 3.4 / scale;
  ctx.beginPath();
  ctx.arc(center.x, center.y, ring, 0, Math.PI * 2);
  ctx.stroke();

  ctx.strokeStyle = ACCENT;
  ctx.lineWidth = 1.5 / scale;
  ctx.beginPath();
  ctx.arc(center.x, center.y, ring, 0, Math.PI * 2);
  ctx.stroke();
  ctx.fillStyle = ACCENT;
  ctx.beginPath();
  ctx.arc(center.x, center.y, 2 / scale, 0, Math.PI * 2);
  ctx.fill();

  const arm = 12 / scale;
  const gap = 4 / scale;
  ctx.lineWidth = 1 / scale;
  ctx.beginPath();
  ctx.moveTo(center.x - arm, center.y);
  ctx.lineTo(center.x - gap, center.y);
  ctx.moveTo(center.x + gap, center.y);
  ctx.lineTo(center.x + arm, center.y);
  ctx.moveTo(center.x, center.y - arm);
  ctx.lineTo(center.x, center.y - gap);
  ctx.moveTo(center.x, center.y + gap);
  ctx.lineTo(center.x, center.y + arm);
  ctx.stroke();

  // Étiquette constante à l'écran, même en zoom.
  const fontSize = 9.5 / scale;
  ctx.font = `600 ${fontSize}px "Segoe UI", system-ui, sans-serif`;
  const label = "Centre";
  const padding = 5 / scale;
  const textWidth = ctx.measureText(label).width;
  const badge: Rect = {
    x: center.x + 11 / scale,
    y: center.y + 7 / scale,
    width: textWidth + padding * 2,
    height: 13 / scale,
  };
  roundedRectPath(ctx, badge, 4 / scale);
  ctx.fillStyle = "rgba(255, 253, 248, 0.9)";
  ctx.fill();
  ctx.strokeStyle = "rgba(179, 84, 47, 0.35)";
  ctx.lineWidth = 0.8 / scale;
  ctx.stroke();
  ctx.fillStyle = ACCENT;
  ctx.textAlign = "left";
  ctx.textBaseline = "middle";
  ctx.fillText(label, badge.x + padding, badge.y + badge.height / 2);
  ctx.restore();
}

/**
 * Mode rapide : mêmes géométrie et ordre de piquage, mais un seul `stroke()`
 * par style effectif (type + état de sous-couche), trims matérialisés.
 */
function drawQuickStitches(
  ctx: CanvasRenderingContext2D,
  motif: Motif,
  limit: number,
  scale: number,
): void {
  ctx.save();
  ctx.lineCap = "round";
  ctx.lineJoin = "round";
  ctx.lineWidth = clamp(1.1, 1, 2.5) / scale;

  const solid = new Map<string, Path2D>();
  const jumps = new Path2D();
  const trims = new Path2D();
  let trimCount = 0;

  for (let i = 1; i < limit; i += 1) {
    const previous = motif.stitches[i - 1];
    const current = motif.stitches[i];
    if (current.stitch_type === "trim") {
      const r = 3 / scale;
      trims.moveTo(current.x, current.y - r);
      trims.lineTo(current.x + r, current.y);
      trims.lineTo(current.x, current.y + r);
      trims.lineTo(current.x - r, current.y);
      trims.closePath();
      trimCount += 1;
      continue;
    }
    if (current.stitch_type === "jump") {
      jumps.moveTo(previous.x, previous.y);
      jumps.lineTo(current.x, current.y);
      continue;
    }
    const color = stitchColor(current, [], "quick");
    let path = solid.get(color);
    if (!path) {
      path = new Path2D();
      solid.set(color, path);
    }
    path.moveTo(previous.x, previous.y);
    path.lineTo(current.x, current.y);
  }

  ctx.setLineDash([]);
  for (const [color, path] of solid) {
    ctx.strokeStyle = color;
    ctx.stroke(path);
  }
  ctx.setLineDash([1.6 / scale, 1.6 / scale]);
  ctx.strokeStyle = STITCH_TYPE_COLORS.jump;
  ctx.stroke(jumps);
  ctx.setLineDash([]);

  if (trimCount > 0) {
    ctx.fillStyle = ALERT;
    ctx.fill(trims);
    ctx.strokeStyle = ALERT_STROKE;
    ctx.lineWidth = 0.6 / scale;
    ctx.stroke(trims);
  }
  ctx.restore();
}

interface ThreadBucket {
  path: Path2D;
  fibers: Path2D;
  color: string;
  tone: number;
  gloss: number;
}

interface ThreadLayer {
  buckets: ThreadBucket[];
}

/** Variations de teinte d'un même fil : trois tons discrets, stables par point. */
const THREAD_TONES = [0.93, 0.985, 1.04];
/** Lumière de l'atelier : haut-gauche, légèrement frontale. */
const LIGHT_X = -0.55;
const LIGHT_Y = -0.83;

function hashUnit(value: number): number {
  const raw = Math.sin(value * 12.9898 + 78.233) * 43758.5453;
  return raw - Math.floor(raw);
}

function rgbChannels(color: string): [number, number, number] | null {
  const match = /^#([0-9a-f]{3}|[0-9a-f]{6})$/i.exec(color.trim());
  if (!match) return null;
  const hex =
    match[1].length === 3
      ? match[1]
          .split("")
          .map((part) => part + part)
          .join("")
      : match[1];
  return [
    Number.parseInt(hex.slice(0, 2), 16),
    Number.parseInt(hex.slice(2, 4), 16),
    Number.parseInt(hex.slice(4, 6), 16),
  ];
}

/** Multiplie la luminosité d'un fil (ombres et cœurs de mèche). */
function shadeColor(color: string, factor: number): string {
  const channels = rgbChannels(color);
  if (!channels) return color;
  const hex = (value: number) =>
    Math.max(0, Math.min(255, Math.round(value))).toString(16).padStart(2, "0");
  return `#${hex(channels[0] * factor)}${hex(channels[1] * factor)}${hex(channels[2] * factor)}`;
}

/** Mélange un fil vers le blanc (brillance des fibres). */
function whitenColor(color: string, amount: number): string {
  const channels = rgbChannels(color);
  if (!channels) return color;
  const ratio = Math.max(0, Math.min(1, amount));
  const hex = (value: number) => Math.round(value).toString(16).padStart(2, "0");
  return `#${hex(channels[0] + (255 - channels[0]) * ratio)}${hex(
    channels[1] + (255 - channels[1]) * ratio,
  )}${hex(channels[2] + (255 - channels[2]) * ratio)}`;
}

/** Léger adoucissement de la teinte : un fil réel n'est jamais un aplat pur. */
function softenThreadColor(color: string): string {
  const channels = rgbChannels(color);
  if (!channels) return color;
  const [r, g, b] = channels;
  const luminance = 0.299 * r + 0.587 * g + 0.114 * b;
  const mix = (value: number) => Math.round(value + (luminance - value) * 0.06);
  const hex = (value: number) => value.toString(16).padStart(2, "0");
  return `#${hex(mix(r))}${hex(mix(g))}${hex(mix(b))}`;
}

/**
 * Segments du mode réaliste, groupés par couleur, ton et brillance. Chaque
 * segment est ensuite rendu en plusieurs passes (ombre, bord, cœur, reflet,
 * fibres) pour donner l'épaisseur et le lustre d'un fil de soie ou de coton.
 */
function buildThreadPaths(
  motif: Motif,
  assignment: Assignment[],
  from: number,
  to: number,
  detailScale = 0,
): ThreadLayer {
  const buckets = new Map<string, ThreadBucket>();
  const colors = new Map<number, string>();

  for (let i = Math.max(1, from); i < to; i += 1) {
    const previous = motif.stitches[i - 1];
    const current = motif.stitches[i];
    if (current.stitch_type === "jump" || current.stitch_type === "trim") continue;
    if (previous.stitch_type === "jump" || previous.stitch_type === "trim") continue;

    let color = colors.get(current.color_index);
    if (color === undefined) {
      color = softenThreadColor(stitchColor(current, assignment, "realistic"));
      colors.set(current.color_index, color);
    }

    const dx = current.x - previous.x;
    const dy = current.y - previous.y;
    const length = Math.hypot(dx, dy);
    if (length < 1e-6) continue;
    const nx = -dy / length;
    const ny = dx / length;
    const gloss = Math.abs(nx * LIGHT_X + ny * LIGHT_Y) > 0.55 ? 1 : 0;
    // Tons par petits groupes de points : une variation lente le long de la
    // colonne (lustre de soie) plutôt qu'un bruit point par point.
    const tone = Math.floor(hashUnit(Math.floor(i / 7) * 0.731 + 3.1) * THREAD_TONES.length);
    const key = `${color}|${tone}|${gloss}`;
    let bucket = buckets.get(key);
    if (!bucket) {
      bucket = { path: new Path2D(), fibers: new Path2D(), color, tone, gloss };
      buckets.set(key, bucket);
    }
    bucket.path.moveTo(previous.x, previous.y);
    bucket.path.lineTo(current.x, current.y);

    // Zoom rapproché : fines stries obliques qui lisent comme la torsion du
    // fil. Inutile (et invisible) quand le fil fait moins de ~2 px.
    if (detailScale >= 7 && length > 0.15) {
      const steps = Math.min(28, Math.max(1, Math.floor(length / 0.5)));
      const ux = dx / length;
      const uy = dy / length;
      let tx = ux * 0.86 + nx * 0.5;
      let ty = uy * 0.86 + ny * 0.5;
      const tn = Math.hypot(tx, ty) || 1;
      tx /= tn;
      ty /= tn;
      const half = 0.13;
      for (let step = 0; step < steps; step += 1) {
        const t = (step + 0.5) / steps;
        const px = previous.x + dx * t;
        const py = previous.y + dy * t;
        bucket.fibers.moveTo(px - tx * half, py - ty * half);
        bucket.fibers.lineTo(px + tx * half, py + ty * half);
      }
    }
  }

  return { buckets: [...buckets.values()] };
}

/**
 * Rendu filamentaire : passes ordonnées du fond vers la lumière. Les largeurs
 * et décalages sont exprimés en millimètres pour rester stables au zoom.
 */
function paintThreads(
  ctx: CanvasRenderingContext2D,
  layer: ThreadLayer,
  scale: number,
): void {
  if (layer.buckets.length === 0) return;
  const widthMm = Math.max(THREAD_DIAMETER_MM, Math.min(1.2, 0.85 / scale));
  const threadPx = widthMm * scale;
  const outerAlpha = ctx.globalAlpha;

  ctx.save();
  ctx.lineCap = "round";
  ctx.lineJoin = "round";

  const pass = (
    widthFactor: number,
    alpha: number,
    style: (bucket: ThreadBucket) => string,
    offsetX = 0,
    offsetY = 0,
    pathOf: (bucket: ThreadBucket) => Path2D = (bucket) => bucket.path,
    alphaOf: (bucket: ThreadBucket) => number = () => 1,
  ) => {
    ctx.save();
    ctx.translate(offsetX / scale, offsetY / scale);
    for (const bucket of layer.buckets) {
      ctx.globalAlpha = Math.min(1, outerAlpha * alpha * alphaOf(bucket));
      ctx.lineWidth = widthMm * widthFactor;
      ctx.strokeStyle = style(bucket);
      ctx.stroke(pathOf(bucket));
    }
    ctx.restore();
  };

  // Ombre ambiante large, puis contact immédiat : la broderie se détache du
  // tissu au lieu de flotter dessus.
  pass(2.5, 0.055, () => "#2c1f15", 1.6, 2.2);
  pass(1.3, 0.24, () => "#241a12", 0.7, 0.95);

  // Halo pelucheux : le fil n'a pas de contour net, ses fibres diffusent.
  pass(1.55, 0.1, (bucket) => shadeColor(bucket.color, 0.96));

  // Bord sombre du fil, cœur teinté, puis reflet orienté.
  pass(1, 0.95, (bucket) => shadeColor(bucket.color, 0.62 + bucket.tone * 0.02));
  pass(0.8, 1, (bucket) => shadeColor(bucket.color, THREAD_TONES[bucket.tone]));
  pass(
    0.3,
    0.3,
    (bucket) => whitenColor(bucket.color, 0.58),
    -0.18,
    -0.22,
    (bucket) => bucket.path,
    (bucket) => (bucket.gloss ? 1 : 0.45),
  );

  if (threadPx >= 1.5) {
    // Deux veinures opposées : lumière sur le dessus, ombre sous la mèche.
    pass(
      0.11,
      0.34,
      (bucket) => whitenColor(bucket.color, 0.36),
      -0.25,
      -0.1,
    );
    pass(0.09, 0.2, (bucket) => shadeColor(bucket.color, 0.62), 0.24, 0.12);
  }
  if (threadPx >= 2) {
    pass(
      0.07,
      0.2,
      (bucket) => whitenColor(bucket.color, 0.5),
      0,
      0,
      (bucket) => bucket.fibers,
    );
  }

  ctx.restore();
}

/** Saut traversé par l'index courant : seul saut visible pendant la lecture. */
function drawCrossedJump(
  ctx: CanvasRenderingContext2D,
  motif: Motif,
  limit: number,
  assignment: Assignment[],
  scale: number,
): void {
  const start = Math.max(1, limit - 200);
  for (let i = limit - 1; i >= start; i -= 1) {
    const current = motif.stitches[i];
    if (current.stitch_type !== "jump") continue;
    const previous = motif.stitches[i - 1];
    const next = motif.stitches[i + 1];
    ctx.save();
    ctx.globalAlpha = 0.4;
    ctx.setLineDash([1.6 / scale, 1.6 / scale]);
    ctx.lineWidth = Math.max(THREAD_DIAMETER_MM * 0.6, 0.7 / scale);
    ctx.strokeStyle = next ? stitchColor(next, assignment, "realistic") : STITCH_TYPE_COLORS.jump;
    ctx.beginPath();
    ctx.moveTo(previous.x, previous.y);
    ctx.lineTo(current.x, current.y);
    ctx.stroke();
    ctx.restore();
    return;
  }
}

function drawCurrentPoint(
  ctx: CanvasRenderingContext2D,
  point: { x: number; y: number },
  scale: number,
): void {
  ctx.save();
  ctx.beginPath();
  ctx.arc(point.x, point.y, 4.2 / scale, 0, Math.PI * 2);
  ctx.strokeStyle = "rgba(255, 255, 255, 0.95)";
  ctx.lineWidth = 3 / scale;
  ctx.stroke();
  ctx.strokeStyle = ACCENT;
  ctx.lineWidth = 1.4 / scale;
  ctx.stroke();
  ctx.restore();
}

// ---------------------------------------------------------------------------
// Cache hors écran du rendu réaliste au repos (clé : motif, tissu, échelle, DPR)
// ---------------------------------------------------------------------------

interface ThreadCacheEntry {
  key: string;
  canvas: HTMLCanvasElement;
  originX: number;
  originY: number;
  widthMm: number;
  heightMm: number;
}

const threadCache: ThreadCacheEntry[] = [];
const motifIdentities = new WeakMap<Motif, number>();
let motifIdentitySeq = 0;

function motifIdentity(motif: Motif): number {
  const known = motifIdentities.get(motif);
  if (known !== undefined) return known;
  motifIdentitySeq += 1;
  motifIdentities.set(motif, motifIdentitySeq);
  return motifIdentitySeq;
}

/**
 * Rend (ou relit) la couche de fils réaliste au repos. Le rendu est ancré sur
 * le cadre en coordonnées millimétriques, puis simplement redimensionné à
 * l'échelle courante : un pan ne réinvalide donc pas l'entrée.
 */
function threadLayer(
  motif: Motif,
  geometry: HoopGeometry,
  assignment: Assignment[],
  fabricId: string,
  bucket: number,
  dpr: number,
): HTMLCanvasElement | null {
  const key = `thread-v2|${motifIdentity(motif)}|${fabricId}|${
    assignment.length
  }|${bucket.toFixed(4)}|${dpr.toFixed(2)}`;
  const index = threadCache.findIndex(
    (entry) =>
      entry.key === key &&
      Math.abs(entry.originX - geometry.outer.x) < 1e-6 &&
      Math.abs(entry.originY - geometry.outer.y) < 1e-6 &&
      Math.abs(entry.widthMm - geometry.outer.width) < 1e-6,
  );
  if (index >= 0) {
    const [entry] = threadCache.splice(index, 1);
    threadCache.unshift(entry);
    return entry.canvas;
  }

  const widthMm = geometry.outer.width;
  const heightMm = geometry.outer.height;
  let renderBucket = bucket;
  let pixelWidth = Math.round(widthMm * renderBucket * dpr);
  let pixelHeight = Math.round(heightMm * renderBucket * dpr);
  if (pixelWidth > THREAD_CACHE_MAX_PX || pixelHeight > THREAD_CACHE_MAX_PX) {
    const factor = THREAD_CACHE_MAX_PX / Math.max(pixelWidth, pixelHeight);
    renderBucket *= factor;
    pixelWidth = Math.round(widthMm * renderBucket * dpr);
    pixelHeight = Math.round(heightMm * renderBucket * dpr);
  }

  const offscreen = document.createElement("canvas");
  offscreen.width = Math.max(1, pixelWidth);
  offscreen.height = Math.max(1, pixelHeight);
  const ctx = offscreen.getContext("2d");
  if (!ctx) return null;
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  ctx.scale(renderBucket, renderBucket);
  ctx.translate(-geometry.outer.x, -geometry.outer.y);
  paintThreads(
    ctx,
    buildThreadPaths(motif, assignment, 1, motif.stitches.length, renderBucket),
    renderBucket,
  );

  threadCache.unshift({
    key,
    canvas: offscreen,
    originX: geometry.outer.x,
    originY: geometry.outer.y,
    widthMm,
    heightMm,
  });
  if (threadCache.length > THREAD_CACHE_MAX) threadCache.length = THREAD_CACHE_MAX;
  return offscreen;
}

const MODE_OPTIONS: { id: PreviewMode; label: string; aria: string }[] = [
  { id: "quick", label: "Rapide", aria: "Aperçu rapide" },
  { id: "realistic", label: "Réaliste", aria: "Aperçu réaliste" },
];

export default function PatternCanvas({
  motif,
  hoop: hoopProp = null,
  highlight = [],
  visibleCount,
  assignment = [],
  fabric = null,
  previewMode,
  onPreviewModeChange,
  compact = false,
  ariaLabel,
}: Props) {
  const hoop = hoopProp ?? DEFAULT_HOOP;
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const [view, setView] = useState<ViewState>(INITIAL_VIEW);
  const [size, setSize] = useState({ width: 0, height: 0 });
  const [gridVisible, setGridVisible] = useState(true);
  // Pendant un zoom/pan, on dessine en rapide ; le réaliste revient stabilisé.
  const [settled, setSettled] = useState(true);
  const settleTimer = useRef<number | null>(null);
  const dragRef = useRef<{ x: number; y: number; view: ViewState } | null>(null);

  const markInteracting = () => {
    setSettled(false);
    if (settleTimer.current !== null) window.clearTimeout(settleTimer.current);
    settleTimer.current = window.setTimeout(() => {
      settleTimer.current = null;
      setSettled(true);
    }, SETTLE_MS);
  };

  useEffect(() => {
    return () => {
      if (settleTimer.current !== null) window.clearTimeout(settleTimer.current);
    };
  }, []);

  // Taille réelle (pixels CSS) suivie par ResizeObserver.
  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const observer = new ResizeObserver(() => {
      const rect = canvas.getBoundingClientRect();
      setSize({ width: rect.width, height: rect.height });
    });
    observer.observe(canvas);
    const rect = canvas.getBoundingClientRect();
    setSize({ width: rect.width, height: rect.height });
    return () => observer.disconnect();
  }, []);

  // Cadrage automatique : le cadre entier (et non le seul motif) entre dans la vue.
  const hoopWidth = hoop.widthMm;
  const hoopHeight = hoop.heightMm;
  useEffect(() => {
    if (size.width === 0 || size.height === 0) return;
    const geometry = hoopGeometry(motif, hoop);
    if (!geometry) {
      if (motif) setView(fitView(motif, size.width, size.height));
      return;
    }
    const padding = 28;
    const scale = Math.max(
      MIN_SCALE,
      Math.min(
        MAX_SCALE,
        Math.min(
          (size.width - padding * 2) / geometry.outer.width,
          (size.height - padding * 2) / geometry.outer.height,
        ),
      ),
    );
    setView({
      scale,
      offsetX: size.width / 2 - (geometry.outer.x + geometry.outer.width / 2) * scale,
      offsetY: size.height / 2 - (geometry.outer.y + geometry.outer.height / 2) * scale,
    });
    // Le cadrage suit la géométrie du motif et les dimensions du cadre, pas
    // l'identité de l'objet `hoop` recréé à chaque rendu.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [motif, hoopWidth, hoopHeight, size.width, size.height]);

  // Zoom molette centré sur le curseur (écouteur natif non passif).
  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const onWheel = (event: WheelEvent) => {
      event.preventDefault();
      const rect = canvas.getBoundingClientRect();
      const factor = Math.exp(-event.deltaY * 0.0015);
      markInteracting();
      setView((current) =>
        zoomAt(current, factor, { x: event.clientX - rect.left, y: event.clientY - rect.top }),
      );
    };
    canvas.addEventListener("wheel", onWheel, { passive: false });
    return () => canvas.removeEventListener("wheel", onWheel);
  }, []);

  const effectiveMode: PreviewMode =
    previewMode === "realistic" && !settled ? "quick" : previewMode;

  // Légende des fils réellement affectés (mode réaliste).
  const threadLegend = useMemo(() => {
    const seen = new Map<number, string>();
    for (const entry of assignment) {
      if (!entry.color || seen.has(entry.color_index)) continue;
      seen.set(entry.color_index, entry.color);
    }
    return [...seen.entries()]
      .sort((a, b) => a[0] - b[0])
      .map(([index, color]) => ({ index, color }));
  }, [assignment]);

  // Dessin.
  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    const width = Math.max(1, Math.round(size.width));
    const height = Math.max(1, Math.round(size.height));
    canvas.width = Math.round(width * dpr);
    canvas.height = Math.round(height * dpr);
    const ctx = canvas.getContext("2d");
    if (!ctx) return;

    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    const backdrop = ctx.createLinearGradient(0, 0, 0, height);
    backdrop.addColorStop(0, "#f8f4ed");
    backdrop.addColorStop(1, "#eee7dc");
    ctx.fillStyle = backdrop;
    ctx.fillRect(0, 0, width, height);

    const geometry = hoopGeometry(motif, hoop);
    const realistic = effectiveMode === "realistic";
    const fabricColor = realistic ? fabricPreviewColor(fabric) : quickFabricColor(fabric);
    const weavePitchMm = realistic ? fabricWeavePitchMm(fabric) : 0;

    if (!motif || motif.stitches.length === 0) {
      if (geometry) {
        ctx.save();
        ctx.translate(view.offsetX, view.offsetY);
        ctx.scale(view.scale, view.scale);
        drawHoop(ctx, geometry, fabricColor, weavePitchMm, gridVisible, view.scale);
        if (gridVisible) {
          drawCenterMarker(
            ctx,
            geometry.center,
            view.scale,
            realistic ? REALISTIC_CENTER_ALPHA : 1,
          );
        }
        drawHoopTrim(ctx, geometry, view.scale);
        ctx.restore();
      }
      return;
    }

    const total = motif.stitches.length;
    const limit = clamp(visibleCount ?? total, 0, total);
    const atRest = limit >= total;

    ctx.save();
    ctx.translate(view.offsetX, view.offsetY);
    ctx.scale(view.scale, view.scale);

    if (geometry) {
      drawHoop(ctx, geometry, fabricColor, weavePitchMm, gridVisible, view.scale);
    }

    if (realistic) {
      // Les points futurs restent en fantôme pendant la lecture.
      if (!atRest) {
        const ghost = buildThreadPaths(motif, assignment, limit, total, view.scale);
        ctx.save();
        ctx.globalAlpha = GHOST_ALPHA;
        paintThreads(ctx, ghost, view.scale);
        ctx.restore();
        drawCrossedJump(ctx, motif, limit, assignment, view.scale);
      }

      let painted = false;
      if (atRest && geometry) {
        const cached = threadLayer(
          motif,
          geometry,
          assignment,
          fabric?.id ?? "",
          scaleBucket(view.scale),
          dpr,
        );
        if (cached) {
          ctx.drawImage(
            cached,
            geometry.outer.x,
            geometry.outer.y,
            geometry.outer.width,
            geometry.outer.height,
          );
          painted = true;
        }
      }
      if (!painted && limit > 1) {
        paintThreads(
          ctx,
          buildThreadPaths(motif, assignment, 1, limit, view.scale),
          view.scale,
        );
      }
    } else {
      drawQuickStitches(ctx, motif, limit, view.scale);
    }

    if (limit > 0 && !atRest) {
      drawCurrentPoint(ctx, motif.stitches[Math.min(limit, total) - 1], view.scale);
    }

    if (highlight.length > 0) {
      ctx.fillStyle = "rgba(243, 156, 18, 0.55)";
      ctx.strokeStyle = "#b9770e";
      ctx.lineWidth = 0.8 / view.scale;
      for (const index of highlight) {
        const stitch = motif.stitches[index];
        if (!stitch) continue;
        ctx.beginPath();
        ctx.arc(stitch.x, stitch.y, 2.2 / view.scale, 0, Math.PI * 2);
        ctx.fill();
        ctx.stroke();
      }
    }

    // Repère de départ.
    const start = motif.stitches[0];
    ctx.fillStyle = "#111";
    ctx.beginPath();
    ctx.arc(start.x, start.y, 1.6 / view.scale, 0, Math.PI * 2);
    ctx.fill();

    if (geometry) {
      if (gridVisible) {
        drawCenterMarker(
          ctx,
          geometry.center,
          view.scale,
          realistic ? REALISTIC_CENTER_ALPHA : 1,
        );
      }
      drawHoopTrim(ctx, geometry, view.scale);
    }
    ctx.restore();

    if (atRest) {
      ctx.strokeStyle = "rgba(0,0,0,0.15)";
      ctx.lineWidth = 1;
      ctx.strokeRect(0.5, 0.5, width - 1, height - 1);
    }
  }, [
    motif,
    hoop,
    view,
    highlight,
    visibleCount,
    assignment,
    fabric,
    size.width,
    size.height,
    gridVisible,
    effectiveMode,
  ]);

  return (
    <div className={`canvas-frame with-hoop${compact ? " compact" : ""}`}>
      <div className="canvas-head">
        <span className="canvas-hoop-label" title={hoop.label}>
          <i aria-hidden="true" />
          {hoop.label}
        </span>
        <div className="canvas-head-actions">
          <div
            className="canvas-modes"
            role="radiogroup"
            aria-label="Mode d'aperçu"
            title="Bascule aperçu rapide / réaliste (Alt+A)"
          >
            {MODE_OPTIONS.map((option) => (
              <button
                key={option.id}
                type="button"
                role="radio"
                aria-checked={previewMode === option.id}
                aria-label={option.aria}
                className="canvas-mode"
                onClick={() => onPreviewModeChange(option.id)}
              >
                {option.label}
              </button>
            ))}
          </div>
          <button
            type="button"
            className="canvas-toggle"
            aria-pressed={gridVisible}
            onClick={() => setGridVisible((visible) => !visible)}
            title="Afficher ou masquer la grille au centimètre"
          >
            <span className="grid-glyph" aria-hidden="true">
              ▦
            </span>
            Grille 1 cm
          </button>
        </div>
      </div>
      <div className="canvas-stage">
        <canvas
          ref={canvasRef}
          className="pattern-canvas"
          aria-label={ariaLabel}
          role="img"
          onPointerDown={(event) => {
            if (!motif) return;
            dragRef.current = { x: event.clientX, y: event.clientY, view };
            event.currentTarget.setPointerCapture(event.pointerId);
          }}
          onPointerMove={(event) => {
            const drag = dragRef.current;
            if (!drag) return;
            markInteracting();
            setView(pan(drag.view, event.clientX - drag.x, event.clientY - drag.y));
          }}
          onPointerUp={(event) => {
            dragRef.current = null;
            event.currentTarget.releasePointerCapture(event.pointerId);
          }}
          onPointerLeave={() => {
            dragRef.current = null;
          }}
        />
        <div className="canvas-hint">Molette : zoom au curseur · Glisser : déplacer</div>
        {compact ? null : (
          <div className="legend">
            {effectiveMode === "realistic" ? (
              <>
                {threadLegend.length > 0 ? (
                  threadLegend.map((entry) => (
                    <span key={entry.index}>
                      <i style={{ background: entry.color }} /> Fil {entry.index + 1}
                    </span>
                  ))
                ) : (
                  <span>
                    <i style={{ background: STITCH_TYPE_COLORS.run }} /> couleur par type
                  </span>
                )}
                <span className="legend-note">
                  aperçu indicatif, ne remplace pas un test de broderie
                </span>
              </>
            ) : (
              <>
                <span>
                  <i style={{ background: STITCH_TYPE_COLORS.satin }} /> satin
                </span>
                <span>
                  <i style={{ background: STITCH_TYPE_COLORS.fill }} /> remplissage
                </span>
                <span>
                  <i style={{ background: STITCH_TYPE_COLORS.run }} /> liaison
                </span>
                <span>
                  <i style={{ background: "#e8b3ac" }} /> sous-couche
                </span>
                <span>
                  <i className="dash" style={{ background: STITCH_TYPE_COLORS.jump }} /> saut
                </span>
                <span>
                  <i style={{ background: ALERT, transform: "rotate(45deg)" }} /> coupe
                </span>
                <span>
                  <i style={{ background: "#b9770e" }} /> alerte
                </span>
              </>
            )}
          </div>
        )}
      </div>
    </div>
  );
}

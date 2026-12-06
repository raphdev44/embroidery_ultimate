import { useEffect, useRef, useState } from "react";

import {
  DEFAULT_HOOP,
  INITIAL_VIEW,
  MAX_SCALE,
  MIN_SCALE,
  fitView,
  pan,
  zoomAt,
  type HoopView,
  type ViewState,
} from "../state";
import type { Motif, StitchType } from "../types";

const TYPE_COLORS: Record<StitchType, string> = {
  satin: "#c0392b",
  fill: "#2c7fb8",
  run: "#1e8449",
  zigzag: "#8e44ad",
  jump: "#8a8a8a",
  trim: "#8a8a8a",
};

const ACCENT = "#b3542f";
const GRID_MM = 10;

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
  background?: string;
  ariaLabel: string;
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
): void {
  const { opening, center } = geometry;
  const right = opening.x + opening.width;
  const bottom = opening.y + opening.height;
  ctx.save();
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

function drawHoop(
  ctx: CanvasRenderingContext2D,
  geometry: HoopGeometry,
  fabricColor: string,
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

  if (gridVisible) drawGrid(ctx, geometry, scale);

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
): void {
  const ring = 7 / scale;
  ctx.save();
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

export default function PatternCanvas({
  motif,
  hoop: hoopProp = null,
  highlight = [],
  visibleCount,
  background = "#fbf9f3",
  ariaLabel,
}: Props) {
  const hoop = hoopProp ?? DEFAULT_HOOP;
  const canvasRef = useRef<HTMLCanvasElement | null>(null);
  const [view, setView] = useState<ViewState>(INITIAL_VIEW);
  const [size, setSize] = useState({ width: 0, height: 0 });
  const [gridVisible, setGridVisible] = useState(true);
  const dragRef = useRef<{ x: number; y: number; view: ViewState } | null>(null);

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
      setView((current) =>
        zoomAt(current, factor, { x: event.clientX - rect.left, y: event.clientY - rect.top }),
      );
    };
    canvas.addEventListener("wheel", onWheel, { passive: false });
    return () => canvas.removeEventListener("wheel", onWheel);
  }, []);

  // Dessin.
  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const dpr = window.devicePixelRatio || 1;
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

    if (!motif || motif.stitches.length === 0) {
      if (geometry) {
        ctx.save();
        ctx.translate(view.offsetX, view.offsetY);
        ctx.scale(view.scale, view.scale);
        drawHoop(ctx, geometry, background, gridVisible, view.scale);
        drawCenterMarker(ctx, geometry.center, view.scale);
        drawHoopTrim(ctx, geometry, view.scale);
        ctx.restore();
      }
      return;
    }

    const total = motif.stitches.length;
    const limit = Math.max(0, Math.min(visibleCount ?? total, total));

    ctx.save();
    ctx.translate(view.offsetX, view.offsetY);
    ctx.scale(view.scale, view.scale);

    if (geometry) {
      drawHoop(ctx, geometry, background, gridVisible, view.scale);
    }

    ctx.lineJoin = "round";
    ctx.lineCap = "round";
    const baseWidth = 1.1 / view.scale;

    for (let i = 1; i < limit; i += 1) {
      const previous = motif.stitches[i - 1];
      const current = motif.stitches[i];
      if (current.stitch_type === "trim") continue;
      ctx.beginPath();
      ctx.moveTo(previous.x, previous.y);
      ctx.lineTo(current.x, current.y);
      ctx.lineWidth = baseWidth;
      if (current.stitch_type === "jump") {
        ctx.setLineDash([1.6 / view.scale, 1.6 / view.scale]);
        ctx.strokeStyle = TYPE_COLORS.jump;
      } else {
        ctx.setLineDash([]);
        ctx.strokeStyle = TYPE_COLORS[current.stitch_type];
      }
      ctx.stroke();
    }
    ctx.setLineDash([]);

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
      drawCenterMarker(ctx, geometry.center, view.scale);
      drawHoopTrim(ctx, geometry, view.scale);
    }
    ctx.restore();

    if (!visibleCount || visibleCount >= total) {
      ctx.strokeStyle = "rgba(0,0,0,0.15)";
      ctx.lineWidth = 1;
      ctx.strokeRect(0.5, 0.5, width - 1, height - 1);
    }
  }, [motif, hoop, view, highlight, visibleCount, background, size.width, size.height, gridVisible]);

  return (
    <div className="canvas-frame with-hoop">
      <div className="canvas-head">
        <span className="canvas-hoop-label" title={hoop.label}>
          <i aria-hidden="true" />
          {hoop.label}
        </span>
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
        <div className="legend" aria-hidden="true">
          <span><i style={{ background: TYPE_COLORS.satin }} /> satin</span>
          <span><i style={{ background: TYPE_COLORS.fill }} /> remplissage</span>
          <span><i style={{ background: TYPE_COLORS.run }} /> liaison</span>
          <span><i className="dash" style={{ background: TYPE_COLORS.jump }} /> saut</span>
          <span><i style={{ background: "#b9770e" }} /> alerte</span>
        </div>
      </div>
    </div>
  );
}

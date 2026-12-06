import { useState } from "react";

import PatternCanvas from "./PatternCanvas";
import type { HoopView, PreviewMode } from "../state";
import type { EditOperation, MotifPayload } from "../types";

interface Props {
  payload: MotifPayload | null;
  hoop: HoopView;
  previewMode: PreviewMode;
  onPreviewModeChange: (mode: PreviewMode) => void;
  busy: boolean;
  error: string | null;
  message: string | null;
  onEdit: (operation: EditOperation) => void;
}

function toNumber(value: string, fallback: number): number {
  const parsed = Number(value);
  return Number.isFinite(parsed) ? parsed : fallback;
}

function mm(value: number): string {
  return `${value.toFixed(1).replace(".", ",")} mm`;
}

export default function EditSection({
  payload,
  hoop,
  previewMode,
  onPreviewModeChange,
  busy,
  error,
  message,
  onEdit,
}: Props) {
  const [dx, setDx] = useState(5);
  const [dy, setDy] = useState(0);
  const [angle, setAngle] = useState(90);
  const [factor, setFactor] = useState(1.25);
  const [toolsOpen, setToolsOpen] = useState(true);

  const colors = payload?.indicators.colors ?? [];

  return (
    <section className={`studio-split${toolsOpen ? "" : " tools-collapsed"}`}>
      <div className="studio-stage">
        <div className="stage-head">
          <h2>Plan de broderie</h2>
          <div className="stage-head-actions">
            {payload ? (
              <span className="hint">
                {mm(payload.motif.width_mm)} × {mm(payload.motif.height_mm)} ·{" "}
                {payload.indicators.total_points} points
              </span>
            ) : null}
            <button
              type="button"
              className="stage-panel-toggle"
              aria-expanded={toolsOpen}
              onClick={() => setToolsOpen((open) => !open)}
              title="Afficher ou masquer les outils d'édition"
            >
              <span aria-hidden="true">◫</span> Outils
            </button>
          </div>
        </div>
        <PatternCanvas
          motif={payload?.motif ?? null}
          hoop={hoop}
          assignment={payload?.assignment}
          fabric={payload?.fabric}
          previewMode={previewMode}
          onPreviewModeChange={onPreviewModeChange}
          ariaLabel="Motif en cours d'édition"
        />
        <div className="stage-caption">
          <span>Molette : zoom · Glisser : déplacer la vue</span>
          <span>
            {payload
              ? `${payload.indicators.color_count} couleur(s) · ${payload.quality.failed_count} alerte(s)`
              : "Aucun motif"}
          </span>
        </div>
      </div>

      <aside className="inspector">
        {message ? <p className="alert success">{message}</p> : null}
        {error ? (
          <p className="alert error" role="alert">
            {error}
          </p>
        ) : null}
        {!payload ? (
          <div className="inspector-block">
            <h3>Édition</h3>
            <p className="hint">
              Générez un motif dans l'onglet Digitaliser ou composez-en un dans l'onglet
              Composer : il apparaîtra ici, prêt à être transformé.
            </p>
          </div>
        ) : (
          <>
            <div className="inspector-block">
              <h3>Position</h3>
              <div className="prop-grid">
                <label className="field compact">
                  <span>X (mm)</span>
                  <input
                    type="number"
                    step={1}
                    value={dx}
                    onChange={(event) => setDx(toNumber(event.target.value, dx))}
                  />
                </label>
                <label className="field compact">
                  <span>Y (mm)</span>
                  <input
                    type="number"
                    step={1}
                    value={dy}
                    onChange={(event) => setDy(toNumber(event.target.value, dy))}
                  />
                </label>
              </div>
              <div className="mini-actions">
                <button
                  type="button"
                  className="secondary small"
                  disabled={busy}
                  onClick={() => setDx((value) => value - 1)}
                  title="Diminuer X de 1 mm"
                >
                  X −
                </button>
                <button
                  type="button"
                  className="secondary small"
                  disabled={busy}
                  onClick={() => setDx((value) => value + 1)}
                >
                  X +
                </button>
                <button
                  type="button"
                  className="secondary small"
                  disabled={busy}
                  onClick={() => setDy((value) => value - 1)}
                >
                  Y −
                </button>
                <button
                  type="button"
                  className="secondary small"
                  disabled={busy}
                  onClick={() => setDy((value) => value + 1)}
                >
                  Y +
                </button>
              </div>
              <div className="mini-actions">
                {[
                  { label: "← 1 mm", op: { op: "translate", dx: -1, dy: 0 } as const },
                  { label: "→ 1 mm", op: { op: "translate", dx: 1, dy: 0 } as const },
                  { label: "↑ 1 mm", op: { op: "translate", dx: 0, dy: -1 } as const },
                  { label: "↓ 1 mm", op: { op: "translate", dx: 0, dy: 1 } as const },
                ].map((nudge) => (
                  <button
                    key={nudge.label}
                    type="button"
                    className="secondary small"
                    disabled={busy}
                    onClick={() => onEdit(nudge.op)}
                  >
                    {nudge.label}
                  </button>
                ))}
              </div>
              <button
                type="button"
                className="primary small"
                disabled={busy || (dx === 0 && dy === 0)}
                onClick={() => onEdit({ op: "translate", dx, dy })}
              >
                Déplacer de {mm(dx)} / {mm(dy)}
              </button>
            </div>

            <div className="inspector-block">
              <h3>Rotation & miroir</h3>
              <div className="mini-actions">
                <button
                  type="button"
                  className="secondary small"
                  disabled={busy}
                  onClick={() => onEdit({ op: "rotate", deg: -90 })}
                >
                  −90°
                </button>
                <button
                  type="button"
                  className="secondary small"
                  disabled={busy}
                  onClick={() => onEdit({ op: "rotate", deg: 90 })}
                >
                  +90°
                </button>
                <button
                  type="button"
                  className="secondary small"
                  disabled={busy}
                  onClick={() => onEdit({ op: "rotate", deg: 180 })}
                >
                  180°
                </button>
              </div>
              <div className="prop-grid">
                <label className="field compact">
                  <span>Angle (°)</span>
                  <input
                    type="number"
                    step={5}
                    value={angle}
                    onChange={(event) => setAngle(toNumber(event.target.value, angle))}
                  />
                </label>
                <div className="field compact">
                  <span>&nbsp;</span>
                  <button
                    type="button"
                    className="secondary small"
                    disabled={busy || angle === 0}
                    onClick={() => onEdit({ op: "rotate", deg: angle })}
                  >
                    Tourner
                  </button>
                </div>
              </div>
              <div className="mini-actions">
                <button
                  type="button"
                  className="secondary small"
                  disabled={busy}
                  onClick={() => onEdit({ op: "mirror", axis: "x" })}
                >
                  Miroir horizontal
                </button>
                <button
                  type="button"
                  className="secondary small"
                  disabled={busy}
                  onClick={() => onEdit({ op: "mirror", axis: "y" })}
                >
                  Miroir vertical
                </button>
              </div>
            </div>

            <div className="inspector-block">
              <h3>Échelle</h3>
              <div className="mini-actions">
                {[0.75, 1.25, 1.5].map((quick) => (
                  <button
                    key={quick}
                    type="button"
                    className="secondary small"
                    disabled={busy}
                    onClick={() => onEdit({ op: "scale", factor: quick })}
                  >
                    ×{quick.toString().replace(".", ",")}
                  </button>
                ))}
              </div>
              <div className="prop-grid">
                <label className="field compact">
                  <span>Facteur</span>
                  <input
                    type="number"
                    step={0.05}
                    min={0.1}
                    max={10}
                    value={factor}
                    onChange={(event) => setFactor(toNumber(event.target.value, factor))}
                  />
                </label>
                <div className="field compact">
                  <span>&nbsp;</span>
                  <button
                    type="button"
                    className="secondary small"
                    disabled={busy || factor <= 0}
                    onClick={() => onEdit({ op: "scale", factor })}
                  >
                    Mettre à l'échelle
                  </button>
                </div>
              </div>
              <p className="hint">
                La largeur satin, la densité et la compensation sont recalculées ; une valeur
                hors plage est signalée par le contrôle qualité.
              </p>
            </div>

            <div className="inspector-block">
              <h3>Couleurs</h3>
              {colors.length === 0 ? (
                <p className="hint">Aucune couleur dans ce motif.</p>
              ) : (
                <ul className="element-list">
                  {colors.map((color) => (
                    <li key={color.color_index} className="element-row">
                      <div className="element-select">
                        <span className="element-name">{color.label}</span>
                        <span className="element-detail">
                          {color.stitch_count} points ·{" "}
                          {(color.thread_mm / 1000).toFixed(2).replace(".", ",")} m
                        </span>
                      </div>
                      <div className="element-actions">
                        <button
                          type="button"
                          className="icon-button"
                          aria-label={`Supprimer ${color.label}`}
                          title={`Supprimer ${color.label}`}
                          disabled={busy || colors.length <= 1}
                          onClick={() =>
                            onEdit({ op: "delete_color", color_index: color.color_index })
                          }
                        >
                          ✕
                        </button>
                      </div>
                    </li>
                  ))}
                </ul>
              )}
              <p className="hint">
                Supprimer une couleur retire ses points et renumérote les suivants : à réserver
                aux éléments inutiles.
              </p>
            </div>
          </>
        )}
      </aside>
    </section>
  );
}

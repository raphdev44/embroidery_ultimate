import { useEffect, useState } from "react";

import PatternCanvas from "./PatternCanvas";
import type { HoopView, PreviewMode } from "../state";
import {
  MAX_COLORS,
  addElement,
  colorLabel,
  createShapeElement,
  createTextElement,
  duplicateElement,
  elementDetails,
  elementLabel,
  moveElement,
  nextColorIndex,
  patchKind,
  patchPlacement,
  removeElement,
  setColor,
  type ShapeType,
} from "../composition";
import type { ComposeElement, ElementKindPayload, MotifPayload } from "../types";

interface Props {
  elements: ComposeElement[];
  onChange: (elements: ComposeElement[]) => void;
  payload: MotifPayload | null;
  hoop: HoopView;
  previewMode: PreviewMode;
  onPreviewModeChange: (mode: PreviewMode) => void;
  busy: boolean;
  error: string | null;
  canAddCurrentMotif: boolean;
  onAddCurrentMotif: () => void;
}

const SHAPES: { type: ShapeType; label: string }[] = [
  { type: "rectangle", label: "Rectangle" },
  { type: "ellipse", label: "Ellipse" },
  { type: "star", label: "Étoile" },
  { type: "frame", label: "Cadre" },
  { type: "line", label: "Ligne" },
];

function toNumber(value: string, fallback: number): number {
  const parsed = Number(value);
  return Number.isFinite(parsed) ? parsed : fallback;
}

function mm(value: number): string {
  return `${value.toFixed(1).replace(".", ",")} mm`;
}

interface KindEditorProps {
  kind: ElementKindPayload;
  patch: (fields: Record<string, number | string>) => void;
}

function KindEditor({ kind, patch }: KindEditorProps) {
  if (kind.type === "rectangle" || kind.type === "ellipse") {
    const { width_mm, height_mm } = kind;
    return (
      <div className="prop-grid">
        <label className="field compact">
          <span>Largeur (mm)</span>
          <input
            type="number"
            min={1}
            step={1}
            value={width_mm}
            onChange={(event) =>
              patch({ width_mm: toNumber(event.target.value, width_mm) })
            }
          />
        </label>
        <label className="field compact">
          <span>Hauteur (mm)</span>
          <input
            type="number"
            min={1}
            step={1}
            value={height_mm}
            onChange={(event) =>
              patch({ height_mm: toNumber(event.target.value, height_mm) })
            }
          />
        </label>
      </div>
    );
  }

  if (kind.type === "star") {
    const { outer_mm, inner_ratio, points } = kind;
    return (
      <div className="prop-grid">
        <label className="field compact">
          <span>Rayon ext. (mm)</span>
          <input
            type="number"
            min={2}
            step={1}
            value={outer_mm}
            onChange={(event) =>
              patch({ outer_mm: toNumber(event.target.value, outer_mm) })
            }
          />
        </label>
        <label className="field compact">
          <span>Branches</span>
          <input
            type="number"
            min={3}
            max={12}
            step={1}
            value={points}
            onChange={(event) => patch({ points: toNumber(event.target.value, points) })}
          />
        </label>
        <label className="field compact">
          <span>Ratio intérieur</span>
          <input
            type="number"
            min={0.2}
            max={0.9}
            step={0.05}
            value={inner_ratio}
            onChange={(event) =>
              patch({ inner_ratio: toNumber(event.target.value, inner_ratio) })
            }
          />
        </label>
      </div>
    );
  }

  if (kind.type === "frame") {
    const { width_mm, height_mm, thickness_mm } = kind;
    return (
      <div className="prop-grid">
        <label className="field compact">
          <span>Largeur (mm)</span>
          <input
            type="number"
            min={2}
            step={1}
            value={width_mm}
            onChange={(event) =>
              patch({ width_mm: toNumber(event.target.value, width_mm) })
            }
          />
        </label>
        <label className="field compact">
          <span>Hauteur (mm)</span>
          <input
            type="number"
            min={2}
            step={1}
            value={height_mm}
            onChange={(event) =>
              patch({ height_mm: toNumber(event.target.value, height_mm) })
            }
          />
        </label>
        <label className="field compact">
          <span>Trait (mm)</span>
          <input
            type="number"
            min={0.8}
            max={4.5}
            step={0.1}
            value={thickness_mm}
            onChange={(event) =>
              patch({ thickness_mm: toNumber(event.target.value, thickness_mm) })
            }
          />
        </label>
      </div>
    );
  }

  if (kind.type === "line") {
    const { length_mm } = kind;
    return (
      <div className="prop-grid">
        <label className="field compact">
          <span>Longueur (mm)</span>
          <input
            type="number"
            min={1}
            step={1}
            value={length_mm}
            onChange={(event) =>
              patch({ length_mm: toNumber(event.target.value, length_mm) })
            }
          />
        </label>
      </div>
    );
  }

  if (kind.type === "text") {
    const { text, height_mm, stroke_width_mm, letter_spacing_mm, style } = kind;
    return (
      <>
        <label className="field">
          <span>Texte</span>
          <input
            type="text"
            value={text}
            onChange={(event) => patch({ text: event.target.value })}
          />
        </label>
        <div className="prop-grid">
          <label className="field compact">
            <span>Hauteur (mm)</span>
            <input
              type="number"
              min={3}
              step={1}
              value={height_mm}
              onChange={(event) =>
                patch({ height_mm: toNumber(event.target.value, height_mm) })
              }
            />
          </label>
          <label className="field compact">
            <span>Trait (mm)</span>
            <input
              type="number"
              min={0.8}
              max={4.5}
              step={0.1}
              value={stroke_width_mm}
              onChange={(event) =>
                patch({
                  stroke_width_mm: toNumber(event.target.value, stroke_width_mm),
                })
              }
            />
          </label>
          <label className="field compact">
            <span>Interlettre (mm)</span>
            <input
              type="number"
              step={0.1}
              value={letter_spacing_mm}
              onChange={(event) =>
                patch({
                  letter_spacing_mm: toNumber(event.target.value, letter_spacing_mm),
                })
              }
            />
          </label>
          <label className="field compact">
            <span>Rendu</span>
            <select
              value={style}
              onChange={(event) => patch({ style: event.target.value })}
            >
              <option value="satin">Satin</option>
              <option value="run">Point de liaison</option>
            </select>
          </label>
        </div>
        <p className="hint">
          Lettrage vectoriel intégré : capitales, chiffres et ponctuation. Les minuscules et
          les accents sont ramenés sur les capitales.
        </p>
      </>
    );
  }

  return (
    <p className="hint">
      Motif déjà brodé : ses couleurs d'origine sont conservées. Une échelle différente de 1
      le transforme géométriquement — la densité réelle change.
    </p>
  );
}

export default function ComposeSection({
  elements,
  onChange,
  payload,
  hoop,
  previewMode,
  onPreviewModeChange,
  busy,
  error,
  canAddCurrentMotif,
  onAddCurrentMotif,
}: Props) {
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [toolsOpen, setToolsOpen] = useState(true);

  useEffect(() => {
    if (selectedId && !elements.some((element) => element.id === selectedId)) {
      setSelectedId(null);
    }
  }, [elements, selectedId]);

  useEffect(() => {
    if (!selectedId && elements.length > 0) {
      setSelectedId(elements[elements.length - 1].id);
    }
  }, [elements, selectedId]);

  const selected = elements.find((element) => element.id === selectedId) ?? null;
  // Les couleurs de l'API peuvent ne pas être contiguës : on indexe par
  // `color_index` et non par position dans la liste.
  const labels: string[] = [];
  for (const color of payload?.indicators.colors ?? []) {
    labels[color.color_index] = color.label;
  }

  const addShape = (type: ShapeType) => {
    const element = createShapeElement(type, nextColorIndex(elements));
    onChange(addElement(elements, element));
    setSelectedId(element.id);
  };

  const addText = () => {
    const element = createTextElement("BRODERIE", nextColorIndex(elements), 12);
    onChange(addElement(elements, element));
    setSelectedId(element.id);
  };

  const patch = (fields: Record<string, number | string>) => {
    if (!selected) return;
    onChange(patchKind(elements, selected.id, fields as Partial<ElementKindPayload>));
  };

  return (
    <section className={`studio-split${toolsOpen ? "" : " tools-collapsed"}`}>
      <div className="studio-stage">
        <div className="stage-head">
          <h2>Composition</h2>
          <div className="stage-head-actions">
            {busy ? (
              <span className="hint">Recalcul du plan de broderie…</span>
            ) : payload ? (
              <span className="hint">
                {mm(payload.motif.width_mm)} × {mm(payload.motif.height_mm)} ·{" "}
                {payload.indicators.total_points} points ·{" "}
                {payload.indicators.color_count} couleur(s)
              </span>
            ) : null}
            <button
              type="button"
              className="stage-panel-toggle"
              aria-expanded={toolsOpen}
              onClick={() => setToolsOpen((open) => !open)}
              title="Afficher ou masquer les outils de composition"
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
          ariaLabel="Aperçu de la composition assemblée"
        />
        <div className="stage-caption">
          <span>
            Empilez formes, lettrages et motifs : le serveur les ordonnance ensemble.
          </span>
          <span>
            {payload
              ? payload.quality.blocking
                ? "Cadre dépassé : réduisez un élément"
                : `${payload.quality.failed_count} alerte(s) qualité`
              : "Composition vide"}
          </span>
        </div>
      </div>

      <aside className="inspector">
        {error ? (
          <p className="alert error" role="alert">
            {error}
          </p>
        ) : null}
        {payload && payload.warnings.length > 0 ? (
          <div className="alert warning">
            <ul>
              {payload.warnings.map((warning) => (
                <li key={warning}>{warning}</li>
              ))}
            </ul>
          </div>
        ) : null}

        <div className="inspector-block">
          <h3>Ajouter un élément</h3>
          <div className="add-grid">
            {SHAPES.map((shape) => (
              <button
                key={shape.type}
                type="button"
                className="secondary small"
                onClick={() => addShape(shape.type)}
              >
                {shape.label}
              </button>
            ))}
            <button type="button" className="secondary small" onClick={addText}>
              Lettrage
            </button>
          </div>
          <div className="mini-actions">
            <button
              type="button"
              className="secondary small"
              disabled={!canAddCurrentMotif}
              onClick={onAddCurrentMotif}
              title="Ajoute le motif actuellement affiché comme élément de la composition"
            >
              + Ajouter le motif courant
            </button>
          </div>
          {!canAddCurrentMotif ? (
            <p className="hint">
              Générez ou chargez d'abord un motif pour l'assembler à d'autres éléments.
            </p>
          ) : null}
        </div>

        <div className="inspector-block">
          <h3>Éléments ({elements.length})</h3>
          {elements.length === 0 ? (
            <p className="hint">
              La composition est vide. Ajoutez une forme, un texte ou votre motif courant :
              chaque ajout est brodé et contrôlé automatiquement.
            </p>
          ) : (
            <ol className="element-list">
              {elements.map((element, index) => (
                <li
                  key={element.id}
                  className={`element-row${
                    element.id === selectedId ? " selected" : ""
                  }`}
                >
                  <button
                    type="button"
                    className="element-select"
                    onClick={() => setSelectedId(element.id)}
                    aria-pressed={element.id === selectedId}
                  >
                    <span className="element-name">{elementLabel(element)}</span>
                    <span className="element-detail">
                      Couleur {element.color_index + 1} · {elementDetails(element)}
                    </span>
                  </button>
                  <div className="element-actions">
                    <button
                      type="button"
                      className="icon-button"
                      aria-label="Monter dans l'ordre"
                      title="Monter dans l'ordre"
                      disabled={index === 0}
                      onClick={() => onChange(moveElement(elements, element.id, -1))}
                    >
                      ↑
                    </button>
                    <button
                      type="button"
                      className="icon-button"
                      aria-label="Descendre dans l'ordre"
                      title="Descendre dans l'ordre"
                      disabled={index === elements.length - 1}
                      onClick={() => onChange(moveElement(elements, element.id, 1))}
                    >
                      ↓
                    </button>
                    <button
                      type="button"
                      className="icon-button"
                      aria-label="Dupliquer l'élément"
                      title="Dupliquer"
                      onClick={() => {
                        onChange(duplicateElement(elements, element.id));
                      }}
                    >
                      ⧉
                    </button>
                    <button
                      type="button"
                      className="icon-button"
                      aria-label="Supprimer l'élément"
                      title="Supprimer"
                      onClick={() => onChange(removeElement(elements, element.id))}
                    >
                      ✕
                    </button>
                  </div>
                </li>
              ))}
            </ol>
          )}
          <button
            type="button"
            className="link"
            disabled={elements.length === 0}
            onClick={() => onChange([])}
          >
            Vider la composition
          </button>
        </div>

        {selected ? (
          <div className="inspector-block">
            <h3>{elementLabel(selected)}</h3>
            <div className="prop-grid">
              <label className="field compact">
                <span>X (mm)</span>
                <input
                  type="number"
                  step={1}
                  value={selected.placement.x}
                  onChange={(event) =>
                    onChange(
                      patchPlacement(elements, selected.id, {
                        x: toNumber(event.target.value, selected.placement.x),
                      }),
                    )
                  }
                />
              </label>
              <label className="field compact">
                <span>Y (mm)</span>
                <input
                  type="number"
                  step={1}
                  value={selected.placement.y}
                  onChange={(event) =>
                    onChange(
                      patchPlacement(elements, selected.id, {
                        y: toNumber(event.target.value, selected.placement.y),
                      }),
                    )
                  }
                />
              </label>
              <label className="field compact">
                <span>Échelle</span>
                <input
                  type="number"
                  step={0.05}
                  min={0.1}
                  max={8}
                  value={selected.placement.scale}
                  onChange={(event) =>
                    onChange(
                      patchPlacement(elements, selected.id, {
                        scale: toNumber(event.target.value, selected.placement.scale),
                      }),
                    )
                  }
                />
              </label>
              <label className="field compact">
                <span>Rotation (°)</span>
                <input
                  type="number"
                  step={5}
                  value={selected.placement.rotation_deg}
                  onChange={(event) =>
                    onChange(
                      patchPlacement(elements, selected.id, {
                        rotation_deg: toNumber(
                          event.target.value,
                          selected.placement.rotation_deg,
                        ),
                      }),
                    )
                  }
                />
              </label>
            </div>
            <div className="toggle-row">
              <label>
                <input
                  type="checkbox"
                  checked={selected.placement.mirror_x}
                  onChange={(event) =>
                    onChange(
                      patchPlacement(elements, selected.id, {
                        mirror_x: event.target.checked,
                      }),
                    )
                  }
                />
                Miroir H
              </label>
              <label>
                <input
                  type="checkbox"
                  checked={selected.placement.mirror_y}
                  onChange={(event) =>
                    onChange(
                      patchPlacement(elements, selected.id, {
                        mirror_y: event.target.checked,
                      }),
                    )
                  }
                />
                Miroir V
              </label>
              <label className="field compact">
                <span>Couleur</span>
                <select
                  value={selected.color_index}
                  onChange={(event) =>
                    onChange(
                      setColor(elements, selected.id, Number(event.target.value)),
                    )
                  }
                >
                  {Array.from({ length: MAX_COLORS }, (_, index) => (
                    <option key={index} value={index}>
                      {colorLabel({ color_index: index }, labels)}
                    </option>
                  ))}
                </select>
              </label>
            </div>

            <KindEditor kind={selected.kind} patch={patch} />
          </div>
        ) : null}
      </aside>
    </section>
  );
}

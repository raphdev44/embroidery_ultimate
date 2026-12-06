import type { ReactNode } from "react";

import type { MotifPayload, Presets } from "../types";

interface Props {
  presets: Presets | null;
  machineId: string;
  fabricId: string;
  payload: MotifPayload | null;
  onMachine: (id: string) => void;
  onFabric: (id: string) => void;
  onVerify: () => void;
  /** Options propres à l'étape courante (import, qualité, export…). */
  options?: ReactNode;
  optionsLabel?: string;
}

function mm(value: number): string {
  return `${value.toFixed(1).replace(".", ",")} mm`;
}

function qualityState(payload: MotifPayload | null): { label: string; tone: string } {
  if (!payload) return { label: "Aucun motif", tone: "neutral" };
  if (payload.quality.blocking) return { label: "Cadre dépassé", tone: "danger" };
  if (payload.quality.failed_count > 0) {
    return { label: `${payload.quality.failed_count} alerte(s)`, tone: "warn" };
  }
  return { label: "Qualité OK", tone: "ok" };
}

export default function ContextRail({
  presets,
  machineId,
  fabricId,
  payload,
  onMachine,
  onFabric,
  onVerify,
  options,
  optionsLabel,
}: Props) {
  const machine = presets?.machines.find((item) => item.id === machineId) ?? null;
  const fabric = presets?.fabrics.find((item) => item.id === fabricId) ?? null;
  const quality = qualityState(payload);

  const pfaff =
    presets?.machines.filter((item) => item.name.includes("creative expression 750")) ?? [];
  const others =
    presets?.machines.filter((item) => !item.name.includes("creative expression 750")) ?? [];

  return (
    <aside className="context-rail" aria-label="Contexte de broderie">
      <div className="rail-head">
        <p className="eyebrow">Panneau</p>
        <h2>{optionsLabel ?? "Machine & tissu"}</h2>
      </div>

      {options ? <div className="rail-options">{options}</div> : null}

      {!presets ? (
        <p className="hint">Chargement des presets…</p>
      ) : (
        <>
          <details className="rail-block" open>
            <summary className="rail-summary">
              <span>Machine / cadre</span>
              <span className="rail-summary-value">{machine?.hoop_label ?? "—"}</span>
            </summary>
            <label className="field">
              <span className="visually-hidden">Machine / cadre</span>
              <select value={machineId} onChange={(event) => onMachine(event.target.value)}>
                <optgroup label="Pfaff creative expression 750">
                  {pfaff.map((item) => (
                    <option key={item.id} value={item.id}>
                      {item.hoop_label}
                    </option>
                  ))}
                </optgroup>
                {others.length > 0 ? (
                  <optgroup label="Autres machines">
                    {others.map((item) => (
                      <option key={item.id} value={item.id}>
                        {item.hoop_label}
                      </option>
                    ))}
                  </optgroup>
                ) : null}
              </select>
            </label>

            {machine ? (
              <>
                <dl className="rail-facts">
                  <div>
                    <dt>Cadre</dt>
                    <dd>
                      {machine.max_width_mm && machine.max_height_mm
                        ? `${mm(machine.max_width_mm)} × ${mm(machine.max_height_mm)}`
                        : "Aucune limite"}
                    </dd>
                  </div>
                  <div>
                    <dt>Point max</dt>
                    <dd>{mm(machine.max_stitch_mm)}</dd>
                  </div>
                  <div>
                    <dt>Export</dt>
                    <dd>{machine.export_formats.map((f) => f.toUpperCase()).join(" · ")}</dd>
                  </div>
                </dl>
                <p className="rail-note">{machine.description}</p>
              </>
            ) : null}
          </details>

          <details className="rail-block" open>
            <summary className="rail-summary">
              <span>Tissu</span>
              <span className="rail-summary-value">{fabric?.name ?? "—"}</span>
            </summary>
            <label className="field">
              <span className="visually-hidden">Tissu</span>
              <select value={fabricId} onChange={(event) => onFabric(event.target.value)}>
                {presets.fabrics.map((item) => (
                  <option key={item.id} value={item.id}>
                    {item.name}
                  </option>
                ))}
              </select>
            </label>
            {fabric ? (
              <div className="rail-callout">
                <span className="rail-callout-label">Stabilisateur</span>
                <strong>{fabric.stabilizer}</strong>
                <p>{fabric.stabilizer_reason}</p>
                <span className="rail-note">
                  Aiguille {fabric.needle} · densité{" "}
                  {fabric.fill_spacing_mm.toFixed(2).replace(".", ",")} mm
                </span>
              </div>
            ) : null}
          </details>

          <details className="rail-block" open>
            <summary className="rail-summary">
              <span>Motif courant</span>
              <span className={`rail-status ${quality.tone}`}>{quality.label}</span>
            </summary>
            {payload ? (
              <>
                <dl className="rail-facts">
                  <div>
                    <dt>Points</dt>
                    <dd>{payload.indicators.total_points.toLocaleString("fr-FR")}</dd>
                  </div>
                  <div>
                    <dt>Couleurs</dt>
                    <dd>{payload.indicators.color_count}</dd>
                  </div>
                  <div>
                    <dt>Taille</dt>
                    <dd>
                      {mm(payload.motif.width_mm)} × {mm(payload.motif.height_mm)}
                    </dd>
                  </div>
                </dl>
                <button type="button" className="secondary small rail-action" onClick={onVerify}>
                  Ouvrir le contrôle qualité
                </button>
              </>
            ) : (
              <p className="rail-note">
                Importez un SVG ou une image, ou chargez la démonstration pour remplir le plan de broderie.
              </p>
            )}
          </details>

          <p className="rail-local">
            <i aria-hidden="true" />
            Traitement local — aucune donnée ne quitte cet ordinateur.
          </p>
        </>
      )}
    </aside>
  );
}

import Section from "./Section";
import type { MotifPayload } from "../types";

interface Props {
  loading: boolean;
  canGenerate: boolean;
  error: string | null;
  info: string | null;
  warnings: string[];
  payload: MotifPayload | null;
  onGenerate: () => void;
  onDemo: () => void;
}

export default function GenerateSection({
  loading,
  canGenerate,
  error,
  info,
  warnings,
  payload,
  onGenerate,
  onDemo,
}: Props) {
  return (
    <Section
      number={3}
      title="Génération"
      hint="Le serveur convertit l'artwork en points, avec les presets choisis."
    >
      <div className="actions">
        <button
          type="button"
          className="primary"
          disabled={loading || !canGenerate}
          onClick={onGenerate}
        >
          {loading ? "Génération en cours…" : "Générer le motif"}
        </button>
        <button type="button" className="secondary" disabled={loading} onClick={onDemo}>
          Motif de démonstration
        </button>
      </div>
      {!canGenerate && !loading ? (
        <p className="hint">Chargez un artwork pour activer la génération.</p>
      ) : null}

      {error ? (
        <p className="alert error" role="alert">
          {error}
        </p>
      ) : null}
      {info ? <p className="alert success">{info}</p> : null}

      {warnings.length > 0 ? (
        <div className="alert warning">
          <p>Avertissements d'import :</p>
          <ul>
            {warnings.map((warning) => (
              <li key={warning}>{warning}</li>
            ))}
          </ul>
        </div>
      ) : null}

      {payload ? (
        <div className="info-block">
          <p>
            <strong>{payload.motif.name}</strong> — {payload.indicators.total_points} points,{" "}
            {payload.indicators.color_count} couleur(s).
          </p>
          {payload.assignment.length > 0 ? (
            <ul className="assignment">
              {payload.assignment.map((item, index) => (
                <li key={`${item.element}-${index}`}>
                  <code>{item.element}</code> → {item.stitch_type} · {item.reason}
                </li>
              ))}
            </ul>
          ) : null}
        </div>
      ) : null}
    </Section>
  );
}

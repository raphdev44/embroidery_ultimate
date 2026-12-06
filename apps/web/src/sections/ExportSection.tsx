import PatternCanvas from "./PatternCanvas";
import Section from "./Section";
import { availableFormats, canExport, exportDisabledReason, type HoopView, type PreviewMode } from "../state";
import type { ExportFormat, MotifPayload } from "../types";

interface Props {
  payload: MotifPayload | null;
  hoop: HoopView;
  previewMode: PreviewMode;
  onPreviewModeChange: (mode: PreviewMode) => void;
  busy: boolean;
  format: ExportFormat;
  message: string | null;
  error: string | null;
  onFormat: (format: ExportFormat) => void;
  onExport: () => void;
  onSheet: () => void;
}

export default function ExportSection({
  payload,
  hoop,
  previewMode,
  onPreviewModeChange,
  busy,
  format,
  message,
  error,
  onFormat,
  onExport,
  onSheet,
}: Props) {
  const enabled = canExport(payload);
  const reason = exportDisabledReason(payload);
  const formats = availableFormats(payload);

  return (
    <Section
      number={7}
      title="Export"
      hint="L'export n'est proposé que si un motif existe et qu'aucune alerte bloquante ne subsiste."
    >
      <div className="export-preview">
        <PatternCanvas
          motif={payload?.motif ?? null}
          hoop={hoop}
          assignment={payload?.assignment}
          fabric={payload?.fabric}
          previewMode={previewMode}
          onPreviewModeChange={onPreviewModeChange}
          compact
          ariaLabel="Aperçu final du motif avant téléchargement"
        />
      </div>

      {formats.length > 1 ? (
        <div className="field">
          <label htmlFor="export-format">Format</label>
          <select
            id="export-format"
            value={format}
            onChange={(event) => onFormat(event.target.value as ExportFormat)}
          >
            {formats.map((option) => (
              <option key={option} value={option}>
                {option.toUpperCase()}
              </option>
            ))}
          </select>
          <p className="hint">
            Formats proposés par le profil machine courant : {formats.map((f) => f.toUpperCase()).join(", ")}.
          </p>
        </div>
      ) : null}

      <div className="actions">
        <button type="button" className="primary" disabled={!enabled || busy} onClick={onExport}>
          {busy ? "Préparation…" : `Télécharger le ${format.toUpperCase()}`}
        </button>
        <button
          type="button"
          className="secondary"
          disabled={!payload}
          onClick={onSheet}
        >
          Télécharger la fiche de production
        </button>
      </div>

      {!enabled && reason ? <p className="hint">{reason}</p> : null}
      {message ? <p className="alert success">{message}</p> : null}
      {error ? (
        <p className="alert error" role="alert">
          {error}
        </p>
      ) : null}
    </Section>
  );
}

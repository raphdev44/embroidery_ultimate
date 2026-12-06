import { useEffect } from "react";

import type { EnginesPayload } from "../types";

interface Props {
  open: boolean;
  engines: EnginesPayload | null;
  activeId: string;
  error?: string | null;
  onSelect: (engineId: string) => void;
  onClose: () => void;
}

/** Fenêtre de paramétrage : choix du moteur de numérisation actif. */
export default function SettingsDialog({
  open,
  engines,
  activeId,
  error = null,
  onSelect,
  onClose,
}: Props) {
  useEffect(() => {
    if (!open) return;
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        event.preventDefault();
        onClose();
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [open, onClose]);

  if (!open) return null;

  return (
    <div
      className="modal-backdrop"
      onMouseDown={(event) => {
        if (event.target === event.currentTarget) onClose();
      }}
    >
      <div
        className="settings-dialog"
        role="dialog"
        aria-modal="true"
        aria-labelledby="settings-title"
      >
        <header className="settings-head">
          <div>
            <p className="eyebrow">Paramètres</p>
            <h2 id="settings-title">Moteur de numérisation</h2>
            <p className="hint">
              Le moteur actif s’applique à la prochaine génération. Le moteur
              classique reste disponible à tout moment.
            </p>
          </div>
          <button
            type="button"
            className="ghost-icon"
            aria-label="Fermer les paramètres"
            onClick={onClose}
          >
            ×
          </button>
        </header>

        {error ? (
          <p className="alert error" role="alert">
            {error}
          </p>
        ) : null}

        {engines ? (
          <div
            className="engine-list"
            role="radiogroup"
            aria-label="Moteur de numérisation actif"
          >
            {engines.engines.map((engine) => {
              const selected = engine.id === activeId;
              return (
                <button
                  key={engine.id}
                  type="button"
                  role="radio"
                  aria-checked={selected}
                  className={`engine-option${selected ? " selected" : ""}`}
                  onClick={() => onSelect(engine.id)}
                >
                  <span className="engine-option-head">
                    <strong>{engine.name}</strong>
                    <code>{engine.id}</code>
                    {engine.id === engines.default_id ? (
                      <span className="engine-badge">par défaut</span>
                    ) : null}
                  </span>
                  <span className="engine-description">{engine.description}</span>
                  <span className="engine-check" aria-hidden="true">
                    {selected ? "●" : "○"}
                  </span>
                </button>
              );
            })}
          </div>
        ) : (
          <p className="hint">Chargement des moteurs disponibles…</p>
        )}

        <footer className="settings-foot">
          <span className="hint">
            Traitement local — le choix est conservé sur cet ordinateur.
          </span>
          <button type="button" className="primary" onClick={onClose}>
            Fermer
          </button>
        </footer>
      </div>
    </div>
  );
}

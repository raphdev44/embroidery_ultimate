import Section from "./Section";
import {
  BITMAP_BACKGROUND_MODES,
  BITMAP_BACKGROUND_SCOPES,
  BITMAP_LIMITS,
  BITMAP_SIMPLIFY_OPTIONS,
  normalizeBitmapSettings,
  type BitmapSettings,
} from "../state";
import type { MotifPayload } from "../types";

interface Props {
  loading: boolean;
  canGenerate: boolean;
  isRaster: boolean;
  bitmapSettings: BitmapSettings;
  /** Nom du moteur de numérisation actif, pour information. */
  engineName?: string | null;
  error: string | null;
  info: string | null;
  warnings: string[];
  payload: MotifPayload | null;
  onBitmapSettings: (settings: BitmapSettings) => void;
  onGenerate: () => void;
  onDemo: () => void;
}

export default function GenerateSection({
  loading,
  canGenerate,
  isRaster,
  bitmapSettings,
  engineName = null,
  error,
  info,
  warnings,
  payload,
  onBitmapSettings,
  onGenerate,
  onDemo,
}: Props) {
  return (
    <Section
      number={3}
      title="Génération"
      hint="Le serveur convertit l'artwork en points, avec les presets choisis."
    >
      {isRaster ? (
        <div className="bitmap-settings">
          <p className="hint">
            Réglages de l'image : la palette est réduite en CIELAB, le fond peut être
            retiré par couleur, puis les contours sont simplifiés. Toute la génération
            passe par /api/generate.
          </p>
          {engineName ? (
            <p className="hint">
              Moteur actif : <strong>{engineName}</strong>
            </p>
          ) : null}
          <div className="field-grid">
            <label className="field">
              <span>Nombre de couleurs</span>
              <input
                type="number"
                min={BITMAP_LIMITS.maxColors.min}
                max={BITMAP_LIMITS.maxColors.max}
                step={1}
                value={bitmapSettings.maxColors}
                onChange={(event) =>
                  onBitmapSettings(
                    normalizeBitmapSettings({
                      ...bitmapSettings,
                      maxColors: Number(event.target.value),
                    }),
                  )
                }
              />
            </label>
            <label className="field">
              <span>Largeur cible (mm)</span>
              <input
                type="number"
                min={BITMAP_LIMITS.targetWidthMm.min}
                max={BITMAP_LIMITS.targetWidthMm.max}
                step={1}
                value={bitmapSettings.targetWidthMm}
                onChange={(event) =>
                  onBitmapSettings(
                    normalizeBitmapSettings({
                      ...bitmapSettings,
                      targetWidthMm: Number(event.target.value),
                    }),
                  )
                }
              />
            </label>
            <label className="field">
              <span>Simplification</span>
              <select
                value={bitmapSettings.simplifyMm}
                onChange={(event) =>
                  onBitmapSettings(
                    normalizeBitmapSettings({
                      ...bitmapSettings,
                      simplifyMm: Number(event.target.value),
                    }),
                  )
                }
              >
                {BITMAP_SIMPLIFY_OPTIONS.map((option) => (
                  <option key={option.value} value={option.value}>
                    {option.label}
                  </option>
                ))}
              </select>
            </label>
            <label className="field">
              <span>Fond</span>
              <select
                value={bitmapSettings.backgroundMode}
                onChange={(event) =>
                  onBitmapSettings(
                    normalizeBitmapSettings({
                      ...bitmapSettings,
                      backgroundMode: event.target.value as BitmapSettings["backgroundMode"],
                    }),
                  )
                }
              >
                {BITMAP_BACKGROUND_MODES.map((option) => (
                  <option key={option.value} value={option.value}>
                    {option.label}
                  </option>
                ))}
              </select>
            </label>
            {bitmapSettings.backgroundMode === "color" ? (
              <label className="field">
                <span>Couleur du fond</span>
                <input
                  type="color"
                  value={bitmapSettings.backgroundColor}
                  onChange={(event) =>
                    onBitmapSettings(
                      normalizeBitmapSettings({
                        ...bitmapSettings,
                        backgroundColor: event.target.value,
                      }),
                    )
                  }
                />
              </label>
            ) : null}
            <label className="field">
              <span>Tolérance du fond (0–60)</span>
              <input
                type="number"
                min={BITMAP_LIMITS.backgroundTolerance.min}
                max={BITMAP_LIMITS.backgroundTolerance.max}
                step={1}
                value={bitmapSettings.backgroundTolerance}
                onChange={(event) =>
                  onBitmapSettings(
                    normalizeBitmapSettings({
                      ...bitmapSettings,
                      backgroundTolerance: Number(event.target.value),
                    }),
                  )
                }
              />
            </label>
            <label className="field">
              <span>Portée du fond</span>
              <select
                value={bitmapSettings.backgroundScope}
                onChange={(event) =>
                  onBitmapSettings(
                    normalizeBitmapSettings({
                      ...bitmapSettings,
                      backgroundScope: event.target.value as BitmapSettings["backgroundScope"],
                    }),
                  )
                }
              >
                {BITMAP_BACKGROUND_SCOPES.map((option) => (
                  <option key={option.value} value={option.value}>
                    {option.label}
                  </option>
                ))}
              </select>
            </label>
            <label className="field">
              <span>Couleurs exclues (#rrggbb, virgules)</span>
              <input
                type="text"
                placeholder="#ddaacc, #336699"
                value={bitmapSettings.excludeColors}
                onChange={(event) =>
                  onBitmapSettings(
                    normalizeBitmapSettings({
                      ...bitmapSettings,
                      excludeColors: event.target.value,
                    }),
                  )
                }
              />
            </label>
          </div>
        </div>
      ) : null}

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

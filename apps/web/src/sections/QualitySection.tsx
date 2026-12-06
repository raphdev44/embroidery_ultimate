import Section from "./Section";
import { correctableRule } from "../state";
import type { QualityReport, RuleResult } from "../types";

interface Props {
  quality: QualityReport | null;
  highlight: number[];
  busy: boolean;
  onHighlight: (indices: number[]) => void;
  onCorrect: (rule: RuleResult) => void;
  onOptimize: () => void;
  optimizeBusy: boolean;
  optimizeMessage: string | null;
}

function badge(rule: RuleResult): { text: string; className: string } {
  if (!rule.applicable) return { text: "N/A", className: "badge neutral" };
  if (rule.ok) return { text: "OK", className: "badge ok" };
  return { text: "KO", className: rule.severity === "critique" ? "badge danger" : "badge warn" };
}

export default function QualitySection({
  quality,
  highlight,
  busy,
  onHighlight,
  onCorrect,
  onOptimize,
  optimizeBusy,
  optimizeMessage,
}: Props) {
  return (
    <Section
      number={5}
      title="Qualité"
      hint="Onze règles expliquées en français. Seul le dépassement de cadre (T9) bloque l'export."
    >
      {!quality ? (
        <p className="hint">Aucun motif à contrôler.</p>
      ) : (
        <>
          <p className={quality.ok ? "alert success" : "alert warning"}>
            {quality.ok
              ? "Toutes les règles passent."
              : `${quality.failed_count} règle(s) à surveiller${
                  quality.blocking ? " — dont une bloquante pour l'export." : "."
                }`}
          </p>
          {quality.blocking && quality.blocking_message ? (
            <p className="alert error" role="alert">
              {quality.blocking_message}
            </p>
          ) : null}

          <div className="actions">
            <button
              type="button"
              className="secondary"
              disabled={optimizeBusy || quality.blocking}
              onClick={onOptimize}
            >
              {optimizeBusy ? "Optimisation…" : "Optimiser le motif"}
            </button>
          </div>
          <p className="hint">
            Fusionne les points colinéaires, nettoie les sauts et coupes inutiles et
            réordonne les objets d'une même couleur pour réduire le temps machine.
          </p>
          {optimizeMessage ? <p className="alert success">{optimizeMessage}</p> : null}

          <ul className="rules">
            {quality.results.map((rule) => {
              const state = badge(rule);
              const isHighlighted =
                rule.stitch_indices.length > 0 &&
                rule.stitch_indices.every((index) => highlight.includes(index));
              return (
                <li
                  key={rule.id}
                  className={`rule${isHighlighted ? " selected" : ""}${
                    rule.ok ? "" : " failed"
                  }`}
                >
                  <button
                    type="button"
                    className="rule-main"
                    onClick={() => onHighlight(rule.stitch_indices)}
                    disabled={rule.stitch_indices.length === 0}
                    title={
                      rule.stitch_indices.length > 0
                        ? "Surligner les points concernés"
                        : "Aucun point précis à surligner"
                    }
                  >
                    <span className={state.className}>{state.text}</span>
                    <span className="rule-id">{rule.id}</span>
                    <span className="rule-label">{rule.label}</span>
                    <span className="rule-message">{rule.message}</span>
                  </button>
                  {!rule.ok && rule.applicable ? (
                    <div className="rule-detail">
                      {rule.observed ? <p>Observé : {rule.observed}</p> : null}
                      {rule.threshold ? <p>Seuil : {rule.threshold}</p> : null}
                      <p>{rule.recommendation}</p>
                      {correctableRule(rule) ? (
                        <button
                          type="button"
                          className="secondary small"
                          disabled={busy}
                          onClick={() => onCorrect(rule)}
                        >
                          {busy ? "Correction…" : "Corriger automatiquement"}
                        </button>
                      ) : (
                        <p className="hint">Pas de correction automatique pour cette règle.</p>
                      )}
                    </div>
                  ) : null}
                </li>
              );
            })}
          </ul>
        </>
      )}
    </Section>
  );
}

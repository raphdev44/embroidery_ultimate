import PatternCanvas from "./PatternCanvas";
import Section from "./Section";
import { indicatorRows, type HoopView, type PreviewMode } from "../state";
import type { MotifPayload } from "../types";

interface Props {
  payload: MotifPayload | null;
  hoop: HoopView;
  highlight: number[];
  previewMode: PreviewMode;
  onPreviewModeChange: (mode: PreviewMode) => void;
  /** Étire le canvas sur toute la hauteur disponible. */
  fill?: boolean;
  /** Masque le tableau d'indicateurs (déjà résumé dans l'inspecteur). */
  showIndicators?: boolean;
}

export default function PatternSection({
  payload,
  hoop,
  highlight,
  previewMode,
  onPreviewModeChange,
  fill = false,
  showIndicators = true,
}: Props) {
  return (
    <Section
      number={4}
      title="Motif"
      hint="Rapide pour la géométrie et l'ordre de piquage, réaliste pour juger le rendu final. Cliquez une alerte pour surligner les points concernés."
      collapsible={false}
      fill={fill}
    >
      <div className={`pattern-layout${showIndicators ? "" : " pattern-solo"}`}>
        <PatternCanvas
          motif={payload?.motif ?? null}
          hoop={hoop}
          highlight={highlight}
          assignment={payload?.assignment}
          fabric={payload?.fabric}
          previewMode={previewMode}
          onPreviewModeChange={onPreviewModeChange}
          ariaLabel="Aperçu du motif de broderie"
        />
        {showIndicators ? (
          payload ? (
            <aside className="indicators">
              <table>
                <tbody>
                  {indicatorRows(payload.indicators).map((row) => (
                    <tr key={row.label}>
                      <th scope="row">{row.label}</th>
                      <td>{row.value}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
              {payload.indicators.colors.length > 0 ? (
                <div className="colors">
                  <h3>Fil par couleur</h3>
                  <ul>
                    {payload.indicators.colors.map((color) => (
                      <li key={color.color_index}>
                        <strong>{color.label}</strong>
                        <span>{color.stitch_count} points</span>
                        <span>{(color.thread_mm / 1000).toFixed(2).replace(".", ",")} m</span>
                      </li>
                    ))}
                  </ul>
                </div>
              ) : null}
            </aside>
          ) : (
            <p className="hint">Aucun motif : générez-en un ou chargez la démonstration.</p>
          )
        ) : null}
      </div>
    </Section>
  );
}

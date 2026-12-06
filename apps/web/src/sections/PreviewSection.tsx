import { useEffect } from "react";

import PatternCanvas from "./PatternCanvas";
import Section from "./Section";
import { advance, nextIndex, progress, type SimulationState } from "../simulation";
import type { HoopView, PreviewMode } from "../state";
import type { MotifPayload } from "../types";

interface Props {
  payload: MotifPayload | null;
  hoop: HoopView;
  previewMode: PreviewMode;
  onPreviewModeChange: (mode: PreviewMode) => void;
  simulation: SimulationState;
  onSimulation: (state: SimulationState) => void;
}

export default function PreviewSection({
  payload,
  hoop,
  previewMode,
  onPreviewModeChange,
  simulation,
  onSimulation,
}: Props) {
  const total = payload?.motif.stitches.length ?? 0;

  // Lecture : avance selon la vitesse, s'arrête à la fin.
  useEffect(() => {
    if (!simulation.playing || total === 0) return;
    let frame = 0;
    let last = performance.now();
    const tick = (now: number) => {
      const dt = now - last;
      last = now;
      onSimulation({
        ...simulation,
        index: advance(simulation.index, total, simulation.speed, dt),
        playing: advance(simulation.index, total, simulation.speed, dt) < total,
      });
      frame = requestAnimationFrame(tick);
    };
    frame = requestAnimationFrame(tick);
    return () => cancelAnimationFrame(frame);
  }, [simulation, total, onSimulation]);

  const ratio = progress(simulation.index, total);

  return (
    <Section
      number={6}
      title="Aperçu & simulation"
      hint="Tissu du preset en aperçu réaliste, lecture point à point à vitesse réglable."
      collapsible={false}
      fill
    >
      <PatternCanvas
        motif={payload?.motif ?? null}
        hoop={hoop}
        visibleCount={simulation.index}
        assignment={payload?.assignment}
        fabric={payload?.fabric}
        previewMode={previewMode}
        onPreviewModeChange={onPreviewModeChange}
        ariaLabel="Simulation de la broderie sur le tissu"
      />

      {payload ? (
        <>
          <div className="simulation-controls">
            <button
              type="button"
              className="primary small"
              onClick={() => {
                if (simulation.index >= total) {
                  onSimulation({ ...simulation, index: 0, playing: true });
                } else {
                  onSimulation({ ...simulation, playing: !simulation.playing });
                }
              }}
              disabled={total === 0}
            >
              {simulation.playing ? "Pause" : "Lecture"}
            </button>
            <button
              type="button"
              className="secondary small"
              disabled={total === 0}
              onClick={() => onSimulation({ ...simulation, index: nextIndex(simulation.index, total, -10) })}
            >
              − 10 points
            </button>
            <button
              type="button"
              className="secondary small"
              disabled={total === 0}
              onClick={() => onSimulation({ ...simulation, index: nextIndex(simulation.index, total, 10) })}
            >
              + 10 points
            </button>
            <button
              type="button"
              className="link"
              disabled={total === 0}
              onClick={() => onSimulation({ ...simulation, index: 0, playing: false })}
            >
              Revenir au début
            </button>
            <label className="field inline">
              <span>Vitesse : {simulation.speed} points/s</span>
              <input
                type="range"
                min={10}
                max={800}
                step={10}
                value={simulation.speed}
                onChange={(event) =>
                  onSimulation({ ...simulation, speed: Number(event.target.value) })
                }
              />
            </label>
          </div>

          <div className="progress-wrapper">
            <div
              className="progress"
              role="progressbar"
              aria-valuemin={0}
              aria-valuemax={total}
              aria-valuenow={simulation.index}
            >
              <div style={{ width: `${(ratio * 100).toFixed(2)}%` }} />
            </div>
            <p className="hint">
              Point {simulation.index} sur {total} · tissu {payload.fabric.name}
            </p>
          </div>
        </>
      ) : (
        <p className="hint">Aucun motif à simuler.</p>
      )}
    </Section>
  );
}

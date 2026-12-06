// Logique pure de la lecture simulée (testée par vitest).

export interface SimulationState {
  index: number;
  playing: boolean;
  /** Vitesse en points par seconde. */
  speed: number;
}

export const INITIAL_SIMULATION: SimulationState = {
  index: 0,
  playing: false,
  speed: 120,
};

/** Borne l'index dans [0, total]. */
export function clampIndex(index: number, total: number): number {
  if (!Number.isFinite(index)) return 0;
  return Math.max(0, Math.min(total, Math.round(index)));
}

/** Avance ou recule de `step` points (pas de ±10 imposé par l'interface). */
export function nextIndex(index: number, total: number, step: number): number {
  return clampIndex(index + step, total);
}

/** Index après `dtMs` à la vitesse courante. */
export function advance(
  index: number,
  total: number,
  pointsPerSecond: number,
  dtMs: number,
): number {
  if (pointsPerSecond <= 0) return clampIndex(index, total);
  return clampIndex(index + (pointsPerSecond * dtMs) / 1000, total);
}

/** Progression 0 → 1. */
export function progress(index: number, total: number): number {
  if (total <= 0) return 0;
  return Math.min(1, Math.max(0, index / total));
}

// État de l'atelier de composition : opérations pures, testables, sans React.

import type {
  ComposeElement,
  ComposeElementWire,
  ElementKindPayload,
  Motif,
  Placement,
} from "./types";

export const MAX_COLORS = 8;

let counter = 0;

/** Identifiant local d'élément (jamais envoyé au serveur). */
export function elementId(): string {
  counter += 1;
  return `el-${counter}`;
}

/** Remet le compteur à zéro (tests uniquement). */
export function resetElementIds(): void {
  counter = 0;
}

export function defaultPlacement(): Placement {
  return { x: 0, y: 0, scale: 1, rotation_deg: 0, mirror_x: false, mirror_y: false };
}

export type ShapeType = "rectangle" | "ellipse" | "star" | "frame" | "line";

export function createShapeElement(type: ShapeType, colorIndex = 0): ComposeElement {
  const kind: ElementKindPayload =
    type === "rectangle"
      ? { type, width_mm: 30, height_mm: 18 }
      : type === "ellipse"
        ? { type, width_mm: 30, height_mm: 18 }
        : type === "star"
          ? { type, outer_mm: 22, inner_ratio: 0.45, points: 5 }
          : type === "frame"
            ? { type, width_mm: 40, height_mm: 24, thickness_mm: 2 }
            : { type: "line", length_mm: 20 };
  return { id: elementId(), color_index: colorIndex, placement: defaultPlacement(), kind };
}

export function createTextElement(
  text = "BRODERIE",
  colorIndex = 0,
  heightMm = 12,
): ComposeElement {
  return {
    id: elementId(),
    color_index: colorIndex,
    placement: defaultPlacement(),
    kind: {
      type: "text",
      text,
      height_mm: heightMm,
      stroke_width_mm: 1.8,
      letter_spacing_mm: 0.5,
      style: "satin",
    },
  };
}

export function createMotifElement(motif: Motif, colorIndex = 0): ComposeElement {
  return {
    id: elementId(),
    color_index: colorIndex,
    placement: defaultPlacement(),
    kind: { type: "motif", motif },
  };
}

/** Couleur la moins utilisée, pour ne pas empiler les changements de fil. */
export function nextColorIndex(elements: ComposeElement[]): number {
  const counts = new Array<number>(MAX_COLORS).fill(0);
  for (const element of elements) {
    const index = Math.max(0, Math.min(MAX_COLORS - 1, Math.round(element.color_index)));
    counts[index] += 1;
  }
  let best = 0;
  for (let index = 1; index < counts.length; index += 1) {
    if (counts[index] < counts[best]) best = index;
  }
  return best;
}

export function addElement(elements: ComposeElement[], element: ComposeElement): ComposeElement[] {
  return [...elements, element];
}

export function removeElement(elements: ComposeElement[], id: string): ComposeElement[] {
  return elements.filter((element) => element.id !== id);
}

export function updateElement(
  elements: ComposeElement[],
  id: string,
  update: (element: ComposeElement) => ComposeElement,
): ComposeElement[] {
  return elements.map((element) => (element.id === id ? update(element) : element));
}

export function patchPlacement(
  elements: ComposeElement[],
  id: string,
  patch: Partial<Placement>,
): ComposeElement[] {
  return updateElement(elements, id, (element) => ({
    ...element,
    placement: { ...element.placement, ...patch },
  }));
}

export function patchKind(
  elements: ComposeElement[],
  id: string,
  patch: Partial<ElementKindPayload>,
): ComposeElement[] {
  return updateElement(elements, id, (element) => ({
    ...element,
    kind: { ...element.kind, ...patch } as ElementKindPayload,
  }));
}

export function setColor(
  elements: ComposeElement[],
  id: string,
  colorIndex: number,
): ComposeElement[] {
  const clamped = Math.max(0, Math.min(MAX_COLORS - 1, Math.round(colorIndex)));
  return updateElement(elements, id, (element) => ({ ...element, color_index: clamped }));
}

/** Duplique un élément juste au-dessus, décalé de 5 mm pour rester visible. */
export function duplicateElement(
  elements: ComposeElement[],
  id: string,
): ComposeElement[] {
  const index = elements.findIndex((element) => element.id === id);
  if (index < 0) return elements;
  const source = elements[index];
  const copy: ComposeElement = {
    ...source,
    id: elementId(),
    placement: { ...source.placement, x: source.placement.x + 5, y: source.placement.y + 5 },
  };
  return [...elements.slice(0, index + 1), copy, ...elements.slice(index + 1)];
}

/** Déplace un élément dans l'ordre de composition (-1 = plus bas, +1 = plus haut). */
export function moveElement(
  elements: ComposeElement[],
  id: string,
  delta: number,
): ComposeElement[] {
  const index = elements.findIndex((element) => element.id === id);
  if (index < 0) return elements;
  const target = Math.max(0, Math.min(elements.length - 1, index + delta));
  if (target === index) return elements;
  const next = [...elements];
  const [element] = next.splice(index, 1);
  next.splice(target, 0, element);
  return next;
}

const SHAPE_LABELS: Record<ShapeType, string> = {
  rectangle: "Rectangle",
  ellipse: "Ellipse",
  star: "Étoile",
  frame: "Cadre",
  line: "Ligne",
};

export function elementLabel(element: ComposeElement): string {
  const kind = element.kind;
  if (kind.type === "text") {
    const text = kind.text.trim() || "Texte vide";
    return `« ${text.length > 18 ? `${text.slice(0, 17)}…` : text} »`;
  }
  if (kind.type === "motif") {
    return kind.motif.name || "Motif importé";
  }
  return SHAPE_LABELS[kind.type];
}

function mm(value: number): string {
  return `${value.toFixed(1).replace(".", ",")} mm`;
}

export function elementDetails(element: ComposeElement): string {
  const kind = element.kind;
  if (kind.type === "rectangle" || kind.type === "ellipse") {
    return `${mm(kind.width_mm)} × ${mm(kind.height_mm)}`;
  }
  if (kind.type === "star") {
    return `${kind.points} branches · ${mm(kind.outer_mm)}`;
  }
  if (kind.type === "frame") {
    return `${mm(kind.width_mm)} × ${mm(kind.height_mm)} · trait ${mm(kind.thickness_mm)}`;
  }
  if (kind.type === "line") {
    return mm(kind.length_mm);
  }
  if (kind.type === "text") {
    return `${mm(kind.height_mm)} · ${kind.style === "run" ? "liaison" : "satin"}`;
  }
  return `${kind.motif.stitches.length} points`;
}

/** Convertit l'état local au contrat JSON de `/api/compose`. */
export function toWireElements(elements: ComposeElement[]): ComposeElementWire[] {
  return elements.map((element) => {
    const { id: _id, kind, placement, color_index } = element;
    return { ...kind, placement, color_index } as ComposeElementWire;
  });
}

/** Libellé de couleur fourni par l'API, sinon repli neutre. */
export function colorLabel(element: { color_index: number }, labels: string[]): string {
  return labels[element.color_index] ?? `Couleur ${element.color_index + 1}`;
}

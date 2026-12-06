import { beforeEach, describe, expect, it } from "vitest";

import {
  addElement,
  createMotifElement,
  createShapeElement,
  createTextElement,
  duplicateElement,
  elementDetails,
  elementLabel,
  moveElement,
  nextColorIndex,
  patchPlacement,
  removeElement,
  resetElementIds,
  setColor,
  toWireElements,
} from "./composition";
import type { Motif } from "./types";

function motif(): Motif {
  return {
    name: "Fleur",
    width_mm: 20,
    height_mm: 20,
    area_mm2: 100,
    metadata_complete: true,
    stitches: [],
  };
}

beforeEach(() => {
  resetElementIds();
});

describe("création d'éléments", () => {
  it("crée formes, textes et motifs avec des identifiants uniques", () => {
    const rectangle = createShapeElement("rectangle", 1);
    const ellipse = createShapeElement("ellipse");
    const text = createTextElement("ABC", 2);
    const placed = createMotifElement(motif());

    expect(rectangle.kind.type).toBe("rectangle");
    expect(ellipse.kind.type).toBe("ellipse");
    expect(text.kind.type).toBe("text");
    expect(placed.kind.type).toBe("motif");

    const ids = [rectangle.id, ellipse.id, text.id, placed.id];
    expect(new Set(ids).size).toBe(4);
    expect(rectangle.color_index).toBe(1);
    expect(rectangle.placement.scale).toBe(1);
  });

  it("nomme et détaille les éléments pour la liste", () => {
    const text = createTextElement("Broderie", 0, 14);
    expect(elementLabel(text)).toContain("Broderie");
    expect(elementDetails(text)).toContain("14,0 mm");

    const star = createShapeElement("star");
    expect(elementLabel(star)).toBe("Étoile");
    expect(elementDetails(star)).toContain("5 branches");

    const imported = createMotifElement(motif());
    expect(elementLabel(imported)).toBe("Fleur");
    expect(elementDetails(imported)).toContain("0 points");
  });
});

describe("opérations sur la liste", () => {
  it("ajoute, retire et déplace", () => {
    const a = createShapeElement("rectangle");
    const b = createShapeElement("ellipse");
    let list = addElement(addElement([], a), b);
    expect(list.map((element) => element.id)).toEqual([a.id, b.id]);

    list = moveElement(list, a.id, 1);
    expect(list.map((element) => element.id)).toEqual([b.id, a.id]);

    list = removeElement(list, b.id);
    expect(list.map((element) => element.id)).toEqual([a.id]);
  });

  it("duplique avec un décalage visible et un nouvel identifiant", () => {
    const original = createShapeElement("frame");
    const list = duplicateElement([original], original.id);
    expect(list).toHaveLength(2);
    expect(list[1].id).not.toBe(original.id);
    expect(list[1].placement.x).toBe(original.placement.x + 5);
  });

  it("modifie le placement et la couleur", () => {
    const element = createShapeElement("line");
    let list = patchPlacement([element], element.id, { x: 12, rotation_deg: 45 });
    list = setColor(list, element.id, 99);
    expect(list[0].placement.x).toBe(12);
    expect(list[0].placement.rotation_deg).toBe(45);
    expect(list[0].color_index).toBe(7);
  });
});

describe("couleurs et contrat API", () => {
  it("choisit la couleur la moins utilisée", () => {
    const list = [
      createShapeElement("rectangle", 0),
      createShapeElement("ellipse", 0),
      createShapeElement("star", 1),
    ];
    expect(nextColorIndex([])).toBe(0);
    expect(nextColorIndex(list)).toBe(2);
  });

  it("aplatit le type d'élément et retire l'identifiant d'interface", () => {
    const text = createTextElement("AB", 3);
    const [wire] = toWireElements([text]);
    expect(wire).toMatchObject({ type: "text", text: "AB", color_index: 3 });
    expect(wire).not.toHaveProperty("id");
    expect(wire.placement).toEqual(text.placement);
  });
});

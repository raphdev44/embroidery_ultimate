"""Import / export JSON d'un motif (pour la sortie du dispositif / fixtures)."""

from __future__ import annotations

import json
from dataclasses import asdict

from .model import Motif, Stitch


def motif_to_dict(m: Motif) -> dict:
    return {
        "name": m.name,
        "width_mm": m.width_mm,
        "height_mm": m.height_mm,
        "area_mm2": m.area_mm2,
        "stitches": [asdict(s) for s in m.stitches],
    }


def motif_from_dict(d: dict) -> Motif:
    stitches = [Stitch(**s) for s in d.get("stitches", [])]
    return Motif(
        name=d.get("name", "motif"),
        width_mm=d.get("width_mm", 0.0),
        height_mm=d.get("height_mm", 0.0),
        area_mm2=d.get("area_mm2", 0.0),
        stitches=stitches,
    )


def motif_dump(m: Motif, path: str) -> None:
    with open(path, "w", encoding="utf-8") as fh:
        json.dump(motif_to_dict(m), fh, indent=2, ensure_ascii=False)


def motif_load(path: str) -> Motif:
    with open(path, "r", encoding="utf-8") as fh:
        return motif_from_dict(json.load(fh))

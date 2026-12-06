"""Import / export JSON d'un motif (pour la sortie du dispositif / fixtures)."""

from __future__ import annotations

import json
from dataclasses import asdict

from .model import Motif, Stitch, StitchType


def _stitch_to_dict(s: Stitch) -> dict:
    data = asdict(s)
    data["stitch_type"] = s.stitch_type.value
    return data


def _stitch_from_dict(d: dict) -> Stitch:
    data = dict(d)
    stitch_type = data.get("stitch_type", StitchType.RUN.value)
    if isinstance(stitch_type, str):
        data["stitch_type"] = StitchType(stitch_type)
    return Stitch(**data)


def motif_to_dict(m: Motif) -> dict:
    return {
        "name": m.name,
        "width_mm": m.width_mm,
        "height_mm": m.height_mm,
        "area_mm2": m.area_mm2,
        "metadata_complete": m.metadata_complete,
        "stitches": [_stitch_to_dict(s) for s in m.stitches],
    }


def motif_from_dict(d: dict) -> Motif:
    stitches = [_stitch_from_dict(s) for s in d.get("stitches", [])]
    return Motif(
        name=d.get("name", "motif"),
        width_mm=d.get("width_mm", 0.0),
        height_mm=d.get("height_mm", 0.0),
        area_mm2=d.get("area_mm2", 0.0),
        metadata_complete=bool(d.get("metadata_complete", True)),
        stitches=stitches,
    )


def motif_dump(m: Motif, path: str) -> None:
    with open(path, "w", encoding="utf-8") as fh:
        json.dump(motif_to_dict(m), fh, indent=2, ensure_ascii=False)


def motif_load(path: str) -> Motif:
    with open(path, "r", encoding="utf-8") as fh:
        return motif_from_dict(json.load(fh))

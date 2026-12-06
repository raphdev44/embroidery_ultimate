"""Assemblage d'un motif à partir d'objets de points ordonnancés."""

from __future__ import annotations

from .model import Motif, StitchObject
from .sequencing import JUMP_THRESHOLD_MM, sequence_objects


def assemble_motif(
    name: str,
    objects: list[StitchObject],
    area_mm2: float = 0.0,
    jump_threshold: float = JUMP_THRESHOLD_MM,
    optimize: bool = True,
) -> Motif:
    """Ordonnance les objets puis calcule l'encombrement du motif."""
    stitches = sequence_objects(objects, jump_threshold=jump_threshold, optimize=optimize)
    if stitches:
        xs = [s.x for s in stitches]
        ys = [s.y for s in stitches]
        width = max(xs) - min(xs)
        height = max(ys) - min(ys)
    else:
        width = height = 0.0
    return Motif(
        name=name,
        stitches=stitches,
        width_mm=width,
        height_mm=height,
        area_mm2=area_mm2,
    )

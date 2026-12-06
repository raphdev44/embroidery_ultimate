"""Générateur de colonne satin (section 2.1 de la spec technique).

Une colonne est définie par deux rails appariés et une largeur nominale. Les
points sont générés en zigzag : un point sur le rail A, un point sur le rail B,
à chaque pas le long de la colonne.

- pas (densité) : 0,40 mm ;
- compensation traction : fonction dédiée (`compensation.py`) ;
- les rails sont écartés de la compensation (la moitié de chaque côté).
"""

from __future__ import annotations

import math

from .compensation import pull_compensation_for_width
from .geometry import distance, resample_paired_rails
from .model import Point, Stitch, StitchType

SATIN_SPACING_MM = 0.40
SATIN_MIN_WIDTH_MM = 0.8
SATIN_MAX_WIDTH_MM = 5.0


def _expand_pair(a: Point, b: Point, compensation_mm: float) -> tuple[Point, Point]:
    """Écarte les deux rails de ``compensation_mm`` au total."""
    dx, dy = b[0] - a[0], b[1] - a[1]
    norm = math.hypot(dx, dy)
    if norm <= 0 or compensation_mm == 0:
        return a, b
    ux, uy = dx / norm, dy / norm
    half = compensation_mm / 2.0
    return (a[0] - ux * half, a[1] - uy * half), (b[0] + ux * half, b[1] + uy * half)


def generate_satin(
    rail_a: list[Point],
    rail_b: list[Point],
    width_mm: float | None = None,
    spacing: float = SATIN_SPACING_MM,
    color_index: int = 0,
) -> list[Stitch]:
    """Génère une colonne satin en zigzag entre deux rails.

    ``width_mm`` est la largeur nominale ; si elle est omise, la distance
    moyenne entre les rails appariés est utilisée. La compensation traction est
    appliquée aux rails et reportée dans chaque point.
    """
    pairs = resample_paired_rails(rail_a, rail_b, spacing)
    if not pairs:
        return []

    if width_mm is None:
        width_mm = sum(distance(a, b) for a, b in pairs) / len(pairs)
    if width_mm <= 0:
        raise ValueError("la largeur de colonne doit être > 0")

    compensation = pull_compensation_for_width(width_mm)
    stitches: list[Stitch] = []
    for a, b in pairs:
        a2, b2 = _expand_pair(a, b, compensation)
        length = distance(a2, b2)
        for p in (a2, b2):
            stitches.append(
                Stitch(
                    x=p[0],
                    y=p[1],
                    length=length,
                    width=width_mm,
                    spacing=spacing,
                    stitch_type=StitchType.SATIN,
                    color_index=color_index,
                    pull_compensation_mm=compensation,
                )
            )
    return stitches

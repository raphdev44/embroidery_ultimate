"""Sous-couche simplifiée (section 3 de la spec technique).

Règle retenue pour le POC :
- une sous-couche est nécessaire dès qu'une dimension dépasse 5 mm ;
- pour un fill, la sous-couche (tatami) est orientée à 90° du point de
  couverture ;
- l'``edge run`` est la sous-couche par défaut des formes simples (rectangle),
  avec une marge intérieure de 0,4 mm.
"""

from __future__ import annotations

import math

from .geometry import distance, rotate
from .model import Point, Stitch, StitchType

UNDERLAY_MIN_SIZE_MM = 5.0
UNDERLAY_EDGE_MARGIN_MM = 0.4
UNDERLAY_EDGE_STITCH_MM = 2.0
UNDERLAY_FILL_SPACING_MM = 2.0
UNDERLAY_FILL_LENGTH_MM = 3.0


def needs_underlay(width_mm: float, height_mm: float) -> bool:
    """Vrai si la plus grande dimension dépasse 5 mm."""
    return max(width_mm, height_mm) > UNDERLAY_MIN_SIZE_MM


def underlay_angle(cover_angle_deg: float) -> float:
    """Angle d'une sous-couche tatami : 90° par rapport au point de couverture."""
    return (cover_angle_deg + 90.0) % 180.0


def _rect_points(width_mm: float, height_mm: float, margin: float) -> list[Point]:
    """Contour rectangulaire rentré de ``margin``, fermé."""
    left, top = margin, margin
    right, bottom = width_mm - margin, height_mm - margin
    if right <= left or bottom <= top:
        return []
    return [(left, top), (right, top), (right, bottom), (left, bottom), (left, top)]


def _lerp(a: Point, b: Point, t: float) -> Point:
    return (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)


def generate_edge_run_underlay(
    width_mm: float,
    height_mm: float,
    angle_deg: float = 0.0,
    margin: float = UNDERLAY_EDGE_MARGIN_MM,
    color_index: int = 0,
) -> list[Stitch]:
    """Edge run : contour intérieur d'un rectangle, subdivisé en petits points.

    Chaque côté est découpé en pas d'environ ``UNDERLAY_EDGE_STITCH_MM`` (2 mm)
    pour rester dans les longueurs de point acceptables par la machine.
    """
    corners = _rect_points(width_mm, height_mm, margin)
    if not corners:
        return []
    center = (width_mm / 2.0, height_mm / 2.0)
    corners = [rotate(p, angle_deg, center) for p in corners]

    points: list[Point] = [corners[0]]
    for a, b in zip(corners, corners[1:]):
        seg = distance(a, b)
        steps = max(1, int(math.ceil(seg / UNDERLAY_EDGE_STITCH_MM)))
        for k in range(1, steps + 1):
            points.append(_lerp(a, b, k / steps))
    if len(points) > 1 and distance(points[-1], points[0]) < 1e-9:
        points.pop()

    stitches: list[Stitch] = [
        Stitch(
            x=p[0],
            y=p[1],
            length=0.0,
            stitch_type=StitchType.RUN,
            underlayer=True,
            color_index=color_index,
        )
        for p in points
    ]
    for i, stitch in enumerate(stitches):
        nxt = stitches[(i + 1) % len(stitches)]
        stitch.length = distance((stitch.x, stitch.y), (nxt.x, nxt.y))
    return stitches

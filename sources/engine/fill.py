"""Générateur de remplissage tatami (section 2.2 de la spec technique).

Un rectangle est rempli par des rangées parallèles :

- longueur de point 3 mm ;
- espacement des rangées 0,40 mm ;
- décalage « brique » d'un demi-point (1,5 mm) entre deux rangées ;
- sous-couche edge run par défaut (ou tatami à 90° sur demande) lorsque la
  taille dépasse 5 mm.
"""

from __future__ import annotations

import math

from .geometry import distance, rotate
from .model import Point, Stitch, StitchType
from .underlay import (
    UNDERLAY_FILL_LENGTH_MM,
    UNDERLAY_FILL_SPACING_MM,
    generate_edge_run_underlay,
    needs_underlay,
    underlay_angle,
)

FILL_STITCH_LENGTH_MM = 3.0
FILL_SPACING_MM = 0.40


def _rotate_cover(points: list[tuple[float, float]], width: float, height: float, angle: float):
    center = (width / 2.0, height / 2.0)
    return [rotate(p, angle, center) for p in points]


def _lerp(a: Point, b: Point, t: float) -> Point:
    return (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)


def _append_connector(
    stitches: list[Stitch],
    start: Point,
    end: Point,
    color_index: int,
    min_gap: float = 0.5,
    jump_threshold: float = 2.0,
    max_jump: float = 12.0,
) -> None:
    """Ajoute une liaison sous-couche -> couverture (RUN ou jumps découpés)."""
    gap = distance(start, end)
    if gap < min_gap:
        return
    if gap <= jump_threshold:
        stitches.append(
            Stitch(
                x=end[0],
                y=end[1],
                length=gap,
                stitch_type=StitchType.RUN,
                color_index=color_index,
            )
        )
        return
    count = max(1, int(math.ceil(gap / max_jump)))
    segment = gap / count
    for k in range(1, count + 1):
        p = _lerp(start, end, k / count)
        stitches.append(
            Stitch(
                x=p[0],
                y=p[1],
                length=segment,
                jump=segment,
                stitch_type=StitchType.JUMP,
                color_index=color_index,
            )
        )


def generate_fill(
    width_mm: float,
    height_mm: float,
    angle_deg: float = 0.0,
    stitch_length: float = FILL_STITCH_LENGTH_MM,
    spacing: float = FILL_SPACING_MM,
    color_index: int = 0,
    underlay: str = "edge",
) -> list[Stitch]:
    """Génère un fill tatami dans un rectangle.

    ``underlay`` vaut ``"edge"`` (contour, défaut), ``"fill"`` (tatami à 90°)
    ou ``"none"``. La sous-couche n'est ajoutée que si une dimension dépasse
    5 mm.
    """
    if width_mm <= 0 or height_mm <= 0:
        raise ValueError("largeur et hauteur du fill doivent être > 0")
    if stitch_length <= 0 or spacing <= 0:
        raise ValueError("longueur de point et espacement doivent être > 0")

    local: list[tuple[float, float]] = []
    row = 0
    v = 0.0
    while v <= height_mm + 1e-9:
        offset = (row % 2) * (stitch_length / 2.0)
        row_points: list[tuple[float, float]] = []
        u = offset
        while u <= width_mm + 1e-9:
            row_points.append((u, v))
            u += stitch_length
        if row % 2 == 1:
            row_points.reverse()  # parcours serpentin : pas de retour en arrière
        local.extend(row_points)
        v += spacing
        row += 1

    cover_points = _rotate_cover(local, width_mm, height_mm, angle_deg)

    present = underlay != "none" and needs_underlay(width_mm, height_mm)
    stitches: list[Stitch] = []
    if present:
        if underlay == "fill":
            underlay_stitches = generate_fill_underlay(
                width_mm,
                height_mm,
                angle_deg,
                spacing=UNDERLAY_FILL_SPACING_MM,
                stitch_length=UNDERLAY_FILL_LENGTH_MM,
                color_index=color_index,
            )
        else:
            underlay_stitches = generate_edge_run_underlay(
                width_mm, height_mm, angle_deg, color_index=color_index
            )
        stitches.extend(underlay_stitches)

        # Liaison sous-couche -> couverture (point de liaison ou sauts découpés).
        if underlay_stitches and cover_points:
            last = underlay_stitches[-1]
            _append_connector(
                stitches, (last.x, last.y), cover_points[0], color_index=color_index
            )

    for p in cover_points:
        stitches.append(
            Stitch(
                x=p[0],
                y=p[1],
                length=stitch_length,
                spacing=spacing,
                density=spacing,
                stitch_type=StitchType.FILL,
                underlayer=present,
                color_index=color_index,
            )
        )
    return stitches


def generate_fill_underlay(
    width_mm: float,
    height_mm: float,
    cover_angle_deg: float,
    spacing: float = UNDERLAY_FILL_SPACING_MM,
    stitch_length: float = UNDERLAY_FILL_LENGTH_MM,
    color_index: int = 0,
) -> list[Stitch]:
    """Sous-couche tatami à 90° par rapport au fill de couverture."""
    stitches = generate_fill(
        width_mm,
        height_mm,
        angle_deg=underlay_angle(cover_angle_deg),
        stitch_length=stitch_length,
        spacing=spacing,
        color_index=color_index,
        underlay="none",
    )
    for s in stitches:
        s.underlayer = True
    return stitches

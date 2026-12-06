"""Géométrie 2D minimale (stdlib) pour les générateurs de points."""

from __future__ import annotations

import math

Point = tuple[float, float]


def distance(a: Point, b: Point) -> float:
    """Distance euclidienne entre deux points (mm)."""
    return math.hypot(b[0] - a[0], b[1] - a[1])


def _interp(a: Point, b: Point, t: float) -> Point:
    return (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)


def polyline_length(points: list[Point]) -> float:
    """Longueur cumulée d'une polyligne."""
    return sum(distance(points[i], points[i + 1]) for i in range(len(points) - 1))


def rotate(point: Point, angle_deg: float, origin: Point = (0.0, 0.0)) -> Point:
    """Rotation d'un point autour d'une origine."""
    if angle_deg == 0:
        return point
    rad = math.radians(angle_deg)
    c, s = math.cos(rad), math.sin(rad)
    dx, dy = point[0] - origin[0], point[1] - origin[1]
    return (origin[0] + dx * c - dy * s, origin[1] + dx * s + dy * c)


def resample_paired_rails(
    rail_a: list[Point], rail_b: list[Point], spacing: float
) -> list[tuple[Point, Point]]:
    """Ré-échantillonne deux rails appariés à pas constant le long du rail A.

    Les deux polylignes doivent avoir le même nombre de sommets. Chaque point
    renvoyé est une paire (point sur A, point sur B) prise à la même fraction
    de segment. Le pas est exprimé en millimètres.

    Le nombre de couples vaut ``floor(longueur / spacing) + 1`` (bornes
    incluses), ce qui donne des points réguliers et déterministes.
    """
    if spacing <= 0:
        raise ValueError("le pas d'échantillonnage doit être > 0")
    if len(rail_a) != len(rail_b) or len(rail_a) < 2:
        raise ValueError("les rails doivent être deux polylignes de même taille (>= 2)")

    cumulative = [0.0]
    for i in range(len(rail_a) - 1):
        cumulative.append(cumulative[-1] + distance(rail_a[i], rail_a[i + 1]))
    total = cumulative[-1]
    if total <= 0:
        return [(rail_a[0], rail_b[0])]

    n = int(math.floor(total / spacing + 1e-9))
    targets = [min(i * spacing, total) for i in range(n + 1)]
    if total - targets[-1] > 1e-6:
        targets.append(total)

    pairs: list[tuple[Point, Point]] = []
    seg = 0
    for s in targets:
        while seg < len(cumulative) - 2 and cumulative[seg + 1] < s:
            seg += 1
        seg_len = cumulative[seg + 1] - cumulative[seg]
        t = 0.0 if seg_len <= 0 else (s - cumulative[seg]) / seg_len
        t = min(1.0, max(0.0, t))
        pairs.append((_interp(rail_a[seg], rail_a[seg + 1], t), _interp(rail_b[seg], rail_b[seg + 1], t)))
    return pairs

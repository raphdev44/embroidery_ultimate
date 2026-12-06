"""Aperçu vectoriel (SVG) d'un motif de broderie.

Le rendu est volontairement autonome et sans dépendance : quelques tracés SVG
suffisent à visualiser la séquence réelle des points, les couleurs, les
sous-couches, les sauts et les coupes. Il est intégré au dashboard HTML et peut
aussi être exporté seul (``--format svg``).

Conventions de lecture :

- trait plein = point productif (satin / fill / run / zigzag) ;
- trait clair = sous-couche ;
- pointillés orange = saut, pointillés rouges = saut critique (≥ 12,1 mm) ;
- croix rouge = coupe (TRIM) ;
- pastille verte = départ, pastille sombre = fin.
"""

from __future__ import annotations

import html
import math

from .model import Motif, Stitch, StitchType, is_underlay_fill

PALETTE: tuple[str, ...] = (
    "#ef4444",
    "#2563eb",
    "#16a34a",
    "#f59e0b",
    "#a855f7",
    "#0d9488",
    "#db2777",
    "#64748b",
)

COVER_STROKE: dict[StitchType, float] = {
    StitchType.SATIN: 1.5,
    StitchType.FILL: 1.0,
    StitchType.RUN: 1.0,
    StitchType.ZIGZAG: 1.2,
}

INK = "#0f172a"
MUTED = "#64748b"
GRID = "#e8edf4"
FABRIC = "#fbfdff"
JUMP = "#f59e0b"
CRITICAL = "#dc2626"
TRIM = "#b91c1c"
UNDERLAY = "#94a3b8"


def color_for(color_index: int) -> str:
    """Couleur d'affichage stable pour un index de fil."""
    return PALETTE[color_index % len(PALETTE)]


def _f(value: float) -> str:
    return f"{value:.2f}".rstrip("0").rstrip(".")


def _fr(value: float, digits: int = 1) -> str:
    return f"{value:.{digits}f}".replace(".", ",")


def _segments(
    motif: Motif,
) -> tuple[
    dict[tuple[int, StitchType], list[tuple[float, float, float, float]]],
    dict[int, list[tuple[float, float, float, float]]],
    list[tuple[float, float, float, float]],
    list[tuple[float, float, float, float]],
    list[tuple[float, float]],
    Stitch | None,
    Stitch | None,
]:
    """Répartit les segments en couches de dessin."""
    cover: dict[tuple[int, StitchType], list[tuple[float, float, float, float]]] = {}
    underlay: dict[int, list[tuple[float, float, float, float]]] = {}
    jumps: list[tuple[float, float, float, float]] = []
    critical: list[tuple[float, float, float, float]] = []
    trims: list[tuple[float, float]] = []
    previous: Stitch | None = None
    first: Stitch | None = None

    for stitch in motif.stitches:
        kind = stitch.stitch_type
        if kind is StitchType.TRIM:
            trims.append((stitch.x, stitch.y))
            previous = None
            continue

        if first is None and kind is not StitchType.JUMP:
            first = stitch

        if kind is StitchType.JUMP:
            if previous is not None:
                span = math.hypot(stitch.x - previous.x, stitch.y - previous.y)
                length = max(span, stitch.jump)
                target = critical if length >= 12.1 else jumps
                target.append((previous.x, previous.y, stitch.x, stitch.y))
            previous = stitch
            continue

        if previous is not None:
            if math.hypot(stitch.x - previous.x, stitch.y - previous.y) > 1e-6:
                segment = (previous.x, previous.y, stitch.x, stitch.y)
                if is_underlay_fill(stitch) or (
                    stitch.underlayer and kind is StitchType.RUN
                ):
                    underlay.setdefault(stitch.color_index, []).append(segment)
                else:
                    cover.setdefault((stitch.color_index, kind), []).append(segment)
        previous = stitch

    return cover, underlay, jumps, critical, trims, first, previous


def _bounds(motif: Motif) -> tuple[float, float, float, float]:
    points = [
        (s.x, s.y)
        for s in motif.stitches
        if s.stitch_type is not StitchType.TRIM
    ]
    if not points:
        width = max(motif.width_mm, 1.0)
        height = max(motif.height_mm, 1.0)
        return (0.0, 0.0, width, height)
    xs = [p[0] for p in points]
    ys = [p[1] for p in points]
    min_x, max_x = min(xs), max(xs)
    min_y, max_y = min(ys), max(ys)
    if max_x - min_x < 1e-6:
        min_x -= 0.5
        max_x += 0.5
    if max_y - min_y < 1e-6:
        min_y -= 0.5
        max_y += 0.5
    return (min_x, min_y, max_x, max_y)


def _path(
    segments: list[tuple[float, float, float, float]],
    tx,
    ty,
) -> str:
    return "".join(
        f"M{_f(tx(x1))} {_f(ty(y1))}L{_f(tx(x2))} {_f(ty(y2))}"
        for x1, y1, x2, y2 in segments
    )


def _scale_bar(scale: float) -> tuple[float, str]:
    for length in (1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0):
        if 34.0 <= length * scale <= 130.0:
            return (length, f"{length:g} mm")
    length = 10.0
    return (length, f"{length:g} mm")


def build_motif_svg(
    motif: Motif,
    width: int = 760,
    max_height: int = 560,
) -> str:
    """Construit un SVG autonome représentant la séquence de points."""
    min_x, min_y, max_x, max_y = _bounds(motif)
    span_x = max(max_x - min_x, 1.0)
    span_y = max(max_y - min_y, 1.0)

    pad = 22.0
    footer = 30.0
    avail_w = max(120.0, width - 2 * pad)
    avail_h = max(120.0, max_height - 2 * pad - footer)
    scale = min(avail_w / span_x, avail_h / span_y)

    draw_w = span_x * scale
    draw_h = span_y * scale
    canvas_w = width
    canvas_h = draw_h + 2 * pad + footer
    offset_x = pad + (avail_w - draw_w) / 2.0
    offset_y = pad

    def tx(value: float) -> float:
        return offset_x + (value - min_x) * scale

    def ty(value: float) -> float:
        return offset_y + (max_y - value) * scale

    cover, underlay, jumps, critical, trims, first, last = _segments(motif)
    title = html.escape(f"Aperçu du motif {motif.name}", quote=True)

    if not cover and not underlay and not jumps and not critical:
        return (
            f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {canvas_w} '
            f'{int(canvas_h)}" role="img" aria-label="{title}">'
            f'<rect width="{canvas_w}" height="{int(canvas_h)}" rx="12" fill="{FABRIC}"/>'
            f'<text x="{canvas_w / 2:.0f}" y="{canvas_h / 2:.0f}" text-anchor="middle" '
            f'font-family="Segoe UI, system-ui, sans-serif" font-size="14" '
            f'fill="{MUTED}">Motif vide — aucun point à afficher</text></svg>'
        )

    # Grille de repère (pas adapté à l'échelle).
    step = 10.0 if span_x >= 40.0 or span_y >= 40.0 else 5.0
    if span_x < 15.0 and span_y < 15.0:
        step = 1.0
    grid: list[str] = []
    start_x = math.ceil(min_x / step) * step
    value = start_x
    while value <= max_x + 1e-6:
        grid.append(
            f'<line x1="{_f(tx(value))}" y1="{_f(ty(min_y))}" '
            f'x2="{_f(tx(value))}" y2="{_f(ty(max_y))}"/>'
        )
        value += step
    start_y = math.ceil(min_y / step) * step
    value = start_y
    while value <= max_y + 1e-6:
        grid.append(
            f'<line x1="{_f(tx(min_x))}" y1="{_f(ty(value))}" '
            f'x2="{_f(tx(max_x))}" y2="{_f(ty(value))}"/>'
        )
        value += step

    parts: list[str] = [
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {canvas_w} '
        f'{int(canvas_h)}" role="img" aria-label="{title}">',
        f"<title>{title}</title>",
        f'<rect width="{canvas_w}" height="{int(canvas_h)}" rx="12" fill="{FABRIC}"/>',
        f'<g stroke="{GRID}" stroke-width="0.6" opacity="0.85">{"".join(grid)}</g>',
    ]

    for color_index, segments in underlay.items():
        d = _path(segments, tx, ty)
        parts.append(
            f'<path d="{d}" fill="none" stroke="{color_for(color_index)}" '
            'stroke-width="1.1" stroke-linecap="round" stroke-linejoin="round" '
            'opacity="0.35"/>'
        )

    for (color_index, kind), segments in sorted(
        cover.items(), key=lambda item: (item[0][0], item[0][1].value)
    ):
        d = _path(segments, tx, ty)
        stroke_width = COVER_STROKE.get(kind, 1.0)
        parts.append(
            f'<path d="{d}" fill="none" stroke="{color_for(color_index)}" '
            f'stroke-width="{stroke_width}" stroke-linecap="round" '
            'stroke-linejoin="round"/>'
        )

    if jumps:
        parts.append(
            f'<path d="{_path(jumps, tx, ty)}" fill="none" stroke="{JUMP}" '
            'stroke-width="1.1" stroke-dasharray="5 4" stroke-linecap="round" '
            'opacity="0.9"/>'
        )
    if critical:
        parts.append(
            f'<path d="{_path(critical, tx, ty)}" fill="none" stroke="{CRITICAL}" '
            'stroke-width="1.3" stroke-dasharray="3 3" stroke-linecap="round"/>'
        )

    markers: list[str] = []
    for x, y in trims:
        if min_x - 1.0 <= x <= max_x + 1.0 and min_y - 1.0 <= y <= max_y + 1.0:
            cx, cy = tx(x), ty(y)
            markers.append(
                f'<path d="M{_f(cx - 3)} {_f(cy - 3)}L{_f(cx + 3)} {_f(cy + 3)}'
                f'M{_f(cx - 3)} {_f(cy + 3)}L{_f(cx + 3)} {_f(cy - 3)}" '
                f'stroke="{TRIM}" stroke-width="1.3" stroke-linecap="round"/>'
            )
    if first is not None:
        markers.append(
            f'<circle cx="{_f(tx(first.x))}" cy="{_f(ty(first.y))}" r="3" '
            f'fill="#16a34a" stroke="#ffffff" stroke-width="1.2"/>'
        )
    if last is not None and last is not first:
        markers.append(
            f'<circle cx="{_f(tx(last.x))}" cy="{_f(ty(last.y))}" r="3" '
            f'fill="{INK}" stroke="#ffffff" stroke-width="1.2"/>'
        )
    if markers:
        parts.append(f"<g>{''.join(markers)}</g>")

    # Barre d'échelle et dimensions, dans le pied de l'aperçu.
    bar_mm, bar_label = _scale_bar(scale)
    bar_px = bar_mm * scale
    bar_y = canvas_h - 12.0
    parts.append(
        f'<g font-family="Segoe UI, system-ui, sans-serif" font-size="11" fill="{MUTED}">'
        f'<line x1="{pad:.0f}" y1="{bar_y:.0f}" x2="{pad + bar_px:.1f}" '
        f'y2="{bar_y:.0f}" stroke="{MUTED}" stroke-width="1.2"/>'
        f'<line x1="{pad:.0f}" y1="{bar_y - 3:.0f}" x2="{pad:.0f}" '
        f'y2="{bar_y + 3:.0f}" stroke="{MUTED}" stroke-width="1.2"/>'
        f'<line x1="{pad + bar_px:.1f}" y1="{bar_y - 3:.0f}" '
        f'x2="{pad + bar_px:.1f}" y2="{bar_y + 3:.0f}" stroke="{MUTED}" stroke-width="1.2"/>'
        f'<text x="{pad + bar_px / 2:.1f}" y="{bar_y - 6:.0f}" text-anchor="middle">{bar_label}</text>'
        f'<text x="{canvas_w - pad:.0f}" y="{bar_y:.0f}" text-anchor="end">'
        f"{_fr(span_x)} × {_fr(span_y)} mm</text>"
        f"</g>"
    )

    parts.append("</svg>")
    return "".join(parts)

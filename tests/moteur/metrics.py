"""Métriques détaillées d'un motif de broderie.

Ce module ne juge pas : il collecte des faits mesurables sur la séquence de
points (volume, couleurs, sauts, coupes, densités, longueurs, temps estimé…).
Les scores de qualité sont calculés dans :mod:`tests.moteur.scoring`.

Les calculs restent volontairement indépendants de la machine : les seuils
Pfaff sont appliqués dans les règles T1–T11 et dans le scoring.
"""

from __future__ import annotations

import math
from dataclasses import dataclass

from .model import Motif, Stitch, StitchType, is_underlay_fill

COVER_TYPES = frozenset({StitchType.SATIN, StitchType.FILL, StitchType.ZIGZAG})
REAL_TYPES = COVER_TYPES | {StitchType.RUN}

# Hypothèses de temps (affichées dans le dashboard, donc assumées et visibles).
MACHINE_SPM = 1050.0
TRIM_OVERHEAD_S = 4.0
COLOR_CHANGE_OVERHEAD_S = 20.0
THREAD_CONSUMPTION_FACTOR = 1.4


@dataclass(frozen=True)
class ColorStats:
    """Statistiques d'un fil (index de couleur)."""

    color_index: int
    label: str
    stitch_count: int
    real_stitch_count: int
    satin_count: int
    fill_count: int
    run_count: int
    jump_count: int
    trim_count: int
    length_mm: float
    sections: int


@dataclass(frozen=True)
class MotifMetrics:
    """Faits mesurés sur un motif."""

    name: str
    width_mm: float
    height_mm: float
    area_mm2: float

    stitch_count: int
    real_stitch_count: int
    run_count: int
    satin_count: int
    fill_count: int
    fill_cover_count: int
    zigzag_count: int
    jump_count: int
    trim_count: int

    color_count: int
    color_changes: int
    sections: int
    colors: tuple[ColorStats, ...]

    jump_total_mm: float
    jump_max_mm: float
    long_jump_count: int
    critical_jump_count: int
    trim_count_per_1000: float
    jump_count_per_1000: float
    suspicious_gap_count: int
    suspicious_gap_mm: float

    total_stitch_length_mm: float
    thread_length_mm: float
    tiny_stitch_count: int
    over_6mm_count: int
    over_9mm_count: int

    satin_width_min_mm: float
    satin_width_avg_mm: float
    satin_width_max_mm: float
    satin_spacing_avg_mm: float
    fill_density_min_mm: float
    fill_density_avg_mm: float
    fill_density_max_mm: float
    pull_comp_deviation_count: int

    cover_stitch_count: int
    cover_with_underlay_count: int
    underlay_stitch_count: int
    underlay_required_count: int
    underlay_compliant_count: int
    underlay_compliance: float
    fill_underlay_ratio: float
    satin_underlay_ratio: float

    density_per_cm2: float
    estimated_time_s: float

    @property
    def real_ratio(self) -> float:
        return self.real_stitch_count / max(1, self.stitch_count)

    @property
    def non_productive_count(self) -> int:
        return self.jump_count + self.trim_count + self.color_changes

    @property
    def estimated_time_min(self) -> float:
        return self.estimated_time_s / 60.0

    @property
    def thread_length_m(self) -> float:
        return self.thread_length_mm / 1000.0


@dataclass
class _ColorAccumulator:
    color_index: int
    stitch_count: int = 0
    real_stitch_count: int = 0
    satin_count: int = 0
    fill_count: int = 0
    run_count: int = 0
    jump_count: int = 0
    trim_count: int = 0
    length_mm: float = 0.0
    sections: int = 0


def _distance(a: tuple[float, float], b: tuple[float, float]) -> float:
    return math.hypot(b[0] - a[0], b[1] - a[1])


def _point(s: Stitch) -> tuple[float, float]:
    return (s.x, s.y)


def _expected_pull_compensation(width_mm: float) -> float:
    if width_mm < 2.0:
        return 0.15
    if width_mm <= 6.0:
        return 0.275
    return 0.40


def _trimmed(values: list[float]) -> tuple[float, float, float]:
    if not values:
        return (0.0, 0.0, 0.0)
    return (min(values), sum(values) / len(values), max(values))


def compute_metrics(motif: Motif) -> MotifMetrics:
    """Calcule toutes les métriques utilisées par le rapport et les scores."""
    stitches = motif.stitches
    count = len(stitches)

    run_count = satin_count = fill_count = zigzag_count = jump_count = trim_count = 0
    real_stitch_count = 0
    real_length_mm = 0.0
    jump_total_mm = 0.0
    jump_max_mm = 0.0
    long_jump_count = 0
    critical_jump_count = 0
    tiny_count = 0
    over_6_count = 0
    over_9_count = 0
    suspicious_gap_count = 0
    suspicious_gap_mm = 0.0
    pull_comp_deviation_count = 0

    satin_widths: list[float] = []
    satin_spacings: list[float] = []
    fill_densities: list[float] = []
    cover_stitch_count = 0
    cover_with_underlay_count = 0
    underlay_stitch_count = 0
    underlay_required_count = 0
    underlay_compliant_count = 0
    fill_underlay_count = 0
    fill_cover_count = 0
    wide_satin_count = 0
    wide_satin_underlaid_count = 0

    colors: dict[int, _ColorAccumulator] = {}
    previous_color: int | None = None
    previous_stitch: Stitch | None = None
    color_changes = 0
    sections = 0

    for index, s in enumerate(stitches):
        stitch_type = s.stitch_type
        is_real = stitch_type in REAL_TYPES
        is_cover = stitch_type in COVER_TYPES

        if s.color_index not in colors:
            colors[s.color_index] = _ColorAccumulator(color_index=s.color_index)
        acc = colors[s.color_index]
        acc.stitch_count += 1
        if is_real:
            acc.real_stitch_count += 1

        if previous_color is None or s.color_index != previous_color:
            color_changes += 1 if previous_color is not None else 0
            sections += 1
            acc.sections += 1
            previous_color = s.color_index

        length_mm = s.length
        if is_real and length_mm <= 0.0 and previous_stitch is not None:
            length_mm = _distance(_point(previous_stitch), _point(s))
        if is_real:
            real_stitch_count += 1
            real_length_mm += max(0.0, length_mm)
            acc.length_mm += max(0.0, length_mm)
            if length_mm < 0.5:
                tiny_count += 1
            if length_mm > 6.0:
                over_6_count += 1
            if length_mm > 9.0:
                over_9_count += 1

        if stitch_type is StitchType.RUN:
            run_count += 1
            acc.run_count += 1
        elif stitch_type is StitchType.SATIN:
            satin_count += 1
            acc.satin_count += 1
            satin_widths.append(s.width)
            if s.width > 0:
                if abs(s.pull_compensation_mm - _expected_pull_compensation(s.width)) > 0.02:
                    pull_comp_deviation_count += 1
            if s.width >= 5.0:
                wide_satin_count += 1
                if s.underlayer:
                    wide_satin_underlaid_count += 1
            if s.spacing > 0:
                satin_spacings.append(s.spacing)
        elif stitch_type is StitchType.FILL:
            fill_count += 1
            acc.fill_count += 1
            if is_underlay_fill(s):
                pass
            else:
                fill_cover_count += 1
                if s.density > 0:
                    fill_densities.append(s.density)
                if s.underlayer:
                    fill_underlay_count += 1
        elif stitch_type is StitchType.ZIGZAG:
            zigzag_count += 1
        elif stitch_type is StitchType.JUMP:
            jump_count += 1
            acc.jump_count += 1
            jump_mm = s.jump
            if jump_mm <= 0:
                jump_mm = s.length
            if jump_mm <= 0 and previous_stitch is not None:
                jump_mm = _distance(_point(previous_stitch), _point(s))
            jump_total_mm += max(0.0, jump_mm)
            jump_max_mm = max(jump_max_mm, jump_mm)
            if jump_mm >= 5.0:
                long_jump_count += 1
            if jump_mm >= 12.1:
                critical_jump_count += 1
        elif stitch_type is StitchType.TRIM:
            trim_count += 1
            acc.trim_count += 1

        if is_cover:
            cover_stitch_count += 1
            if s.underlayer:
                cover_with_underlay_count += 1
            size = max(s.width, s.length)
            if size >= 5.0:
                underlay_required_count += 1
                if s.underlayer:
                    underlay_compliant_count += 1

        if s.underlayer and (
            s.stitch_type is StitchType.RUN or is_underlay_fill(s)
        ):
            underlay_stitch_count += 1

        # Même logique que T5 : un écart > 2 mm représenté en RUN (et non en
        # JUMP) est un déplacement non maîtrisé.
        if (
            motif.metadata_complete
            and previous_stitch is not None
            and previous_stitch.color_index == s.color_index
            and previous_stitch.stitch_type is StitchType.RUN
        ):
            gap = _distance(_point(previous_stitch), _point(s))
            if 2.0 < gap < 12.1 and stitch_type is not StitchType.JUMP:
                suspicious_gap_count += 1
                suspicious_gap_mm += gap

        previous_stitch = s

    width_min, width_avg, width_max = _trimmed(satin_widths)
    density_min, density_avg, density_max = _trimmed(fill_densities)
    satin_spacing_avg = (
        sum(satin_spacings) / len(satin_spacings) if satin_spacings else 0.0
    )

    underlay_compliance = (
        underlay_compliant_count / underlay_required_count
        if underlay_required_count
        else 1.0
    )
    fill_underlay_ratio = (
        fill_underlay_count / fill_cover_count if fill_cover_count else 1.0
    )
    satin_underlay_ratio = (
        wide_satin_underlaid_count / wide_satin_count if wide_satin_count else 1.0
    )

    bounding_area_cm2 = (motif.width_mm * motif.height_mm) / 100.0
    density_per_cm2 = (
        real_stitch_count / bounding_area_cm2 if bounding_area_cm2 > 0 else 0.0
    )

    estimated_time_s = (
        (real_stitch_count + jump_count) / MACHINE_SPM * 60.0
        + trim_count * TRIM_OVERHEAD_S
        + color_changes * COLOR_CHANGE_OVERHEAD_S
    )

    color_stats = tuple(
        ColorStats(
            color_index=acc.color_index,
            label=f"Fil {position + 1}",
            stitch_count=acc.stitch_count,
            real_stitch_count=acc.real_stitch_count,
            satin_count=acc.satin_count,
            fill_count=acc.fill_count,
            run_count=acc.run_count,
            jump_count=acc.jump_count,
            trim_count=acc.trim_count,
            length_mm=acc.length_mm,
            sections=acc.sections,
        )
        for position, acc in enumerate(colors.values())
    )

    return MotifMetrics(
        name=motif.name,
        width_mm=motif.width_mm,
        height_mm=motif.height_mm,
        area_mm2=motif.area_mm2,
        stitch_count=count,
        real_stitch_count=real_stitch_count,
        run_count=run_count,
        satin_count=satin_count,
        fill_count=fill_count,
        fill_cover_count=fill_cover_count,
        zigzag_count=zigzag_count,
        jump_count=jump_count,
        trim_count=trim_count,
        color_count=len(colors),
        color_changes=color_changes,
        sections=sections,
        colors=color_stats,
        jump_total_mm=jump_total_mm,
        jump_max_mm=jump_max_mm,
        long_jump_count=long_jump_count,
        critical_jump_count=critical_jump_count,
        trim_count_per_1000=1000.0 * trim_count / max(1, real_stitch_count),
        jump_count_per_1000=1000.0 * jump_count / max(1, real_stitch_count),
        suspicious_gap_count=suspicious_gap_count,
        suspicious_gap_mm=suspicious_gap_mm,
        total_stitch_length_mm=real_length_mm,
        thread_length_mm=real_length_mm * THREAD_CONSUMPTION_FACTOR,
        tiny_stitch_count=tiny_count,
        over_6mm_count=over_6_count,
        over_9mm_count=over_9_count,
        satin_width_min_mm=width_min,
        satin_width_avg_mm=width_avg,
        satin_width_max_mm=width_max,
        satin_spacing_avg_mm=satin_spacing_avg,
        fill_density_min_mm=density_min,
        fill_density_avg_mm=density_avg,
        fill_density_max_mm=density_max,
        pull_comp_deviation_count=pull_comp_deviation_count,
        cover_stitch_count=cover_stitch_count,
        cover_with_underlay_count=cover_with_underlay_count,
        underlay_stitch_count=underlay_stitch_count,
        underlay_required_count=underlay_required_count,
        underlay_compliant_count=underlay_compliant_count,
        underlay_compliance=underlay_compliance,
        fill_underlay_ratio=fill_underlay_ratio,
        satin_underlay_ratio=satin_underlay_ratio,
        density_per_cm2=density_per_cm2,
        estimated_time_s=estimated_time_s,
    )

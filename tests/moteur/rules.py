"""Règles clés du dispositif de test de motifs (T1–T8).

Chaque règle implémente `apply(motif) -> TestResult` avec les seuils du
cahier des charges provisoire. Seules les règles qui sont vérifiables sur la
structure en mémoire sont implémentées ici ; les calculs raides sont direct
d'après la spécification (ex: T6, T7).
"""

from __future__ import annotations

import math
from typing import Protocol

from .model import Motif, Signal, Stitch, StitchType, TestResult


class TestRule(Protocol):
    test_id: str
    label: str
    threshold: str

    def apply(self, motif: Motif) -> TestResult: ...


def _signal(test_id: str, label: str, observed: str, threshold: str, detail: str = "") -> Signal:
    return Signal(test_id=test_id, label=label, observed=observed, threshold=threshold, detail=detail)


def _recommendation(test_id: str, observed: str, threshold: str) -> str:
    return f"Ajuster {observed} pour qu'il soit dans [{threshold}]."


# ---------------------------------------------------------------------------
# T1 — Longueur de point
# ---------------------------------------------------------------------------
def t1_longueur_point(motif: Motif) -> TestResult:
    """Longueur de point 0,5 – 12,1 mm."""
    problems = []
    for i, s in enumerate(motif.stitches):
        if s.length < 0.5:
            problems.append((i, s.length, "trop_court"))
        elif s.length > 12.1:
            problems.append((i, s.length, "trop_long"))
    if not problems:
        return TestResult(test_id="T1", label="Longueur de point", ok=True)
    ids = ", ".join(f"#{i+1}({l:.2f}mm)" for i, l, _ in problems)
    obs = "; ".join(f"#{i+1} {l:.2f}mm ({cat})" for i, l, cat in problems)
    return TestResult(
        test_id="T1",
        label="Longueur de point",
        ok=False,
        signal=_signal("T1", "Point de longueur hors plage", obs, "0,5–12,1 mm", ids),
    )


# ---------------------------------------------------------------------------
# T2 — Largeur de colonne satin
# ---------------------------------------------------------------------------
def t2_largeur_satin(motif: Motif) -> TestResult:
    """Largeur de colonne satin 0,8 – 5 mm."""
    problems = []
    for i, s in enumerate(motif.stitches):
        if s.stitch_type is StitchType.SATIN and not (0.8 <= s.width <= 5.0):
            problems.append((i, s.width))
    if not problems:
        return TestResult(test_id="T2", label="Largeur de colonne satin", ok=True)
    obs = "; ".join(f"#{i+1} {w:.2f}mm" for i, w in problems)
    detail = " ".join(f"#{i+1} width={w:.2f}mm (hors plage 0,8–5)" for i, w in problems)
    return TestResult(
        test_id="T2",
        label="Largeur de colonne satin",
        ok=False,
        signal=_signal("T2", "Colonne satin hors plage", obs, "0,8–5 mm", detail),
    )


# ---------------------------------------------------------------------------
# T3 — Densité du remplissage (tatami)
# ---------------------------------------------------------------------------
def t3_densite_remplissage(motif: Motif) -> TestResult:
    """Densité du remplissage (tatami) 0,35 – 0,60 mm."""
    problems = []
    for i, s in enumerate(motif.stitches):
        if s.stitch_type is StitchType.FILL and not (0.35 <= s.density <= 0.60):
            problems.append((i, s.density))
    if not problems:
        return TestResult(test_id="T3", label="Densité du remplissage", ok=True)
    obs = "; ".join(f"#{i+1} {d:.2f}mm" for i, d in problems)
    detail = " ".join(f"#{i+1} density={d:.2f}mm (hors 0,35–0,60)" for i, d in problems)
    return TestResult(
        test_id="T3",
        label="Densité du remplissage (tatami)",
        ok=False,
        signal=_signal("T3", "Remplissage de densité hors plage", obs, "0,35–0,60 mm", detail),
    )


# ---------------------------------------------------------------------------
# T4 — Sous-couche (présente si ≥ 5 mm)
# ---------------------------------------------------------------------------
def t4_sous_couche(motif: Motif) -> TestResult:
    """Sous-couche présente si ≥ 5 mm, sinon risque piqué/aplatissement."""
    problems = []
    for i, s in enumerate(motif.stitches):
        size = max(s.width, s.length)
        if size >= 5.0 and not s.underlayer:
            problems.append((i, max(s.width, s.length), s.stitch_type))
    if not problems:
        return TestResult(test_id="T4", label="Sous-couche", ok=True)
    obs = "; ".join(f"#{i+1} {max(s.width,s.length):.2f}mm {s.stitch_type.value}" for i, _, s in problems)
    detail = " ".join(f"#{i+1} type={s.stitch_type.value} taille={max(s.width,s.length):.2f}mm (aucune sous-couche)" for _, _, s in problems)
    return TestResult(
        test_id="T4",
        label="Sous-couche",
        ok=False,
        signal=_signal("T4", "Objet ≥5mm sans sous-couche", obs, "sous-couche présente si ≥5 mm", detail),
    )


# ---------------------------------------------------------------------------
# T5 — Saut de fil
# ---------------------------------------------------------------------------
def t5_saut_de_fil(motif: Motif) -> TestResult:
    """Saut de fil < 2,0 mm (run) / < 12,1 mm (machine)."""
    problems: list[tuple[int, float, str]] = []

    # 1. Sauts de machine trop longs (≥ 12,1 mm) → jump non maîtrisé.
    for i, s in enumerate(motif.stitches):
        if s.stitch_type is StitchType.JUMP and s.jump >= 12.1:
            problems.append((i, s.jump, "jump_long"))

    # 2. Ecarts entre deux objets de la même couleur qui se suivent : si ≥ 2,0
    #    mm et que l'on n'a pas de saut explicite, le fil est traîné (run). On
    #    signale le cas où un gap est traité comme un point, ce qui est un
    #    saut non maîtrisé.
    for i in range(len(motif.stitches) - 1):
        a, b = motif.stitches[i], motif.stitches[i + 1]
        if a.color_index == b.color_index and a.stitch_type is StitchType.RUN:
            gap = math.hypot(b.x - a.x, b.y - a.y)
            if 2.0 <= gap < 12.1 and b.stitch_type is not StitchType.JUMP:
                problems.append((i, gap, "gap_run_as_jump"))

    if not problems:
        return TestResult(test_id="T5", label="Saut de fil", ok=True)
    obs = "; ".join(f"#{i+1} {g:.2f}mm ({cat})" for i, g, cat in problems)
    detail = " ".join(f"#{i+1} gap={g:.2f}mm ({cat})" for i, g, cat in problems)
    return TestResult(
        test_id="T5",
        label="Saut de fil",
        ok=False,
        signal=_signal("T5", "Saut de fil non maîtrisé", obs, "<2,0mm (run) / <12,1mm (machine)", detail),
    )


# ---------------------------------------------------------------------------
# T6 — Compensation traction
# ---------------------------------------------------------------------------
def t6_compensation_traction(motif: Motif) -> TestResult:
    """Compensation traction selon la largeur de colonne."""
    problems = []
    for i, s in enumerate(motif.stitches):
        if s.stitch_type is not StitchType.SATIN or s.width <= 0:
            continue
        w = s.width
        if w < 2.0:
            expected = 0.15
        elif w <= 6.0:
            expected = 0.275  # ±0,025 mm (plage 0,25–0,30)
        else:
            expected = 0.40
        if abs(s.pull_compensation_mm - expected) > 0.02:
            problems.append((i, w, s.pull_compensation_mm, expected))
    if not problems:
        return TestResult(test_id="T6", label="Compensation traction", ok=True)
    obs = "; ".join(f"#{i+1} {w:.2f}mm comp={c:.2f}mm (attendu {e:.2f})" for i, w, c, e in problems)
    detail = " ".join(f"#{i+1} width={w:.2f}mm comp={c:.2f}mm (attendu {e:.2f})" for _, w, c, e in problems)
    return TestResult(
        test_id="T6",
        label="Compensation traction",
        ok=False,
        signal=_signal("T6", "Compensation traction incorrecte", obs, "2mm→+0,15 / 5-6mm→+0,25-0,30 / pique→+0,40", detail),
    )


# ---------------------------------------------------------------------------
# T7 — Compteur de points (fill = area / (length × spacing))
# ---------------------------------------------------------------------------
def t7_compteur_points(motif: Motif) -> TestResult:
    """Estimation cohérente du nombre de points : fill = area / (length × spacing)."""
    fills = [s for s in motif.stitches if s.stitch_type is StitchType.FILL and s.length > 0 and s.spacing > 0]
    if not fills:
        return TestResult(test_id="T7", label="Compteur de points", ok=True)
    # Utilisation du premier fill comme référence (longueur/pas homogènes).
    f = fills[0]
    expected = motif.area_mm2 / (f.length * f.spacing)
    actual = len(fills)
    if expected <= 0:
        return TestResult(test_id="T7", label="Compteur de points", ok=True)
    deviation = abs(actual - expected) / expected
    if deviation < 0.25:  # tolérance ±25 %
        return TestResult(test_id="T7", label="Compteur de points", ok=True)
    obs = f"réel={actual}, théorique={expected:.0f}, déviation={deviation*100:.0f}%"
    detail = f"surface={motif.area_mm2:.1f}mm² / ({f.length:.2f} × {f.spacing:.2f}) = {expected:.0f} points"
    return TestResult(
        test_id="T7",
        label="Compteur de points",
        ok=False,
        signal=_signal("T7", "Compteur de points irréaliste", obs, "fill = area/(length×spacing)", detail),
    )


# ---------------------------------------------------------------------------
# T8 — Ordonnancement
# ---------------------------------------------------------------------------
def t8_ordonnnancement(motif: Motif) -> TestResult:
    """Ordonnancement : pas de retour arrière visible, longueur de trajet, retard de couleur."""
    if not motif.stitches:
        return TestResult(test_id="T8", label="Ordonnancement", ok=True)

    # Longueur de trajet réelle (mêmes couleurs consécutives).
    travel = 0.0
    backtracks = 0
    prev_color = None
    for i in range(len(motif.stitches) - 1):
        a, b = motif.stitches[i], motif.stitches[i + 1]
        if a.color_index == b.color_index:
            d = math.hypot(b.x - a.x, b.y - a.y)
            travel += d
            # Backtrack : le saut entre deux points consécutifs est > 3× la
            # longueur totale du motif (retour en début de route).
            if d > 3.0 * max(motif.width_mm, motif.height_mm):
                backtracks += 1
        else:
            prev_color = a.color_index

    color_changes = sum(
        1 for i in range(len(motif.stitches) - 1)
        if motif.stitches[i].color_index != motif.stitches[i + 1].color_index
    )

    total = motif.total_stitch_length or 1.0
    ratio = travel / total

    problems = []
    if ratio > 1.5:
        problems.append(f"ratio trajet/stitch={ratio:.2f} (retours en arrière probables)")
    if backtracks:
        problems.append(f"{backtracks} retour(s) arrière visible(s)")
    if color_changes > 8:
        problems.append(f"{color_changes} changements de couleur (retard de séquençage)")

    if not problems:
        return TestResult(test_id="T8", label="Ordonnancement", ok=True)
    return TestResult(
        test_id="T8",
        label="Ordonnancement",
        ok=False,
        signal=_signal("T8", "Ordonnancement sous-optimal", "; ".join(problems), "pas de retour arrière visible", "longueur de trajet, retard de couleur"),
    )


# Registre des règles du dispositif.
ALL_RULES: list[TestRule] = [
    t1_longueur_point,
    t2_largeur_satin,
    t3_densite_remplissage,
    t4_sous_couche,
    t5_saut_de_fil,
    t6_compensation_traction,
    t7_compteur_points,
    t8_ordonnnancement,
]

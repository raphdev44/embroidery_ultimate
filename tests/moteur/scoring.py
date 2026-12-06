"""Scores de qualité, de fiabilité et d'efficacité d'un motif.

Chaque score part de 100 et retire des points selon des critères explicites.
Le détail des pénalités est conservé pour que le rapport soit compréhensible et
actionnable (pas de note « magique »).

Références :
- Pfaff 750 : zone 360 × 350 mm, point ≤ 6 mm, largeur satin 0,8–5 mm ;
- tatami : densité 0,35–0,60 mm, longueur 3 mm ;
- sauts : > 2 mm = JUMP, > 12,1 mm = saut machine critique ;
- coupes : au-delà de 10 TRIM, risque de nœud / bourrage ;
- temps : 1 050 points/min, 20 s par changement de couleur, 4 s par coupe.
"""

from __future__ import annotations

from dataclasses import asdict, dataclass
from datetime import datetime, timezone

from .metrics import MotifMetrics, compute_metrics
from .model import Motif, TestResult
from .report import r_signal_recommendation
from .runner import run

RULE_WEIGHTS: dict[str, int] = {
    "T1": 10,
    "T2": 10,
    "T3": 8,
    "T4": 10,
    "T5": 8,
    "T6": 6,
    "T7": 4,
    "T8": 6,
    "T9": 14,
    "T10": 12,
    "T11": 12,
}
TOTAL_RULE_WEIGHT = sum(RULE_WEIGHTS.values())

RULE_SEVERITY: dict[str, str] = {
    "T9": "critique",
    "T10": "critique",
    "T11": "majeur",
    "T1": "majeur",
    "T2": "majeur",
    "T4": "majeur",
    "T5": "majeur",
    "T3": "mineur",
    "T6": "mineur",
    "T7": "mineur",
    "T8": "mineur",
}

SCORE_WEIGHTS: dict[str, float] = {
    "conformite": 0.35,
    "fiabilite": 0.25,
    "qualite": 0.25,
    "efficacite": 0.15,
}


@dataclass(frozen=True)
class ScoreCard:
    """Un score 0–100 avec son poids et les pénalités appliquées."""

    key: str
    label: str
    value: int
    weight: float
    details: tuple[str, ...] = ()

    @property
    def grade(self) -> str:
        return grade_for(self.value)


@dataclass(frozen=True)
class Issue:
    """Un point à corriger ou à surveiller."""

    severity: str
    source: str
    title: str
    detail: str
    recommendation: str


@dataclass
class Evaluation:
    """Résultat complet : faits, règles, scores et verdict."""

    motif: Motif
    metrics: MotifMetrics
    rule_results: tuple[TestResult, ...]
    scores: tuple[ScoreCard, ...]
    global_score: int
    grade: str
    verdict: str
    issues: tuple[Issue, ...]
    generated_at: str
    global_score_note: str = ""

    @property
    def ok(self) -> bool:
        return all(r.ok for r in self.rule_results)

    @property
    def score_by_key(self) -> dict[str, ScoreCard]:
        return {score.key: score for score in self.scores}


def grade_for(value: int) -> str:
    if value >= 90:
        return "A"
    if value >= 80:
        return "B"
    if value >= 70:
        return "C"
    if value >= 55:
        return "D"
    return "E"


def _clamp(value: float, low: float = 0.0, high: float = 100.0) -> float:
    return max(low, min(high, value))


def _score(deductions: list[tuple[float, str]]) -> tuple[int, tuple[str, ...]]:
    """Transforme une liste (points, raison) en score et détails lisibles."""
    total = round(sum(points for points, _ in deductions))
    value = int(round(_clamp(100.0 - total)))
    if not deductions:
        return value, ("Aucune pénalité.",)
    details = tuple(
        f"−{points:.0f} pts — {reason}"
        for points, reason in sorted(deductions, key=lambda item: item[0], reverse=True)
        if points > 0
    )
    return value, details


def _conformity(results: tuple[TestResult, ...]) -> tuple[int, tuple[str, ...]]:
    deductions = [
        (float(RULE_WEIGHTS.get(r.test_id, 5)), f"{r.test_id} — {r.label}")
        for r in results
        if r.applicable and not r.ok
    ]
    value, details = _score(deductions)
    ignored = [r.test_id for r in results if not r.applicable]
    if ignored:
        details = details + (
            f"Non applicable(s) : {', '.join(ignored)} — métadonnées de conception absentes.",
        )
    return value, details


def _reliability(metrics: MotifMetrics, results: tuple[TestResult, ...]) -> tuple[int, tuple[str, ...]]:
    m = metrics
    d: list[tuple[float, str]] = []

    critical = m.critical_jump_count
    if critical:
        d.append((25.0 * min(1.0, critical / 3.0), f"{critical} saut(s) ≥ 12,1 mm (saut machine critique)"))
    long_jumps = max(0, m.long_jump_count - m.critical_jump_count)
    if long_jumps:
        d.append((15.0 * min(1.0, long_jumps / 10.0), f"{long_jumps} saut(s) longs entre 5 et 12,1 mm"))
    if m.trim_count:
        d.append((15.0 * min(1.0, m.trim_count / 10.0), f"{m.trim_count} coupe(s) TRIM"))
    if m.tiny_stitch_count:
        d.append((15.0 * min(1.0, m.tiny_stitch_count / 20.0), f"{m.tiny_stitch_count} point(s) < 0,5 mm"))
    if m.over_6mm_count:
        d.append((15.0 * min(1.0, m.over_6mm_count / 10.0), f"{m.over_6mm_count} point(s) > 6 mm (limite Pfaff)"))
    if m.fill_density_max_mm > 0.60:
        d.append((10.0 * min(1.0, (m.fill_density_max_mm - 0.60) / 0.20), f"densité tatami max {m.fill_density_max_mm:.2f} mm (> 0,60)"))
    if m.fill_underlay_ratio < 1.0:
        d.append((12.0 * (1.0 - m.fill_underlay_ratio), "remplissage sans sous-couche"))
    if m.satin_underlay_ratio < 1.0:
        d.append((12.0 * (1.0 - m.satin_underlay_ratio), "colonne satin large sans sous-couche"))
    if m.satin_width_max_mm > 5.0:
        d.append((10.0 * min(1.0, (m.satin_width_max_mm - 5.0) / 2.0), f"colonne satin {m.satin_width_max_mm:.2f} mm (> 5 mm)"))
    if m.suspicious_gap_count:
        d.append((10.0 * min(1.0, m.suspicious_gap_count / 10.0), f"{m.suspicious_gap_count} déplacement(s) non maîtrisé(s) > 2 mm"))
    if m.density_per_cm2 > 120.0:
        d.append((10.0 * min(1.0, (m.density_per_cm2 - 120.0) / 80.0), f"{m.density_per_cm2:.0f} points/cm² (zone très dense)"))
    if m.real_stitch_count > 10_000:
        d.append((10.0 * min(1.0, (m.real_stitch_count - 10_000) / 20_000.0), f"{m.real_stitch_count} points productifs (> 10 000)"))
    if any(not r.ok and r.test_id == "T9" for r in results):
        d.append((20.0, "motif hors zone de broderie Pfaff"))
    return _score(d)


def _efficiency(metrics: MotifMetrics) -> tuple[int, tuple[str, ...]]:
    m = metrics
    d: list[tuple[float, str]] = []

    non_productive = m.jump_count + m.trim_count + m.color_changes
    total_events = m.real_stitch_count + non_productive
    np_ratio = non_productive / max(1, total_events)
    if np_ratio > 0.02:
        d.append((20.0 * min(1.0, (np_ratio - 0.02) / 0.10), f"{np_ratio * 100:.1f} % d'événements non productifs"))
    if m.jump_count_per_1000 > 5.0:
        d.append((20.0 * min(1.0, (m.jump_count_per_1000 - 5.0) / 45.0), f"{m.jump_count_per_1000:.1f} sauts / 1000 points"))
    if m.trim_count_per_1000 > 2.0:
        d.append((20.0 * min(1.0, (m.trim_count_per_1000 - 2.0) / 28.0), f"{m.trim_count_per_1000:.1f} coupes / 1000 points"))
    if m.color_changes > 4:
        d.append((15.0 * min(1.0, (m.color_changes - 4) / 16.0), f"{m.color_changes} changements de couleur"))
    if m.critical_jump_count:
        d.append((15.0 * min(1.0, m.critical_jump_count / 5.0), f"{m.critical_jump_count} saut(s) critique(s) ≥ 12,1 mm"))
    if m.suspicious_gap_count:
        d.append((10.0 * min(1.0, m.suspicious_gap_count / 10.0), f"{m.suspicious_gap_count} saut(s) implicite(s) mal encodé(s)"))
    if m.estimated_time_min > 15.0:
        d.append((10.0 * min(1.0, (m.estimated_time_min - 15.0) / 45.0), f"{m.estimated_time_min:.1f} min estimées (> 15 min)"))
    return _score(d)


def _quality(metrics: MotifMetrics, results: tuple[TestResult, ...]) -> tuple[int, tuple[str, ...]]:
    m = metrics
    d: list[tuple[float, str]] = []

    if m.fill_underlay_ratio < 1.0:
        d.append((20.0 * (1.0 - m.fill_underlay_ratio), "sous-couche absente sur le remplissage"))
    if m.satin_underlay_ratio < 1.0:
        d.append((15.0 * (1.0 - m.satin_underlay_ratio), "sous-couche absente sur le satin large"))
    if 0.0 < m.fill_density_min_mm < 0.35:
        d.append((15.0 * min(1.0, (0.35 - m.fill_density_min_mm) / 0.15), f"densité tatami min {m.fill_density_min_mm:.2f} mm (< 0,35)"))
    if m.fill_density_max_mm > 0.60:
        d.append((15.0 * min(1.0, (m.fill_density_max_mm - 0.60) / 0.20), f"densité tatami max {m.fill_density_max_mm:.2f} mm (> 0,60)"))
    if m.satin_width_max_mm > 5.0:
        d.append((15.0 * min(1.0, (m.satin_width_max_mm - 5.0) / 3.0), f"largeur satin max {m.satin_width_max_mm:.2f} mm (> 5)"))
    if 0.0 < m.satin_width_min_mm < 0.8:
        d.append((15.0 * min(1.0, (0.8 - m.satin_width_min_mm) / 0.4), f"largeur satin min {m.satin_width_min_mm:.2f} mm (< 0,8)"))
    if m.real_stitch_count:
        out_of_range = m.tiny_stitch_count + m.over_6mm_count
        ratio = out_of_range / m.real_stitch_count
        if ratio > 0.0:
            d.append((15.0 * min(1.0, ratio / 0.10), f"{ratio * 100:.1f} % de points hors 0,5–6 mm"))
    if m.satin_count:
        deviation_ratio = m.pull_comp_deviation_count / m.satin_count
        if deviation_ratio > 0.0:
            d.append((10.0 * min(1.0, deviation_ratio / 0.10), f"{deviation_ratio * 100:.1f} % de satin avec compensation hors cible"))
    if m.density_per_cm2 > 100.0:
        d.append((10.0 * min(1.0, (m.density_per_cm2 - 100.0) / 80.0), f"{m.density_per_cm2:.0f} points/cm² (risque de bourrage)"))
    if any(not r.ok and r.test_id == "T8" for r in results):
        d.append((10.0, "ordonnancement sous-optimal"))
    if any(not r.ok and r.test_id == "T7" for r in results):
        d.append((5.0, "compteur de points incohérent"))
    return _score(d)


def _issues(results: tuple[TestResult, ...]) -> tuple[Issue, ...]:
    issues: list[Issue] = []
    for r in results:
        if not r.applicable or r.ok:
            continue
        signal = r.signal
        if signal is not None:
            detail = f"Observé : {signal.observed} (seuil : {signal.threshold})"
            if signal.detail and signal.detail != signal.observed:
                detail += f" — {signal.detail}"
            recommendation = r_signal_recommendation(r)
        else:
            detail = "Règle non respectée."
            recommendation = "Vérifier / corriger le motif."
        issues.append(
            Issue(
                severity=RULE_SEVERITY.get(r.test_id, "mineur"),
                source=r.test_id,
                title=f"{r.test_id} — {r.label}",
                detail=detail,
                recommendation=recommendation,
            )
        )
    return tuple(issues)


def _empty_motif_issue() -> Issue:
    return Issue(
        severity="critique",
        source="motif",
        title="Motif vide",
        detail="Aucun point productif ni mouvement : la séquence est vide.",
        recommendation="Vérifier l'import / la génération du motif avant tout export.",
    )


def _verdict(results: tuple[TestResult, ...], global_score: int, reliability: int) -> str:
    failed = {r.test_id for r in results if r.applicable and not r.ok}
    if failed & {"T9", "T10"}:
        return "NE PAS BRODER"
    if failed:
        return "CORRECTIONS NÉCESSAIRES"
    if global_score >= 85 and reliability >= 80:
        return "PRÊT À BRODER"
    if global_score >= 70:
        return "À VÉRIFIER AVANT BRODERIE"
    return "RISQUE ÉLEVÉ"


def evaluate(motif: Motif, generated_at: str | None = None) -> Evaluation:
    """Exécute les règles et calcule tous les scores d'un motif."""
    results = tuple(run(motif).results)
    metrics = compute_metrics(motif)

    conformity_value, conformity_details = _conformity(results)
    reliability_value, reliability_details = _reliability(metrics, results)
    quality_value, quality_details = _quality(metrics, results)
    efficiency_value, efficiency_details = _efficiency(metrics)

    scores = (
        ScoreCard(
            key="conformite",
            label="Conformité machine",
            value=conformity_value,
            weight=SCORE_WEIGHTS["conformite"],
            details=conformity_details,
        ),
        ScoreCard(
            key="fiabilite",
            label="Fiabilité / risque machine",
            value=reliability_value,
            weight=SCORE_WEIGHTS["fiabilite"],
            details=reliability_details,
        ),
        ScoreCard(
            key="qualite",
            label="Qualité de rendu",
            value=quality_value,
            weight=SCORE_WEIGHTS["qualite"],
            details=quality_details,
        ),
        ScoreCard(
            key="efficacite",
            label="Efficacité / vitesse",
            value=efficiency_value,
            weight=SCORE_WEIGHTS["efficacite"],
            details=efficiency_details,
        ),
    )

    global_score = int(round(sum(s.value * s.weight for s in scores)))
    failed_ids = {r.test_id for r in results if r.applicable and not r.ok}
    score_note = ""
    if metrics.stitch_count == 0:
        global_score = 0
        score_note = "Motif vide : aucun point à évaluer, rien à broder."
    elif failed_ids & {"T9", "T10"}:
        if global_score > 49:
            score_note = "Score global plafonné à 49/100 : une règle critique (T9/T10) est en échec."
        else:
            score_note = "Une règle critique (T9/T10) est en échec."
        global_score = min(global_score, 49)
    elif failed_ids:
        if global_score > 69:
            score_note = "Score global plafonné à 69/100 : au moins une règle est en échec."
        global_score = min(global_score, 69)
    grade = grade_for(global_score)
    if metrics.stitch_count == 0:
        verdict = "MOTIF VIDE — RIEN À BRODER"
    else:
        verdict = _verdict(results, global_score, reliability_value)
    timestamp = generated_at or datetime.now(timezone.utc).isoformat(timespec="seconds")

    issues = _issues(results)
    if metrics.stitch_count == 0:
        issues = (_empty_motif_issue(),) + issues

    return Evaluation(
        motif=motif,
        metrics=metrics,
        rule_results=results,
        scores=scores,
        global_score=global_score,
        grade=grade,
        verdict=verdict,
        issues=issues,
        generated_at=timestamp,
        global_score_note=score_note,
    )


def _rule_to_dict(result: TestResult) -> dict:
    return {
        "id": result.test_id,
        "label": result.label,
        "ok": result.ok,
        "applicable": result.applicable,
        "signal": asdict(result.signal) if result.signal is not None else None,
        "recommendation": r_signal_recommendation(result),
    }


def evaluation_to_dict(evaluation: Evaluation) -> dict:
    """Représentation JSON stable, utilisable par la CI ou un autre outil."""
    return {
        "schema": "projet_broderie/rapport-moteur/1",
        "generated_at": evaluation.generated_at,
        "motif": {
            "name": evaluation.motif.name,
            "width_mm": evaluation.motif.width_mm,
            "height_mm": evaluation.motif.height_mm,
            "area_mm2": evaluation.motif.area_mm2,
        },
        "metrics": asdict(evaluation.metrics),
        "rules": [_rule_to_dict(r) for r in evaluation.rule_results],
        "scores": [
            {
                "key": score.key,
                "label": score.label,
                "value": score.value,
                "grade": score.grade,
                "weight": score.weight,
                "details": list(score.details),
            }
            for score in evaluation.scores
        ],
        "global": {
            "score": evaluation.global_score,
            "grade": evaluation.grade,
            "verdict": evaluation.verdict,
            "rules_ok": evaluation.ok,
            "note": evaluation.global_score_note,
        },
        "issues": [asdict(issue) for issue in evaluation.issues],
    }

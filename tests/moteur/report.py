"""Rendu textuel (et coloré) du rapport du dispositif.

Format de sortie :
  [OK] / [KO]  T1 — Longueur de point
  Signal      : ...
  Recommandation: ...
"""

from __future__ import annotations

import sys

from .model import Report, TestResult

GREEN = "\033[32m"
RED = "\033[31m"
YELLOW = "\033[33m"
RESET = "\033[0m"


def _color(ok: bool) -> str:
    return GREEN if ok else RED


def render(report: Report) -> str:
    lines: list[str] = []
    lines.append(f"Dispositif de test de motifs — {report.motif.name}")
    lines.append("=" * 60)
    failed = 0
    for r in report.results:
        badge = f"{_color(not r.ok)}[KO]{_color(False)}/{_color(r.ok)}[OK]{_color(False)}"
        lines.append(f" {badge} T{r.test_id} — {r.label}")
        if r.signal is not None:
            lines.append(f"   Signal    : {r.signal.observed}  (seuil: {r.signal.threshold})")
            if r.signal.detail:
                lines.append(f"   Détail    : {r.signal.detail}")
        lines.append(f"   Recommandation : {r_signal_recommendation(r)}")
        lines.append("")
        if not r.ok:
            failed += 1
    lines.append("-" * 60)
    lines.append(f" Résultat global : {'KO' if report.ok else 'OK'} ({len(report.results) - failed}/{len(report.results)} règles passées)")
    return "\n".join(lines)


def r_signal_recommendation(r: TestResult) -> str:
    # Recommandation par défaut basée sur le signal.
    if r.signal is not None and r.signal.detail:
        return f"Vérifier / corriger : {r.signal.detail}"
    return "Aucun ajustement requis (passée)."

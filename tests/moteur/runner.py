"""Exécution de l'ensemble des règles sur un motif."""

from __future__ import annotations

from .model import Motif, Report
from .rules import ALL_RULES


def run(motif: Motif) -> Report:
    """Applique chaque règle du registre sur le motif donné."""
    return Report(motif=motif, results=[rule(motif) for rule in ALL_RULES])

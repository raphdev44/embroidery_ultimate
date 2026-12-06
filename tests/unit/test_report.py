"""Tests du rendu du rapport du dispositif de test."""

from __future__ import annotations

import unittest

from tests.moteur import fixtures
from tests.moteur.report import render
from tests.moteur.runner import run


class TestReport(unittest.TestCase):
    def test_motif_valide_affiche_ok(self) -> None:
        texte = render(run(fixtures.motif_valide()))

        self.assertIn("Résultat global : OK", texte)
        self.assertIn("(11/11 règles passées)", texte)
        self.assertNotIn("T T", texte)

    def test_motif_ko_affiche_ko_et_recommandation(self) -> None:
        texte = render(run(fixtures.t10_point_trop_long_pfaff()))

        self.assertIn("Résultat global : KO", texte)
        self.assertIn("T10 — Longueur de point (Pfaff)", texte)
        self.assertIn("[KO]", texte)
        self.assertIn("Vérifier / corriger", texte)


if __name__ == "__main__":
    unittest.main()

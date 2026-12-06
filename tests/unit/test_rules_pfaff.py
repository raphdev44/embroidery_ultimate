"""Tests unitaires des règles Pfaff T9-T11."""

from __future__ import annotations

import unittest

from tests.moteur import fixtures
from tests.moteur import rules


class TestReglesPfaff(unittest.TestCase):
    def test_t9_taille_ok(self) -> None:
        self.assertTrue(rules.t9_taille_motif(fixtures.t9_taille_ok()).ok)

    def test_t9_taille_trop_grande(self) -> None:
        self.assertFalse(rules.t9_taille_motif(fixtures.t9_taille_trop_grande()).ok)

    def test_t10_longueur_ok(self) -> None:
        self.assertTrue(rules.t10_longueur_pfaff(fixtures.t10_longueur_ok()).ok)

    def test_t10_point_trop_long(self) -> None:
        self.assertFalse(rules.t10_longueur_pfaff(fixtures.t10_point_trop_long_pfaff()).ok)

    def test_t11_coupes_ok(self) -> None:
        self.assertTrue(rules.t11_coupes(fixtures.t11_coupes_ok()).ok)

    def test_t11_trop_de_coupes(self) -> None:
        self.assertFalse(rules.t11_coupes(fixtures.t11_trop_de_coupes()).ok)

    def test_t11_sauts_longs(self) -> None:
        self.assertFalse(rules.t11_coupes(fixtures.t11_sauts_longs()).ok)

    def test_registre(self) -> None:
        self.assertIn(rules.t9_taille_motif, rules.ALL_RULES)
        self.assertIn(rules.t10_longueur_pfaff, rules.ALL_RULES)
        self.assertIn(rules.t11_coupes, rules.ALL_RULES)


if __name__ == "__main__":
    unittest.main()

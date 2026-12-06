"""Tests unitaires du générateur satin."""

from __future__ import annotations

import unittest

from sources.engine.satin import (
    SATIN_SPACING_MM,
    generate_satin,
    pull_compensation_for_width,
)
from tests.moteur.model import StitchType


class TestSatin(unittest.TestCase):
    def test_nombre_de_points(self) -> None:
        rail_a = [(0.0, 0.0), (10.0, 0.0)]
        rail_b = [(0.0, 3.0), (10.0, 3.0)]
        stitches = generate_satin(rail_a, rail_b, width_mm=3.0)

        # 10 mm / 0,40 mm = 25 intervalles + 1 borne = 26 rangées, 2 points/rangée.
        self.assertEqual(len(stitches), 52)
        self.assertTrue(all(s.stitch_type is StitchType.SATIN for s in stitches))
        self.assertTrue(all(abs(s.width - 3.0) < 1e-9 for s in stitches))
        self.assertTrue(all(abs(s.spacing - SATIN_SPACING_MM) < 1e-9 for s in stitches))

    def test_compensation_par_largeur(self) -> None:
        self.assertAlmostEqual(pull_compensation_for_width(1.5), 0.15)
        self.assertAlmostEqual(pull_compensation_for_width(3.0), 0.275)
        self.assertAlmostEqual(pull_compensation_for_width(8.0), 0.40)

    def test_compensation_reportee_sur_les_points(self) -> None:
        rail_a = [(0.0, 0.0), (10.0, 0.0)]
        rail_b = [(0.0, 3.0), (10.0, 3.0)]
        stitches = generate_satin(rail_a, rail_b, width_mm=3.0)

        self.assertAlmostEqual(stitches[0].pull_compensation_mm, 0.275)
        # Les rails sont écartés de la compensation totale (0,275 mm).
        self.assertAlmostEqual(stitches[0].length, 3.275, places=6)


if __name__ == "__main__":
    unittest.main()

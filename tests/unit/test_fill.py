"""Tests unitaires du générateur fill tatami et de la sous-couche."""

from __future__ import annotations

import unittest

from sources.engine.fill import (
    FILL_SPACING_MM,
    FILL_STITCH_LENGTH_MM,
    generate_fill,
)
from sources.engine.underlay import needs_underlay, underlay_angle
from tests.moteur.model import StitchType


def _cover(stitches):
    return [s for s in stitches if s.stitch_type is StitchType.FILL]


class TestFill(unittest.TestCase):
    def test_estimation_de_surface(self) -> None:
        stitches = generate_fill(50.0, 40.0, angle_deg=0.0, underlay="none")
        cover = _cover(stitches)

        expected = (50.0 * 40.0) / (FILL_STITCH_LENGTH_MM * FILL_SPACING_MM)
        self.assertLess(abs(len(cover) - expected) / expected, 0.10)
        self.assertTrue(all(abs(s.spacing - FILL_SPACING_MM) < 1e-9 for s in cover))
        self.assertTrue(all(abs(s.length - FILL_STITCH_LENGTH_MM) < 1e-9 for s in cover))

    def test_decalage_brique(self) -> None:
        stitches = generate_fill(12.0, 1.0, angle_deg=0.0, underlay="none")
        cover = _cover(stitches)

        rows: dict[float, list[float]] = {}
        for s in cover:
            rows.setdefault(round(s.y, 6), []).append(s.x)

        ordered_rows = [sorted(rows[y]) for y in sorted(rows)]
        self.assertEqual(len(ordered_rows), 3)
        self.assertAlmostEqual(ordered_rows[0][0], 0.0)
        self.assertAlmostEqual(ordered_rows[1][0], FILL_STITCH_LENGTH_MM / 2.0)
        self.assertAlmostEqual(ordered_rows[2][0], 0.0)

    def test_sous_couche_presente_au_dela_de_5mm(self) -> None:
        stitches = generate_fill(20.0, 20.0)
        cover = _cover(stitches)
        underlay = [s for s in stitches if s.stitch_type is StitchType.RUN]

        self.assertGreater(len(underlay), 0)
        self.assertTrue(all(s.underlayer for s in underlay))
        self.assertTrue(all(s.underlayer for s in cover))

    def test_pas_de_sous_couche_sous_5mm(self) -> None:
        stitches = generate_fill(4.0, 4.0)
        self.assertTrue(all(not s.underlayer for s in stitches))

    def test_angle_sous_couche_90_degres(self) -> None:
        self.assertEqual(underlay_angle(0.0), 90.0)
        self.assertEqual(underlay_angle(30.0), 120.0)
        self.assertEqual(underlay_angle(90.0), 0.0)

    def test_regle_5mm(self) -> None:
        self.assertFalse(needs_underlay(5.0, 5.0))
        self.assertTrue(needs_underlay(5.1, 2.0))

    def test_motif_genere_respecte_densite_et_compteur(self) -> None:
        from sources.engine.compose import assemble_motif
        from sources.engine.model import StitchObject
        from tests.moteur import rules

        motif = assemble_motif(
            "fill_sous_couche",
            [StitchObject(generate_fill(50.0, 40.0, underlay="fill"))],
            area_mm2=2000.0,
        )
        self.assertTrue(rules.t3_densite_remplissage(motif).ok)
        self.assertTrue(rules.t7_compteur_points(motif).ok)

    def test_t4_ignore_les_connecteurs(self) -> None:
        from tests.moteur import rules
        from tests.moteur.model import Motif, Stitch

        motif = Motif(
            name="connecteur",
            stitches=[Stitch(0.0, 0.0, length=20.0, stitch_type=StitchType.RUN)],
        )
        self.assertTrue(rules.t4_sous_couche(motif).ok)


if __name__ == "__main__":
    unittest.main()

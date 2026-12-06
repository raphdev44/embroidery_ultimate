"""Tests des métriques détaillées du motif."""

from __future__ import annotations

import unittest

from sources.engine import StitchObject, assemble_motif, generate_fill, generate_satin
from tests.moteur.metrics import compute_metrics
from tests.moteur.model import Motif, Stitch, StitchType


def _motif_moteur() -> Motif:
    satin = generate_satin([(0.0, 0.0), (40.0, 0.0)], [(0.0, 3.0), (40.0, 3.0)], width_mm=3.0)
    fill = generate_fill(50.0, 40.0, underlay="fill", color_index=1)
    for stitch in fill:
        stitch.x += 60.0
    return assemble_motif(
        "satin_fill",
        [StitchObject(satin, color_index=0), StitchObject(fill, color_index=1)],
        area_mm2=2000.0,
    )


class TestMetrics(unittest.TestCase):
    def test_motif_moteur_compte_points_et_couleurs(self) -> None:
        m = compute_metrics(_motif_moteur())

        self.assertEqual(m.stitch_count, m.real_stitch_count + m.jump_count + m.trim_count)
        self.assertEqual(m.satin_count, 202)
        self.assertGreater(m.fill_count, 1800)
        self.assertEqual(m.color_count, 2)
        self.assertEqual(m.color_changes, 1)
        self.assertEqual(m.sections, 2)
        self.assertGreater(m.fill_underlay_ratio, 0.0)
        self.assertEqual(m.tiny_stitch_count, 0)
        self.assertEqual(m.over_6mm_count, 0)
        self.assertGreater(m.total_stitch_length_mm, 0.0)
        self.assertGreater(m.thread_length_mm, m.total_stitch_length_mm)

    def test_sauts_et_coupes(self) -> None:
        motif = Motif(
            name="mouvements",
            width_mm=20.0,
            height_mm=10.0,
            stitches=[
                Stitch(0.0, 0.0, length=2.0, stitch_type=StitchType.RUN, color_index=0),
                Stitch(10.0, 0.0, length=10.0, jump=10.0, stitch_type=StitchType.JUMP, color_index=0),
                Stitch(0.0, 0.0, stitch_type=StitchType.TRIM, color_index=0),
                Stitch(4.0, 0.0, length=4.0, stitch_type=StitchType.RUN, color_index=1),
                Stitch(0.0, 0.0, length=0.2, stitch_type=StitchType.RUN, color_index=1),
            ],
        )
        m = compute_metrics(motif)

        self.assertEqual(m.jump_count, 1)
        self.assertAlmostEqual(m.jump_max_mm, 10.0)
        self.assertEqual(m.long_jump_count, 1)
        self.assertEqual(m.critical_jump_count, 0)
        self.assertEqual(m.trim_count, 1)
        self.assertEqual(m.tiny_stitch_count, 1)
        self.assertEqual(m.color_count, 2)
        self.assertEqual(m.color_changes, 1)

    def test_densites_et_compensation(self) -> None:
        motif = Motif(
            name="satin_fill",
            width_mm=20.0,
            height_mm=10.0,
            stitches=[
                Stitch(0.0, 0.0, length=3.0, width=3.0, spacing=0.4,
                       stitch_type=StitchType.SATIN, color_index=0,
                       pull_compensation_mm=0.275),
                Stitch(0.0, 0.0, length=3.0, density=0.4, underlayer=True,
                       stitch_type=StitchType.FILL, color_index=1),
            ],
        )
        m = compute_metrics(motif)

        self.assertAlmostEqual(m.satin_width_avg_mm, 3.0)
        self.assertAlmostEqual(m.satin_spacing_avg_mm, 0.4)
        self.assertAlmostEqual(m.fill_density_avg_mm, 0.4)
        self.assertEqual(m.pull_comp_deviation_count, 0)
        self.assertAlmostEqual(m.fill_underlay_ratio, 1.0)
        self.assertAlmostEqual(m.satin_underlay_ratio, 1.0)

    def test_densite_par_cm2_et_temps(self) -> None:
        motif = Motif(
            name="carre",
            width_mm=10.0,
            height_mm=10.0,
            stitches=[
                Stitch(0.0, 0.0, length=2.0, stitch_type=StitchType.RUN),
                Stitch(2.0, 0.0, length=2.0, stitch_type=StitchType.RUN),
            ],
        )
        m = compute_metrics(motif)

        self.assertAlmostEqual(m.density_per_cm2, 2.0)
        self.assertGreater(m.estimated_time_s, 0.0)
        self.assertGreater(m.estimated_time_min, 0.0)


if __name__ == "__main__":
    unittest.main()

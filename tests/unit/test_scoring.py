"""Tests des scores et du verdict."""

from __future__ import annotations

import json
import unittest

from sources.engine import StitchObject, assemble_motif, generate_fill, generate_satin
from tests.moteur import fixtures
from tests.moteur.model import Motif
from tests.moteur.scoring import evaluate, evaluation_to_dict


def _motif_moteur():
    satin = generate_satin([(0.0, 0.0), (40.0, 0.0)], [(0.0, 3.0), (40.0, 3.0)], width_mm=3.0)
    fill = generate_fill(50.0, 40.0, underlay="fill", color_index=1)
    for stitch in fill:
        stitch.x += 60.0
    return assemble_motif(
        "satin_fill",
        [StitchObject(satin, color_index=0), StitchObject(fill, color_index=1)],
        area_mm2=2000.0,
    )


class TestScoring(unittest.TestCase):
    def test_motif_moteur_est_pret_a_broder(self) -> None:
        e = evaluate(_motif_moteur(), generated_at="2026-12-05T00:00:00+00:00")

        self.assertTrue(e.ok)
        self.assertGreaterEqual(e.global_score, 85)
        self.assertIn(e.grade, ("A", "B"))
        self.assertEqual(e.verdict, "PRÊT À BRODER")
        self.assertEqual(len(e.issues), 0)
        self.assertEqual(e.score_by_key["conformite"].value, 100)
        self.assertTrue(all(0 <= score.value <= 100 for score in e.scores))

    def test_echec_critique_plafonne_le_score(self) -> None:
        e = evaluate(fixtures.t10_point_trop_long_pfaff())

        self.assertFalse(e.ok)
        self.assertLessEqual(e.global_score, 49)
        self.assertEqual(e.grade, "E")
        self.assertEqual(e.verdict, "NE PAS BRODER")
        self.assertIn("plafonné", e.global_score_note)
        self.assertEqual(len(e.issues), 1)
        self.assertEqual(e.issues[0].severity, "critique")
        self.assertEqual(e.issues[0].source, "T10")

    def test_echec_non_critique_plafonne_a_69(self) -> None:
        e = evaluate(fixtures.t2_satin_trop_large())

        self.assertFalse(e.ok)
        self.assertLessEqual(e.global_score, 69)
        self.assertEqual(e.verdict, "CORRECTIONS NÉCESSAIRES")
        self.assertIn("plafonné", e.global_score_note)

    def test_motif_vide_ne_peut_pas_etre_brode(self) -> None:
        e = evaluate(Motif(name="vide"), generated_at="2026-12-05T00:00:00+00:00")

        self.assertEqual(e.global_score, 0)
        self.assertEqual(e.grade, "E")
        self.assertEqual(e.verdict, "MOTIF VIDE — RIEN À BRODER")
        self.assertIn("vide", e.global_score_note.lower())
        self.assertGreaterEqual(len(e.issues), 1)
        self.assertEqual(e.issues[0].source, "motif")

    def test_export_json_serialisable(self) -> None:
        e = evaluate(_motif_moteur(), generated_at="2026-12-05T00:00:00+00:00")
        data = evaluation_to_dict(e)

        texte = json.dumps(data, ensure_ascii=False)
        self.assertIn("projet_broderie/rapport-moteur/1", texte)
        self.assertEqual(data["global"]["score"], e.global_score)
        self.assertEqual(data["global"]["grade"], e.grade)
        self.assertEqual(len(data["rules"]), 11)
        self.assertEqual(len(data["scores"]), 4)
        self.assertEqual(data["metrics"]["stitch_count"], e.metrics.stitch_count)


if __name__ == "__main__":
    unittest.main()

"""Tests des rendus console / HTML / JSON."""

from __future__ import annotations

import json
import unittest

from sources.engine import StitchObject, assemble_motif, generate_fill, generate_satin
from tests.moteur.dashboard import render_console, render_html, render_json
from tests.moteur.model import Motif, Stitch, StitchType
from tests.moteur.scoring import evaluate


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


class TestDashboard(unittest.TestCase):
    def setUp(self) -> None:
        self.evaluation = evaluate(_motif_moteur(), generated_at="2026-12-05T00:00:00+00:00")

    def test_console_contient_les_indicateurs(self) -> None:
        texte = render_console(self.evaluation, color=False)

        for attendu in (
            "RAPPORT DE TEST",
            "Score global",
            "INFORMATIONS DU MOTIF",
            "COULEURS",
            "SCORES",
            "CONTRÔLES MACHINE",
            "PRÊT À BRODER",
            "points/cm²",
        ):
            self.assertIn(attendu, texte)
        self.assertNotIn("\033[", texte)

    def test_html_est_un_document_autonome(self) -> None:
        html = render_html(self.evaluation)

        self.assertTrue(html.startswith("<!DOCTYPE html>"))
        self.assertIn('<html lang="fr">', html)
        self.assertIn("Indicateurs clés", html)
        self.assertIn("Aperçu du motif", html)
        self.assertIn("preview-canvas", html)
        self.assertIn("Conformité machine", html)
        self.assertIn("PRÊT À BRODER", html)
        self.assertIn("<svg", html)
        self.assertIn('xmlns="http://www.w3.org/2000/svg"', html)
        # Autonome : aucun script, feuille de style ou ressource distante.
        self.assertNotIn("<script", html)
        self.assertNotIn("<link", html)
        self.assertNotIn("https://", html)
        self.assertNotIn('src="http', html)

    def test_html_echappe_le_nom_du_motif(self) -> None:
        motif = Motif(
            name='<script>alert("x")</script>',
            width_mm=10.0,
            height_mm=10.0,
            stitches=[Stitch(0.0, 0.0, length=2.0, stitch_type=StitchType.RUN)],
        )
        html = render_html(evaluate(motif, generated_at="2026-12-05T00:00:00+00:00"))

        self.assertNotIn("<script>", html)
        self.assertIn("&lt;script&gt;", html)

    def test_json_est_valide(self) -> None:
        data = json.loads(render_json(self.evaluation))

        self.assertEqual(data["motif"]["name"], "satin_fill")
        self.assertEqual(data["global"]["verdict"], "PRÊT À BRODER")
        self.assertEqual(len(data["rules"]), 11)
        self.assertIn("metrics", data)
        self.assertIn("colors", data["metrics"])


if __name__ == "__main__":
    unittest.main()

"""Tests de l'aperçu SVG du motif."""

from __future__ import annotations

import re
import unittest

from sources.engine import StitchObject, assemble_motif, generate_fill, generate_satin
from tests.moteur.model import Motif, Stitch, StitchType
from tests.moteur.preview import build_motif_svg, color_for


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


class TestPreview(unittest.TestCase):
    def test_svg_contient_points_et_legende_echelle(self) -> None:
        svg = build_motif_svg(_motif_moteur())

        self.assertTrue(svg.startswith("<svg"))
        self.assertIn('xmlns="http://www.w3.org/2000/svg"', svg)
        self.assertIn('role="img"', svg)
        self.assertIn("<title>Aperçu du motif satin_fill</title>", svg)
        self.assertIn(f'stroke="{color_for(0)}"', svg)
        self.assertIn(f'stroke="{color_for(1)}"', svg)
        self.assertIn("<path", svg)
        self.assertIn("mm</text>", svg)
        self.assertIn('stroke-dasharray="5 4"', svg)  # sauts présents

    def test_sous_couche_dessinee_en_transparence(self) -> None:
        svg = build_motif_svg(_motif_moteur())

        self.assertIn('opacity="0.35"', svg)
        self.assertIn('stroke-width="1.1"', svg)

    def test_saut_critique_et_coupe(self) -> None:
        motif = Motif(
            name="risques",
            width_mm=40.0,
            height_mm=10.0,
            stitches=[
                Stitch(0.0, 0.0, length=2.0, stitch_type=StitchType.RUN),
                Stitch(30.0, 0.0, length=30.0, jump=30.0, stitch_type=StitchType.JUMP),
                Stitch(30.0, 0.0, stitch_type=StitchType.TRIM),
                Stitch(35.0, 0.0, length=5.0, stitch_type=StitchType.RUN),
            ],
        )
        svg = build_motif_svg(motif)

        self.assertIn('stroke-dasharray="3 3"', svg)
        self.assertIn("#dc2626", svg)
        self.assertIn("#b91c1c", svg)  # croix de coupe
        self.assertIn("#16a34a", svg)  # départ
        self.assertIn("#0f172a", svg)  # fin

    def test_motif_vide_affiche_un_placeholder(self) -> None:
        svg = build_motif_svg(Motif(name="vide"))

        self.assertTrue(svg.startswith("<svg"))
        self.assertIn("Motif vide", svg)
        self.assertIn("aucun point", svg)

    def test_nom_du_motif_est_echappe(self) -> None:
        motif = Motif(
            name='<script>alert("x")</script>',
            width_mm=10.0,
            height_mm=10.0,
            stitches=[Stitch(0.0, 0.0, length=2.0, stitch_type=StitchType.RUN)],
        )
        svg = build_motif_svg(motif)

        self.assertNotIn("<script>", svg)
        self.assertIn("&lt;script&gt;", svg)

    def test_coordonnees_finies(self) -> None:
        svg = build_motif_svg(_motif_moteur())

        self.assertNotIn("nan", svg.lower())
        self.assertNotIn("inf", svg.lower())
        dimensions = re.search(r'viewBox="0 0 ([\d.]+) ([\d.]+)"', svg)
        self.assertIsNotNone(dimensions)
        width, height = (float(v) for v in dimensions.groups())
        self.assertGreater(width, 100.0)
        self.assertGreater(height, 100.0)


if __name__ == "__main__":
    unittest.main()

"""Tests de l'import / export JSON des motifs (dispositif de test)."""

from __future__ import annotations

import tempfile
import unittest
from pathlib import Path

from tests.moteur.io import motif_dump, motif_from_dict, motif_load, motif_to_dict
from tests.moteur.model import Motif, Stitch, StitchType


def _motif() -> Motif:
    return Motif(
        name="aller_retour",
        width_mm=12.0,
        height_mm=6.0,
        area_mm2=72.0,
        stitches=[
            Stitch(0.0, 0.0, length=2.0, stitch_type=StitchType.RUN),
            Stitch(3.0, 0.0, length=2.0, width=3.0, stitch_type=StitchType.SATIN),
            Stitch(6.0, 0.0, length=2.0, density=0.4, stitch_type=StitchType.FILL),
            Stitch(9.0, 0.0, length=2.0, jump=5.0, stitch_type=StitchType.JUMP),
            Stitch(9.0, 0.0, stitch_type=StitchType.TRIM),
        ],
    )


class TestIo(unittest.TestCase):
    def test_roundtrip_dict_conserve_les_types_de_point(self) -> None:
        motif = _motif()
        restored = motif_from_dict(motif_to_dict(motif))

        self.assertEqual(restored.name, motif.name)
        self.assertEqual(
            [s.stitch_type for s in restored.stitches],
            [s.stitch_type for s in motif.stitches],
        )
        for original, copie in zip(motif.stitches, restored.stitches):
            self.assertAlmostEqual(original.x, copie.x)
            self.assertAlmostEqual(original.y, copie.y)
            self.assertAlmostEqual(original.length, copie.length)
            self.assertAlmostEqual(original.width, copie.width)
            self.assertAlmostEqual(original.density, copie.density)
            self.assertAlmostEqual(original.jump, copie.jump)

    def test_roundtrip_fichier_json(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            chemin = Path(tmp) / "motif.json"
            motif_dump(_motif(), str(chemin))

            restored = motif_load(str(chemin))

        self.assertEqual(restored.stitches[4].stitch_type, StitchType.TRIM)
        self.assertEqual([s.stitch_type for s in restored.stitches], [s.stitch_type for s in _motif().stitches])

    def test_type_de_point_texte_accepte(self) -> None:
        restored = motif_from_dict(
            {
                "name": "texte",
                "stitches": [{"x": 1.0, "y": 2.0, "stitch_type": "satin"}],
            }
        )
        self.assertEqual(restored.stitches[0].stitch_type, StitchType.SATIN)

    def test_type_de_point_absent_vaut_run(self) -> None:
        restored = motif_from_dict({"name": "defaut", "stitches": [{"x": 1.0, "y": 2.0}]})
        self.assertEqual(restored.stitches[0].stitch_type, StitchType.RUN)


if __name__ == "__main__":
    unittest.main()

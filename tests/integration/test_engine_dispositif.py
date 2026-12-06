"""Test d'intégration : un motif produit par le moteur passe le dispositif.

Le moteur (`sources.engine`) génère une colonne satin et un remplissage tatami,
les assemble, sérialise le motif en JSON, puis le dispositif de test
(`tests.moteur`) le recharge et applique ses 11 règles (T1–T11).
"""

from __future__ import annotations

import tempfile
import unittest
from pathlib import Path

from sources.engine import (
    StitchObject,
    assemble_motif,
    export_dst,
    generate_fill,
    generate_satin,
)
from tests.moteur.io import motif_dump, motif_load
from tests.moteur.report import render
from tests.moteur.runner import run


def _motif_moteur():
    satin = generate_satin(
        [(0.0, 0.0), (40.0, 0.0)],
        [(0.0, 3.0), (40.0, 3.0)],
        width_mm=3.0,
    )
    fill = generate_fill(50.0, 40.0, angle_deg=0.0, underlay="fill", color_index=1)
    for stitch in fill:
        stitch.x += 60.0
    return assemble_motif(
        "satin_fill",
        [
            StitchObject(satin, color_index=0, name="satin"),
            StitchObject(fill, color_index=1, name="fill"),
        ],
        area_mm2=50.0 * 40.0,
    )


class TestMoteurValideParDispositif(unittest.TestCase):
    def test_motif_moteur_passe_les_11_regles(self) -> None:
        motif = _motif_moteur()

        with tempfile.TemporaryDirectory() as tmp:
            chemin = Path(tmp) / "motif.json"
            motif_dump(motif, str(chemin))
            recharge = motif_load(str(chemin))

        rapport = run(recharge)
        self.assertEqual(len(rapport.results), 11)
        self.assertTrue(
            rapport.ok,
            msg="\n".join(
                f"{r.test_id}: {r.signal.observed if r.signal else ''}"
                for r in rapport.results
                if not r.ok
            ),
        )
        texte = render(rapport)
        self.assertIn("Résultat global : OK (11/11 règles passées)", texte)

    def test_motif_moteur_exportable_en_dst(self) -> None:
        data = export_dst(_motif_moteur())

        self.assertGreater(len(data), 512)
        self.assertTrue(data.startswith(b"LA:"))
        self.assertEqual((len(data) - 512) % 3, 0)


if __name__ == "__main__":
    unittest.main()

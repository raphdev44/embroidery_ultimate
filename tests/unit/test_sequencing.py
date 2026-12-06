"""Tests unitaires de l'ordonnancement (voisin + 2-opt, RUN / JUMP)."""

from __future__ import annotations

import unittest

from sources.engine.model import StitchObject
from sources.engine.sequencing import order_objects, route_cost, sequence_objects
from tests.moteur.model import Stitch, StitchType


def _obj(x: float, y: float, color: int = 0) -> StitchObject:
    stitch = Stitch(x=x, y=y, length=1.0, stitch_type=StitchType.RUN, color_index=color)
    return StitchObject(stitches=[stitch], color_index=color)


class TestSequencing(unittest.TestCase):
    def test_2opt_ameliore_ou_stabilise(self) -> None:
        a = _obj(0.0, 0.0)
        b = _obj(10.0, 0.0)
        c = _obj(0.0, 10.0)
        d = _obj(10.0, 10.0)

        objects = [a, c, b, d]
        before = route_cost(objects)
        ordered = order_objects(objects)
        after = route_cost(ordered)

        self.assertLessEqual(after, before + 1e-9)
        # Ordre optimal en carré : 0,0 -> 10,0 -> 10,10 -> 0,10 = 30 mm.
        self.assertAlmostEqual(after, 30.0, places=6)

    def test_jump_au_dela_de_2mm(self) -> None:
        a = _obj(0.0, 0.0)
        b = _obj(5.0, 0.0)

        sequence = sequence_objects([a, b])
        jumps = [s for s in sequence if s.stitch_type is StitchType.JUMP]
        self.assertEqual(len(jumps), 1)
        self.assertAlmostEqual(jumps[0].jump, 5.0)

    def test_run_en_dessous_de_2mm(self) -> None:
        a = _obj(0.0, 0.0)
        b = _obj(1.0, 0.0)

        sequence = sequence_objects([a, b])
        self.assertFalse(any(s.stitch_type is StitchType.JUMP for s in sequence))
        connectors = [s for s in sequence if s.stitch_type is StitchType.RUN]
        self.assertEqual(len(connectors), 3)  # 2 points d'objets + 1 connecteur

    def test_regroupement_par_couleur(self) -> None:
        a = _obj(0.0, 0.0, color=0)
        b = _obj(0.0, 10.0, color=1)
        c = _obj(10.0, 0.0, color=0)

        ordered = order_objects([a, b, c])
        self.assertEqual([o.color_index for o in ordered], [0, 0, 1])


if __name__ == "__main__":
    unittest.main()

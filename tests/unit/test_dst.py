"""Tests unitaires de l'export DST."""

from __future__ import annotations

import unittest

from sources.engine.dst import (
    DST_HEADER_SIZE,
    FLAG_COLOR_CHANGE,
    FLAG_END,
    FLAG_JUMP,
    FLAG_STITCH,
    decode_record,
    encode_record,
    export_dst,
)
from tests.moteur.model import Motif, Stitch, StitchType


def _motif(name: str, coords: list[tuple[float, float]]) -> Motif:
    stitches = [
        Stitch(x=x, y=y, length=0.0, stitch_type=StitchType.RUN, color_index=0)
        for x, y in coords
    ]
    return Motif(name=name, stitches=stitches, width_mm=0.0, height_mm=0.0, area_mm2=0.0)


def _body(data: bytes) -> bytes:
    return data[DST_HEADER_SIZE:]


def _header_field(data: bytes, field: str) -> str:
    header = data[:DST_HEADER_SIZE].decode("ascii", errors="replace")
    return header.split(field)[1].split("\r")[0].strip()


class TestDst(unittest.TestCase):
    def test_entete_512_octets(self) -> None:
        data = export_dst(_motif("carre", [(0.0, 0.0), (10.0, 5.0)]))

        self.assertEqual(len(data[:DST_HEADER_SIZE]), 512)
        self.assertTrue(data.startswith(b"LA:"))
        for field in ("ST:", "CO:", "AX:", "AY:", "MX:", "MY:"):
            self.assertIn(field.encode("ascii"), data[:DST_HEADER_SIZE])

        body = _body(data)
        self.assertEqual(len(body) % 3, 0)
        total_records = len(body) // 3
        self.assertEqual(int(_header_field(data, "ST:")), total_records - 1)
        self.assertEqual(len(data), DST_HEADER_SIZE + 3 * total_records)

        flags = [
            decode_record(body[i : i + 3])[2] for i in range(0, len(body), 3)
        ]
        self.assertEqual(flags[-1], FLAG_END)

    def test_aller_retour_dans_la_portee(self) -> None:
        for value in (-121, -81, -40, -27, -13, -9, -4, -1, 0, 1, 4, 9, 13, 27, 40, 81, 121):
            record = encode_record(value, value, FLAG_STITCH)
            self.assertEqual(decode_record(record), (value, value, FLAG_STITCH))

            record = encode_record(value, -value, FLAG_JUMP)
            self.assertEqual(decode_record(record), (value, -value, FLAG_JUMP))

    def test_aller_retour_coordonnees_export(self) -> None:
        coords = [(0.0, 0.0), (10.0, 5.0), (-3.0, 2.0), (12.1, -6.0)]
        data = export_dst(_motif("trait", coords))

        body = _body(data)
        x = y = 0
        positions: list[tuple[int, int]] = []
        for i in range(0, len(body), 3):
            dx, dy, flag = decode_record(body[i : i + 3])
            if flag == FLAG_END:
                break
            if flag in (FLAG_STITCH, FLAG_JUMP):
                x += dx
                y += dy
                positions.append((x, y))

        expected = [(round(px * 10), round(py * 10)) for px, py in coords]
        for point in expected:
            self.assertIn(point, positions)
        self.assertEqual(positions[-1], expected[-1])

    def test_deplacement_superieur_a_12mm_decoupe(self) -> None:
        data = export_dst(_motif("grand_saut", [(0.0, 0.0), (30.0, 0.0)]))
        body = _body(data)

        x = 0
        stitch_records = 0
        last = (0, 0)
        for i in range(0, len(body), 3):
            dx, dy, flag = decode_record(body[i : i + 3])
            if flag == FLAG_END:
                break
            if flag == FLAG_STITCH:
                stitch_records += 1
                x += dx
                last = (x, 0)

        # 300 unités => 121 + 121 + 58, donc plusieurs enregistrements.
        self.assertGreater(stitch_records, 2)
        self.assertEqual(last, (300, 0))

    def test_changement_de_couleur(self) -> None:
        stitches = [
            Stitch(0.0, 0.0, stitch_type=StitchType.RUN, color_index=0),
            Stitch(5.0, 0.0, stitch_type=StitchType.RUN, color_index=1),
        ]
        motif = Motif(name="couleurs", stitches=stitches)
        data = export_dst(motif)

        body = _body(data)
        flags = [decode_record(body[i : i + 3])[2] for i in range(0, len(body), 3)]
        self.assertEqual(flags.count(FLAG_COLOR_CHANGE), 1)
        self.assertEqual(int(_header_field(data, "CO:")), 1)


if __name__ == "__main__":
    unittest.main()

"""Tests de l'import PES/PEC (sans dépendance externe)."""

from __future__ import annotations

import struct
import tempfile
import unittest
from pathlib import Path

from tests.moteur.model import StitchType
from tests.moteur.pes import (
    JUMP_CODE,
    TRIM_CODE,
    PecRecord,
    PesError,
    motif_from_pes,
    read_pes_bytes,
)

COLOR_CHANGE = b"\xFE\xB0\x00"


def _short(value: int) -> bytes:
    """Encode une coordonnée PEC sur 7 bits signés."""
    return bytes([value & 0x7F])


def _long(value: int, flags: int = 0) -> bytes:
    """Encode une coordonnée PEC sur 12 bits signés, avec drapeaux."""
    code = value & 0xFFF
    return bytes([0x80 | flags | (code >> 8), code & 0xFF])


def _pec_block(records: bytes, color_changes: int = 0, colors: bytes = b"\x01") -> bytes:
    block = b"LA:" + b"test".ljust(16)
    block += b"\x00" * 0x0F
    block += bytes([1, 1])  # icône PEC
    block += b"\x00" * 0x0C
    block += bytes([color_changes]) + colors
    block += b"\x00" * (0x1D0 - color_changes)
    block += b"\x00\x00\x00"  # taille du bloc (non utilisée)
    block += b"\x00" * 0x0B
    block += records
    block += b"\xFF\x00"
    return block


def _pes_file(records: bytes, color_changes: int = 0, colors: bytes = b"\x01") -> bytes:
    """Construit un PES minimal dont le bloc PEC suit l'en-tête."""
    header_size = 12
    return b"#PES0001" + struct.pack("<I", header_size) + _pec_block(
        records, color_changes=color_changes, colors=colors
    )


class TestPes(unittest.TestCase):
    def test_lit_les_points_sauts_coupes_et_couleurs(self) -> None:
        records = (
            _long(100, JUMP_CODE) + _long(100)  # positionnement initial (ignoré)
            + _short(10) + _short(0)            # point de 1 mm
            + _short(20) + _short(0)            # point de 2 mm
            + _long(50, JUMP_CODE) + _long(0)   # saut de 5 mm
            + _short(10) + _short(0)            # point de 1 mm
            + _long(0, TRIM_CODE) + _long(0)    # coupe
            + COLOR_CHANGE
            + _short(10) + _short(0)            # point de 1 mm, fil 2
        )
        data = _pes_file(records, color_changes=1, colors=b"\x01\x02")

        design = read_pes_bytes(data)
        self.assertEqual(design.name, "test")
        self.assertEqual(design.color_count, 2)
        self.assertEqual(
            [r.kind for r in design.records],
            ["jump", "stitch", "stitch", "jump", "stitch", "trim", "color_change", "stitch"],
        )

        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "motif.pes"
            path.write_bytes(data)
            motif = motif_from_pes(path)

        self.assertFalse(motif.metadata_complete)
        self.assertEqual(
            [s.stitch_type for s in motif.stitches],
            [
                StitchType.RUN,
                StitchType.RUN,
                StitchType.JUMP,
                StitchType.RUN,
                StitchType.TRIM,
                StitchType.RUN,
            ],
        )
        self.assertAlmostEqual(motif.stitches[0].length, 1.0)
        self.assertAlmostEqual(motif.stitches[1].length, 2.0)
        self.assertAlmostEqual(motif.stitches[2].jump, 5.0)
        self.assertEqual(motif.stitches[5].color_index, 1)
        self.assertAlmostEqual(motif.width_mm, 9.0)
        self.assertAlmostEqual(motif.height_mm, 0.0)

    def test_ignore_le_point_de_longueur_nulle(self) -> None:
        records = (
            _short(10) + _short(10)
            + _short(0) + _short(0)  # doublon au changement de couleur
            + _short(10) + _short(0)
        )
        motif = self._motif(records)

        self.assertEqual(len(motif.stitches), 2)
        self.assertTrue(all(s.length > 0 for s in motif.stitches))

    def test_coordonnees_negatives(self) -> None:
        records = _short(-10) + _short(-20) + _short(30) + _short(0)
        motif = self._motif(records)

        self.assertAlmostEqual(motif.stitches[0].x, -1.0)
        self.assertAlmostEqual(motif.stitches[0].y, -2.0)
        self.assertAlmostEqual(motif.stitches[0].length, 2.236, places=3)

    def test_lit_un_fichier_pec_seul(self) -> None:
        data = b"#PEC0001" + _pec_block(_short(10) + _short(0))
        design = read_pes_bytes(data)
        self.assertEqual(len(design.records), 1)
        self.assertEqual(design.records[0], PecRecord(10, 0, "stitch"))

    def test_refuse_une_signature_inconnue(self) -> None:
        with self.assertRaises(PesError):
            read_pes_bytes(b"NOTAPES!" + b"\x00" * 32)

    def test_refuse_un_bloc_tronque(self) -> None:
        with self.assertRaises(PesError):
            read_pes_bytes(b"#PEC0001" + b"LA:" + b"\x00" * 8)

    @staticmethod
    def _motif(records: bytes):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "motif.pes"
            path.write_bytes(_pes_file(records))
            return motif_from_pes(path)


if __name__ == "__main__":
    unittest.main()

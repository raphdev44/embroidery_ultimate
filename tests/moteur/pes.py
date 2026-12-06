"""Import d'un fichier PES/PEC de broderie (sans dépendance externe).

Le format PES contient un bloc PEC (``#PEC`` ou bloc pointé par l'en-tête PES)
qui décrit la séquence de points : points cousus, sauts, coupes et changements
de couleur. Ce module lit uniquement ce bloc, ce qui suffit pour tester un
fichier réel sur la Pfaff 750.

Conventions :

- les coordonnées PEC sont en 0,1 mm, cumulées depuis l'origine du fichier ;
- un point cousu devient un :class:`~tests.moteur.model.Stitch` de type RUN,
  car le fichier ne contient pas le type d'objet (satin / fill / run) ;
- les sauts et coupes deviennent des points JUMP / TRIM ;
- les changements de couleur incrémentent ``color_index`` ;
- ``metadata_complete=False`` : les règles qui exigent la géométrie de
  conception (largeur satin, densité, sous-couche, compensation) sont
  marquées non applicables plutôt que de produire un faux verdict.
"""

from __future__ import annotations

import math
import struct
from dataclasses import dataclass
from pathlib import Path

from .model import Motif, Stitch, StitchType

PES_MAGIC = b"#PES"
PEC_MAGIC = b"#PEC"
FLAG_LONG = 0x80
JUMP_CODE = 0x10
TRIM_CODE = 0x20
PEC_UNIT_MM = 0.1


class PesError(ValueError):
    """Fichier PES/PEC invalide ou tronqué."""


@dataclass(frozen=True)
class PecRecord:
    """Un enregistrement PEC : déplacement relatif et action."""

    dx: int
    dy: int
    kind: str  # "stitch", "jump", "trim", "color_change"


@dataclass(frozen=True)
class PecDesign:
    """Contenu utile d'un bloc PEC."""

    name: str
    records: tuple[PecRecord, ...]
    color_count: int
    color_change_count: int


def _u8(data: bytes, pos: int) -> int:
    if pos >= len(data):
        raise PesError("bloc PEC tronqué")
    return data[pos]


def _u24le(data: bytes, pos: int) -> int:
    if pos + 3 > len(data):
        raise PesError("bloc PEC tronqué")
    return data[pos] | (data[pos + 1] << 8) | (data[pos + 2] << 16)


def _signed7(value: int) -> int:
    return value - 128 if value > 63 else value


def _signed12(value: int) -> int:
    value &= 0xFFF
    return value - 0x1000 if value > 0x7FF else value


def _pec_offset(data: bytes) -> int:
    if len(data) < 12:
        raise PesError("fichier trop court pour être un PES")
    magic = data[:8]
    if magic == b"#PEC0001":
        return 8
    if not magic.startswith(PES_MAGIC):
        raise PesError(f"signature PES inconnue : {magic!r}")
    offset = struct.unpack_from("<I", data, 8)[0]
    if offset <= 0 or offset >= len(data):
        raise PesError(f"position du bloc PEC invalide : {offset}")
    return offset


def read_pes(path: str | Path) -> PecDesign:
    """Lit un fichier PES et renvoie ses enregistrements PEC."""
    raw = Path(path).read_bytes()
    return read_pes_bytes(raw)


def read_pes_bytes(data: bytes) -> PecDesign:
    """Lit un PES déjà chargé en mémoire."""
    offset = _pec_offset(data)
    pos = offset
    if data[pos : pos + 3] == b"LA:":
        pos += 3

    label = data[pos : pos + 16].decode("latin-1", errors="replace").strip("\x00 ")
    pos += 16
    pos += 0x0F
    pos += 2  # largeur/hauteur de l'icône PEC
    pos += 0x0C

    color_change_count = _u8(data, pos)
    pos += 1
    count_colors = 0 if color_change_count == 0xFF else color_change_count + 1
    pos += count_colors
    pos += 0x1D0 - color_change_count

    # La taille du bloc est utile pour valider la fin, mais on s'arrête sur le
    # terminateur 0xFF 0x00 comme le font les lecteurs PEC.
    _u24le(data, pos)
    pos += 3
    pos += 0x0B

    records: list[PecRecord] = []
    while True:
        if pos + 1 >= len(data):
            raise PesError("séquence de points PEC sans terminateur")
        val1 = _u8(data, pos)
        val2 = _u8(data, pos + 1)
        pos += 2

        if val1 == 0xFF and val2 == 0x00:
            break
        if val1 == 0xFE and val2 == 0xB0:
            pos += 1
            records.append(PecRecord(0, 0, "color_change"))
            continue

        jump = False
        trim = False
        if val1 & FLAG_LONG:
            trim = bool(val1 & TRIM_CODE)
            jump = bool(val1 & JUMP_CODE)
            dx = _signed12((val1 << 8) | val2)
            val2 = _u8(data, pos)
            pos += 1
        else:
            dx = _signed7(val1)

        if val2 & FLAG_LONG:
            trim = trim or bool(val2 & TRIM_CODE)
            jump = jump or bool(val2 & JUMP_CODE)
            val3 = _u8(data, pos)
            pos += 1
            dy = _signed12((val2 << 8) | val3)
        else:
            dy = _signed7(val2)

        if jump:
            kind = "jump"
        elif trim:
            kind = "trim"
        else:
            kind = "stitch"
        records.append(PecRecord(dx, dy, kind))

    return PecDesign(
        name=label,
        records=tuple(records),
        color_count=max(1, count_colors),
        color_change_count=sum(1 for r in records if r.kind == "color_change"),
    )


def motif_from_pes(path: str | Path) -> Motif:
    """Convertit un PES en :class:`Motif` testable par le dispositif."""
    design = read_pes(path)
    x = 0.0
    y = 0.0
    color_index = 0
    started = False
    stitches: list[Stitch] = []

    for record in design.records:
        if record.kind == "color_change":
            color_index += 1
            continue

        dx_mm = record.dx * PEC_UNIT_MM
        dy_mm = record.dy * PEC_UNIT_MM
        distance = math.hypot(dx_mm, dy_mm)
        next_x = x + dx_mm
        next_y = y + dy_mm

        if not started and record.kind == "jump":
            # Le ou les premiers déplacements positionnent le cadre : ce n'est
            # pas un saut de fil à proprement parler.
            x, y = next_x, next_y
            continue

        if not started and record.kind == "trim":
            x, y = next_x, next_y
            continue

        if record.kind == "trim":
            # Le TRIM est posé à la position courante, puis le fil se déplace.
            stitches.append(
                Stitch(
                    x=x,
                    y=y,
                    stitch_type=StitchType.TRIM,
                    color_index=color_index,
                )
            )
            if distance > 1e-9:
                stitches.append(
                    Stitch(
                        x=next_x,
                        y=next_y,
                        jump=distance,
                        stitch_type=StitchType.JUMP,
                        color_index=color_index,
                    )
                )
        elif record.kind == "jump":
            stitches.append(
                Stitch(
                    x=next_x,
                    y=next_y,
                    jump=distance,
                    stitch_type=StitchType.JUMP,
                    color_index=color_index,
                )
            )
        else:
            started = True
            # Certains PES insèrent un point de longueur nulle au changement de
            # couleur : il ne coud rien et fausserait la règle de longueur.
            if distance > 1e-9:
                stitches.append(
                    Stitch(
                        x=next_x,
                        y=next_y,
                        length=distance,
                        stitch_type=StitchType.RUN,
                        color_index=color_index,
                    )
                )

        x, y = next_x, next_y

    points = [(s.x, s.y) for s in stitches if s.stitch_type is not StitchType.TRIM]
    if points:
        min_x = min(p[0] for p in points)
        max_x = max(p[0] for p in points)
        min_y = min(p[1] for p in points)
        max_y = max(p[1] for p in points)
    else:
        min_x = max_x = min_y = max_y = 0.0
    width = max_x - min_x
    height = max_y - min_y

    return Motif(
        name=Path(path).stem or design.name or "motif_pes",
        stitches=stitches,
        width_mm=width,
        height_mm=height,
        area_mm2=width * height,
        metadata_complete=False,
    )

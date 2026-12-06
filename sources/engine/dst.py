"""Export DST Tajima (section 6.1 de la spec technique).

Structure produite :

- en-tête ASCII de 512 octets (LA, ST, CO, AX, AY, MX, MY, plus champs
  d'encombrement +X/-X/+Y/-Y et PD) ;
- enregistrements de 3 octets, coordonnées en unités de 0,1 mm encodées en
  ternaire pondéré ±1, ±3, ±9, ±27, ±81 ;
- un déplacement supérieur à 12,1 mm est découpé en plusieurs enregistrements ;
- codes de contrôle : jump 0x83, changement de couleur 0xC3, fin 0xF3.

L'encodage reprend la disposition de bits de référence du format DST
(pyembroidery) : l'axe Y est inversé dans le fichier.
"""

from __future__ import annotations

from .model import Motif, StitchType

DST_HEADER_SIZE = 512
DST_UNIT_PER_MM = 10.0
DST_MAX_DISPLACEMENT_UNITS = 121

FLAG_STITCH = 0
FLAG_JUMP = 1
FLAG_COLOR_CHANGE = 2
FLAG_END = 3
FLAG_TRIM = 4


def encode_record(dx: int, dy: int, flags: int) -> bytes:
    """Encode un enregistrement DST de 3 octets (dx, dy en unités de 0,1 mm)."""
    if not (-121 <= dx <= 121 and -121 <= dy <= 121):
        raise ValueError("déplacement hors portée (+/-121 unités)")

    x = dx
    y = -dy  # le format DST inverse l'axe Y
    b0 = b1 = b2 = 0

    if flags == FLAG_JUMP:
        b2 |= 0x80

    if flags in (FLAG_STITCH, FLAG_JUMP):
        b2 |= 0x03
        if x > 40:
            b2 |= 0x04
            x -= 81
        if x < -40:
            b2 |= 0x08
            x += 81
        if x > 13:
            b1 |= 0x04
            x -= 27
        if x < -13:
            b1 |= 0x08
            x += 27
        if x > 4:
            b0 |= 0x04
            x -= 9
        if x < -4:
            b0 |= 0x08
            x += 9
        if x > 1:
            b1 |= 0x01
            x -= 3
        if x < -1:
            b1 |= 0x02
            x += 3
        if x > 0:
            b0 |= 0x01
            x -= 1
        if x < 0:
            b0 |= 0x02
            x += 1
        if x != 0:
            raise ValueError("décomposition X impossible")

        if y > 40:
            b2 |= 0x20
            y -= 81
        if y < -40:
            b2 |= 0x10
            y += 81
        if y > 13:
            b1 |= 0x20
            y -= 27
        if y < -13:
            b1 |= 0x10
            y += 27
        if y > 4:
            b0 |= 0x20
            y -= 9
        if y < -4:
            b0 |= 0x10
            y += 9
        if y > 1:
            b1 |= 0x80
            y -= 3
        if y < -1:
            b1 |= 0x40
            y += 3
        if y > 0:
            b0 |= 0x80
            y -= 1
        if y < 0:
            b0 |= 0x40
            y += 1
        if y != 0:
            raise ValueError("décomposition Y impossible")

    elif flags == FLAG_COLOR_CHANGE:
        b2 = 0xC3
    elif flags == FLAG_END:
        b2 = 0xF3
    else:
        raise ValueError(f"drapeau DST inconnu : {flags}")

    return bytes((b0 & 0xFF, b1 & 0xFF, b2 & 0xFF))


def decode_record(record: bytes) -> tuple[int, int, int]:
    """Décode un enregistrement DST : (dx, dy en unités, drapeau)."""
    if len(record) != 3:
        raise ValueError("un enregistrement DST fait 3 octets")
    b0, b1, b2 = record[0], record[1], record[2]

    x = (
        ((b2 >> 2) & 1) * 81
        + ((b2 >> 3) & 1) * -81
        + ((b1 >> 2) & 1) * 27
        + ((b1 >> 3) & 1) * -27
        + ((b0 >> 2) & 1) * 9
        + ((b0 >> 3) & 1) * -9
        + ((b1 >> 0) & 1) * 3
        + ((b1 >> 1) & 1) * -3
        + ((b0 >> 0) & 1) * 1
        + ((b0 >> 1) & 1) * -1
    )
    y = (
        ((b2 >> 5) & 1) * 81
        + ((b2 >> 4) & 1) * -81
        + ((b1 >> 5) & 1) * 27
        + ((b1 >> 4) & 1) * -27
        + ((b0 >> 5) & 1) * 9
        + ((b0 >> 4) & 1) * -9
        + ((b1 >> 7) & 1) * 3
        + ((b1 >> 6) & 1) * -3
        + ((b0 >> 7) & 1) * 1
        + ((b0 >> 6) & 1) * -1
    )
    y = -y

    if b2 & 0xF3 == 0xF3:
        flag = FLAG_END
    elif b2 & 0xC3 == 0xC3:
        flag = FLAG_COLOR_CHANGE
    elif b2 & 0x83 == 0x83:
        flag = FLAG_JUMP
    else:
        flag = FLAG_STITCH
    return x, y, flag


def _movement_records(dx: int, dy: int, flags: int) -> list[bytes]:
    """Découpe un déplacement en enregistrements de portée <= 12,1 mm."""
    records: list[bytes] = []
    while dx != 0 or dy != 0:
        cx = max(-121, min(121, dx))
        cy = max(-121, min(121, dy))
        records.append(encode_record(cx, cy, flags))
        dx -= cx
        dy -= cy
    if not records:
        records.append(encode_record(0, 0, flags))
    return records


def _trim_records() -> list[bytes]:
    """Émule une coupe par trois jumps de déplacement net nul."""
    return [
        encode_record(2, 2, FLAG_JUMP),
        encode_record(-4, -4, FLAG_JUMP),
        encode_record(2, 2, FLAG_JUMP),
    ]


def _to_units(value_mm: float) -> int:
    return int(round(value_mm * DST_UNIT_PER_MM))


def _build_header(
    name: str,
    stitch_count: int,
    color_changes: int,
    min_x: int,
    min_y: int,
    max_x: int,
    max_y: int,
    ax: int,
    ay: int,
) -> bytes:
    safe_name = name.encode("ascii", "replace").decode("ascii")[:16]
    lines = [
        "LA:%-16s\r" % safe_name,
        "ST:%7d\r" % stitch_count,
        "CO:%3d\r" % color_changes,
        "+X:%5d\r" % abs(max_x),
        "-X:%5d\r" % abs(min_x),
        "+Y:%5d\r" % abs(max_y),
        "-Y:%5d\r" % abs(min_y),
        "AX:%s%5d\r" % ("+" if ax >= 0 else "-", abs(ax)),
        "AY:%s%5d\r" % ("+" if ay >= 0 else "-", abs(ay)),
        "MX:%5d\r" % abs(max_x),
        "MY:%5d\r" % abs(max_y),
        "PD:%6s\r" % "******",
    ]
    header = "".join(lines).encode("ascii")
    header += b"\x1a"
    if len(header) > DST_HEADER_SIZE:
        raise ValueError("en-tête DST trop long pour 512 octets")
    header += b" " * (DST_HEADER_SIZE - len(header))
    return header


def export_dst(motif: Motif) -> bytes:
    """Sérialise un motif au format DST Tajima."""
    stitches = motif.stitches

    if stitches:
        xs = [_to_units(s.x) for s in stitches]
        ys = [_to_units(s.y) for s in stitches]
        min_x, max_x = min(xs), max(xs)
        min_y, max_y = min(ys), max(ys)
    else:
        min_x = max_x = min_y = max_y = 0

    records: list[bytes] = []
    prev_x = prev_y = 0
    prev_color: int | None = None
    color_changes = 0

    for stitch in stitches:
        if prev_color is None:
            prev_color = stitch.color_index
        elif stitch.color_index != prev_color:
            records.append(encode_record(0, 0, FLAG_COLOR_CHANGE))
            color_changes += 1
            prev_color = stitch.color_index

        if stitch.stitch_type is StitchType.TRIM:
            records.extend(_trim_records())
            continue

        target_x = _to_units(stitch.x)
        target_y = _to_units(stitch.y)
        dx = target_x - prev_x
        dy = target_y - prev_y
        flag = FLAG_JUMP if stitch.stitch_type is StitchType.JUMP else FLAG_STITCH
        records.extend(_movement_records(dx, dy, flag))
        prev_x, prev_y = target_x, target_y

    header = _build_header(
        motif.name,
        len(records),
        color_changes,
        min_x,
        min_y,
        max_x,
        max_y,
        ax=prev_x,
        ay=-prev_y,
    )
    return header + b"".join(records) + encode_record(0, 0, FLAG_END)

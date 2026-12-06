"""Modèle de données du dispositif de test de motifs.

Représente un motif (fichier d'embroderie ou structure intermédiaire) et les
résultats de vérification. Cette couche est indépendante du format brut
(.DST/.PES/.JSON) : les adapters d'import vivent dans :mod:`tests.moteur.pes`
et :mod:`tests.moteur.io`.
"""

from __future__ import annotations

from dataclasses import dataclass, field
from enum import Enum


class StitchType(Enum):
    """Type de points du motif."""

    RUN = "run"          # point de liaison / travel
    SATIN = "satin"      # colonne
    FILL = "fill"        # tatami / remplissage
    ZIGZAG = "zigzag"
    JUMP = "jump"        # saut de fil (machine)
    TRIM = "trim"        # coupe de fil

    @property
    def is_covering(self) -> bool:
        """Types qui couvrent du tissu (satin/fill)."""
        return self in (StitchType.SATIN, StitchType.FILL)


@dataclass
class Stitch:
    """Un point (ou un saut/changement de couleur) du motif."""

    x: float = 0.0
    y: float = 0.0
    length: float = 0.0   # longueur du point (mm)
    width: float = 0.0    # largeur de colonne (mm) — satin uniquement
    spacing: float = 0.0  # pas entre les lignes de remplissage (mm)
    stitch_type: StitchType = StitchType.RUN
    underlayer: bool = False  # présence de sous-couche
    density: float = 0.0      # densité du remplissage (mm)
    jump: float = 0.0         # longueur de saut (mm)
    color_index: int = 0
    pull_compensation_mm: float = 0.0  # compensation traction (mm)


@dataclass
class Motif:
    """Un motif complet (tête de machine)."""

    name: str
    stitches: list[Stitch] = field(default_factory=list)
    width_mm: float = 0.0
    height_mm: float = 0.0
    area_mm2: float = 0.0  # surface de remplissage (mm²) pour le T7
    # False pour un fichier de broderie importé (.pes) : la séquence de points
    # est connue, mais pas les métadonnées de conception (largeur satin,
    # densité, sous-couche, compensation). Les règles concernées sont alors
    # marquées « non applicables » au lieu de passer ou d'échouer à tort.
    metadata_complete: bool = True

    @property
    def covering_stitches(self) -> list[Stitch]:
        return [s for s in self.stitches if s.stitch_type.is_covering]

    @property
    def total_stitch_length(self) -> float:
        return sum(s.length for s in self.stitches)

    def stitch_at(self, index: int) -> Stitch:
        return self.stitches[index]


def is_underlay_fill(stitch: Stitch) -> bool:
    """Vrai pour une passe de sous-couche tatami (pas la couverture).

    Le modèle ne stocke qu'un booléen ``underlayer``, porté aussi bien par la
    sous-couche que par la couverture qu'elle accompagne. L'espacement permet
    de distinguer les deux : une sous-couche tatami utilise 2 mm (ou plus),
    alors que la couverture reste dans 0,35–0,60 mm.
    """
    return (
        stitch.stitch_type is StitchType.FILL
        and stitch.underlayer
        and stitch.density >= 1.0
    )


@dataclass
class Signal:
    """Un signal de défaillance (KO) issu d'une règle."""

    test_id: str
    label: str
    observed: str
    threshold: str
    detail: str = ""


@dataclass
class TestResult:
    test_id: str
    label: str
    ok: bool
    signal: Signal | None = None
    applicable: bool = True

    @property
    def severity(self) -> str:
        if not self.applicable:
            return "N/A"
        return "KO" if not self.ok else "OK"


def not_applicable(test_id: str, label: str, reason: str) -> TestResult:
    """Résultat d'une règle non évaluable sur un fichier importé."""
    return TestResult(
        test_id=test_id,
        label=label,
        ok=True,
        applicable=False,
        signal=Signal(
            test_id=test_id,
            label=label,
            observed="Non applicable",
            threshold="—",
            detail=reason,
        ),
    )


@dataclass
class Report:
    """Rapport global du dispositif."""

    motif: Motif
    results: list[TestResult]

    @property
    def ok(self) -> bool:
        return all(r.ok for r in self.results)

    def signals(self) -> list[Signal]:
        return [r.signal for r in self.results if r.signal is not None]

    def __iter__(self):
        return iter(self.results)

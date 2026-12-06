"""Adaptateur du modèle de points existant + objet de séquençage.

Le POC validateur (`tests/moteur/model.py`) reste la source de vérité pour
`Motif`, `Stitch` et `StitchType`. Ce module se contente de les ré-exporter et
d'ajouter `StitchObject`, un groupe de points manipulable par l'ordonnanceur.
"""

from __future__ import annotations

from dataclasses import dataclass, field

from tests.moteur.model import Motif, Stitch, StitchType

Point = tuple[float, float]


@dataclass
class StitchObject:
    """Groupe atomique de points (une colonne satin, un fill, une sous-couche).

    L'ordonnanceur déplace des objets entiers : il ne réordonne jamais les
    points à l'intérieur d'un objet, ce qui préserverait la géométrie du motif.
    """

    stitches: list[Stitch] = field(default_factory=list)
    color_index: int = 0
    name: str = ""

    @property
    def entry(self) -> Point:
        """Point d'entrée (premier point) de l'objet."""
        if not self.stitches:
            return (0.0, 0.0)
        s = self.stitches[0]
        return (s.x, s.y)

    @property
    def exit(self) -> Point:
        """Point de sortie (dernier point) de l'objet."""
        if not self.stitches:
            return (0.0, 0.0)
        s = self.stitches[-1]
        return (s.x, s.y)

    def __len__(self) -> int:
        return len(self.stitches)

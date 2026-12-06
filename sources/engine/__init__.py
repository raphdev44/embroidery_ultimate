"""Moteur de broderie — Lot 1 (POC, Python stdlib uniquement).

Ce paquet réutilise la séquence de points du modèle existant
(`tests.moteur.model`) et fournit :

- générateurs satin / fill tatami ;
- sous-couche simplifiée (règle des 5 mm, angle à 90° pour le fill) ;
- ordonnancement par couleur (plus proche voisin + 2-opt borné) ;
- export DST Tajima.

Aucun module ne dépend d'une bibliothèque externe.
"""

from .model import Motif, Point, Stitch, StitchObject, StitchType
from .satin import generate_satin, pull_compensation_for_width
from .fill import generate_fill, generate_fill_underlay
from .underlay import needs_underlay, underlay_angle
from .sequencing import order_objects, route_cost, sequence_objects
from .compose import assemble_motif
from .dst import export_dst

__all__ = [
    "Motif",
    "Point",
    "Stitch",
    "StitchObject",
    "StitchType",
    "generate_satin",
    "pull_compensation_for_width",
    "generate_fill",
    "generate_fill_underlay",
    "needs_underlay",
    "underlay_angle",
    "order_objects",
    "route_cost",
    "sequence_objects",
    "assemble_motif",
    "export_dst",
]

__version__ = "0.1.0"

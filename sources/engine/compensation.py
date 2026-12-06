"""Compensation traction / poussée (section 4 de la spec technique).

La spec ne fournit pas de formule universelle. On applique ici le tableau
indicatif simplifié suivant :

| Largeur de colonne satin | Compensation |
|---|---|
| <= 2 mm (colonnes fines) | +0,15 mm |
| 2 -> 6 mm | +0,275 mm (milieu de 0,25-0,30) |
| > 6 mm (pique / large) | +0,40 mm |

Le seuil de 2 mm est inclus dans la bande 2-6 mm côté T6 existant ; la fonction
reste volontairement conservatrice pour ne pas casser la règle T6.
"""

from __future__ import annotations

PULL_COMP_FINE_MM = 0.15
PULL_COMP_MEDIUM_MM = 0.275
PULL_COMP_HEAVY_MM = 0.40


def pull_compensation_for_width(width_mm: float) -> float:
    """Retourne la compensation traction (mm) pour une largeur de colonne."""
    if width_mm <= 2.0:
        return PULL_COMP_FINE_MM
    if width_mm <= 6.0:
        return PULL_COMP_MEDIUM_MM
    return PULL_COMP_HEAVY_MM

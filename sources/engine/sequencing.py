"""Ordonnancement du plan de points (section 5 de la spec technique).

Stratégie :

1. regrouper les objets par couleur (ordre de première apparition) ;
2. dans chaque groupe, plus proche voisin ;
3. amélioration 2-opt bornée : toute inversion qui raccourcit le trajet est
   acceptée ; on s'arrête après 50 passes sans amélioration (et on exige au
   moins 3 nœuds) ;
4. entre deux objets de même couleur :
   - écart <= 2 mm : le fil est traîné (point RUN de liaison) ;
   - écart > 2 mm : commande JUMP explicite.
"""

from __future__ import annotations

from .geometry import distance
from .model import Stitch, StitchObject, StitchType

JUMP_THRESHOLD_MM = 2.0
TWO_OPT_NO_IMPROVE_LIMIT = 50
TWO_OPT_MIN_NODES = 3


def route_cost(objects: list[StitchObject]) -> float:
    """Longueur totale des connecteurs entre objets, dans l'ordre fourni."""
    cost = 0.0
    prev = None
    for obj in objects:
        if prev is not None:
            cost += distance(prev, obj.entry)
        prev = obj.exit
    return cost


def _nearest_neighbor(objects: list[StitchObject]) -> list[int]:
    remaining = set(range(len(objects)))
    order = [0]
    remaining.remove(0)
    prev = objects[0].exit
    while remaining:
        nxt = min(remaining, key=lambda i: (distance(prev, objects[i].entry), i))
        order.append(nxt)
        remaining.remove(nxt)
        prev = objects[nxt].exit
    return order


def _two_opt(order: list[int], objects: list[StitchObject]) -> list[int]:
    """2-opt borné : uniquement les inversions qui raccourcissent le trajet."""
    if len(order) < TWO_OPT_MIN_NODES:
        return list(order)

    best = list(order)
    best_cost = route_cost([objects[i] for i in best])
    no_improve = 0

    while no_improve < TWO_OPT_NO_IMPROVE_LIMIT:
        improved = False
        for i in range(1, len(best) - 1):
            for j in range(i + 1, len(best)):
                candidate = best[:i] + list(reversed(best[i : j + 1])) + best[j + 1 :]
                cost = route_cost([objects[k] for k in candidate])
                if cost + 1e-9 < best_cost:
                    best = candidate
                    best_cost = cost
                    improved = True
                    break
            if improved:
                break
        if improved:
            no_improve = 0
        else:
            no_improve += 1
    return best


def _group_by_color(objects: list[StitchObject]) -> list[list[StitchObject]]:
    color_order: list[int] = []
    groups: dict[int, list[StitchObject]] = {}
    for obj in objects:
        if obj.color_index not in groups:
            groups[obj.color_index] = []
            color_order.append(obj.color_index)
        groups[obj.color_index].append(obj)
    return [groups[c] for c in color_order]


def order_objects(objects: list[StitchObject], optimize: bool = True) -> list[StitchObject]:
    """Regroupe par couleur puis ordonne chaque groupe (voisin + 2-opt)."""
    ordered: list[StitchObject] = []
    for group in _group_by_color(objects):
        if optimize:
            idx = _two_opt(_nearest_neighbor(group), group)
            ordered.extend(group[i] for i in idx)
        else:
            ordered.extend(group)
    return ordered


def sequence_objects(
    objects: list[StitchObject],
    jump_threshold: float = JUMP_THRESHOLD_MM,
    optimize: bool = True,
) -> list[Stitch]:
    """Produit la séquence plate de points avec connecteurs RUN / JUMP."""
    if not objects:
        return []

    ordered = order_objects(objects, optimize=optimize)
    result: list[Stitch] = []
    prev_color: int | None = None
    prev_exit = None

    for obj in ordered:
        if obj.color_index != prev_color:
            prev_color = obj.color_index
            prev_exit = None

        if prev_exit is not None:
            gap = distance(prev_exit, obj.entry)
            if gap > 1e-9:
                if gap > jump_threshold:
                    result.append(
                        Stitch(
                            x=obj.entry[0],
                            y=obj.entry[1],
                            length=gap,
                            jump=gap,
                            stitch_type=StitchType.JUMP,
                            color_index=obj.color_index,
                        )
                    )
                else:
                    result.append(
                        Stitch(
                            x=obj.entry[0],
                            y=obj.entry[1],
                            length=gap,
                            stitch_type=StitchType.RUN,
                            color_index=obj.color_index,
                        )
                    )

        result.extend(obj.stitches)
        prev_exit = obj.exit

    return result

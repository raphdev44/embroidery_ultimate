"""Générateurs de motifs "fixtures" (bons et mauvais) pour le TDD.

Le flot de travail TDD est :
  1. Définir le test (règle)
  2. Créer un motif fixture (bon ou mauvais)
  3. Lancer le dispositif → il doit signaler le problème
  4. Implémenter la correction
  5. Relancer → vérification

Chaque fixture ci-dessous vise une règle précise du cahier des charges
(T1–T8).
"""

from __future__ import annotations

from .model import Motif, Stitch, StitchType


def _mk(name: str, stitches: list[Stitch], width: float, height: float, area: float) -> Motif:
    return Motif(name=name, stitches=stitches, width_mm=width, height_mm=height, area_mm2=area)


def base_stitches(**over: float):
    """Construction rapide: stitch(x, y, length, ...)"""
    return [
        Stitch(0.0, 0.0, length=2.0, stitch_type=StitchType.RUN, color_index=0),
        Stitch(2.0, 0.0, length=2.0, stitch_type=StitchType.RUN, color_index=0),
        Stitch(4.0, 0.0, length=2.0, stitch_type=StitchType.RUN, color_index=0),
    ]


# --- Fixtures de base ------------------------------------------------------

def motif_valide() -> Motif:
    """Motif sain (3 points run simples, aucun point défaillant)."""
    return _mk("motif_valide", base_stitches(), width=6.0, height=6.0, area=0.0)


# --- T1 --------------------------------------------------------------------
def t1_point_trop_court() -> Motif:
    s = base_stitches()
    s[0].length = 0.2  # < 0,5 mm → témoin
    return _mk("t1_point_trop_court", s, 6.0, 6.0, 0.0)


def t1_point_trop_long() -> Motif:
    s = base_stitches()
    s[2].length = 15.0  # > 12,1 mm → jump/automatique
    return _mk("t1_point_trop_long", s, 6.0, 6.0, 0.0)


# --- T2 --------------------------------------------------------------------
def t2_satin_trop_large() -> Motif:
    s = base_stitches()
    s[1].stitch_type = StitchType.SATIN
    s[1].width = 7.0  # > 5 mm → remplacé par fill
    return _mk("t2_satin_trop_large", s, 6.0, 6.0, 0.0)


def t2_satin_trop_fine() -> Motif:
    s = base_stitches()
    s[1].stitch_type = StitchType.SATIN
    s[1].width = 0.4  # < 0,8 mm
    return _mk("t2_satin_trop_fine", s, 6.0, 6.0, 0.0)


# --- T3 --------------------------------------------------------------------
def t3_remplissage_trop_dense() -> Motif:
    s = base_stitches()
    s[1].stitch_type = StitchType.FILL
    s[1].density = 0.75  # > 0,60 mm
    return _mk("t3_remplissage_trop_dense", s, 6.0, 6.0, 0.0)


def t3_remplissage_trop_faible() -> Motif:
    s = base_stitches()
    s[1].stitch_type = StitchType.FILL
    s[1].density = 0.20  # < 0,35 mm
    return _mk("t3_remplissage_trop_faible", s, 6.0, 6.0, 0.0)


# --- T4 --------------------------------------------------------------------
def t4_sans_sous_couche() -> Motif:
    s = base_stitches()
    s[1].stitch_type = StitchType.SATIN
    s[1].width = 6.0  # ≥ 5 mm mais pas de sous-couche
    return _mk("t4_sans_sous_couche", s, 6.0, 6.0, 0.0)


def t4_avec_sous_couche() -> Motif:
    s = base_stitches()
    s[1].stitch_type = StitchType.SATIN
    s[1].width = 6.0
    s[1].underlayer = True
    return _mk("t4_avec_sous_couche", s, 6.0, 6.0, 0.0)


# --- T5 --------------------------------------------------------------------
def t5_saut_machine_trop_long() -> Motif:
    s = base_stitches()
    s[1].stitch_type = StitchType.JUMP
    s[1].jump = 15.0  # > 12,1 mm
    return _mk("t5_saut_machine_trop_long", s, 6.0, 6.0, 0.0)


def t5_gap_non_mais_trie_en_run() -> Motif:
    s = base_stitches()
    s.append(Stitch(10.0, 0.0, length=2.0, stitch_type=StitchType.RUN, color_index=0))
    return _mk("t5_gap_non_mais_trie_en_run", s, 12.0, 6.0, 0.0)


# --- T6 --------------------------------------------------------------------
def t6_compensation_trop_basse() -> Motif:
    s = base_stitches()
    s[1].stitch_type = StitchType.SATIN
    s[1].width = 2.0
    s[1].pull_compensation_mm = 0.0  # attendu 0,15
    return _mk("t6_compensation_trop_basse", s, 6.0, 6.0, 0.0)


def t6_compensation_pique() -> Motif:
    s = base_stitches()
    s[1].stitch_type = StitchType.SATIN
    s[1].width = 8.0
    s[1].pull_compensation_mm = 0.40
    return _mk("t6_compensation_pique", s, 6.0, 6.0, 0.0)


# --- T7 --------------------------------------------------------------------
def t7_compteur_trop_faible() -> Motif:
    # 3 fill, surface=100mm², length=3, spacing=0,38 → théorique ≈ 87 points
    s = [
        Stitch(0.0, 0.0, length=3.0, spacing=0.38, stitch_type=StitchType.FILL, color_index=0),
        Stitch(3.0, 0.0, length=3.0, spacing=0.38, stitch_type=StitchType.FILL, color_index=0),
        Stitch(6.0, 0.0, length=3.0, spacing=0.38, stitch_type=StitchType.FILL, color_index=0),
    ]
    return _mk("t7_compteur_trop_faible", s, width=6.0, height=6.0, area=100.0)


def t7_compteur_ok() -> Motif:
    # 85 fill, surface=129mm², length=3, spacing=0,38 → théorique ≈ 85 points
    s = [Stitch(0.0, 0.0, length=3.0, spacing=0.38, stitch_type=StitchType.FILL, color_index=0) for _ in range(85)]
    return _mk("t7_compteur_ok", s, width=9.0, height=9.0, area=129.0)


# --- T8 --------------------------------------------------------------------
def t8_retour_arriere() -> Motif:
    """Un point de retour arrière vers le point de départ."""
    s = base_stitches()
    s.append(Stitch(0.0, 0.0, length=2.0, stitch_type=StitchType.RUN, color_index=0))
    return _mk("t8_retour_arriere", s, 6.0, 6.0, 0.0)


def t8_sans_retour_arriere() -> Motif:
    return base_stitches()


# --- T9 (Pfaff — taille) ----------------------------------------------------
def t9_taille_ok() -> Motif:
    """300 × 250 mm : dans la zone Grand Dream (360 × 350 mm)."""
    return _mk("t9_taille_ok", base_stitches(), width=300.0, height=250.0, area=0.0)


def t9_taille_trop_grande() -> Motif:
    """400 × 400 mm : dépasse la zone maximale de la Pfaff 750."""
    return _mk("t9_taille_trop_grande", base_stitches(), width=400.0, height=400.0, area=0.0)


# --- T10 (Pfaff — longueur de point) ---------------------------------------
def t10_point_trop_long_pfaff() -> Motif:
    s = base_stitches()
    s[1].length = 8.0  # > 6 mm, hors jump
    return _mk("t10_point_trop_long_pfaff", s, 6.0, 6.0, 0.0)


def t10_longueur_ok() -> Motif:
    s = base_stitches()
    s[1].length = 5.0  # <= 6 mm
    return _mk("t10_longueur_ok", s, 6.0, 6.0, 0.0)


# --- T11 (Pfaff — coupes et sauts longs) -----------------------------------
def t11_trop_de_coupes() -> Motif:
    s = [Stitch(0.0, 0.0, stitch_type=StitchType.TRIM, color_index=0) for _ in range(12)]
    return _mk("t11_trop_de_coupes", s, 6.0, 6.0, 0.0)


def t11_coupes_ok() -> Motif:
    s = [Stitch(0.0, 0.0, stitch_type=StitchType.TRIM, color_index=0) for _ in range(2)]
    return _mk("t11_coupes_ok", s, 6.0, 6.0, 0.0)


def t11_sauts_longs() -> Motif:
    s = [
        Stitch(0.0, 0.0, length=6.0, stitch_type=StitchType.JUMP, jump=6.0, color_index=0)
        for _ in range(12)
    ]
    return _mk("t11_sauts_longs", s, 6.0, 6.0, 0.0)

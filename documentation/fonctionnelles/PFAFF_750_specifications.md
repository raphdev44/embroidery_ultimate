# Spécifications Pfaff Creative Expression 750 — Synthèse pour le moteur de broderie

> Document de travail — Raph & Michel (Michmich)  
> Date : 2026-12-03  
> Source : `C:/DEV/projet_broderie/documentation/specs/PFAFF_Expression_750_technique.md`  
> Projet : `C:/DEV/projet_broderie/`

---

## 1. Contraintes mécaniques (à vérifier dans le moteur)

| Contrainte | Valeur Pfaff 750 | Impact moteur |
|---|---|---|
| Zone de broderie max (Grand Dream) | 360 × 350 mm | Le motif ne doit pas dépasser ces dimensions |
| Zone de broderie max (Deluxe) | 360 × 200 mm | Vérifier selon perle utilisée |
| Largeur de point max | 9 mm | Aucun point ne doit dépasser 9 mm |
| Longueur de point max | 6 mm | Aucun point ne doit dépasser 6 mm |
| Vitesse max | 1 050 pts/min | Impact sur le calcul de durée |
| Nombre d'aiguilles | 1 | Pas de multi-aiguilles |
| Multi-perles | Non | Une seule perle à la fois |

## 2. Formats supportés par la machine

| Format | Support | Remarque |
|---|---|---|
| .PES | Oui | Format Brother — le plus répandu |
| .DST | Oui | Format Tajima / industriel |
| .EXP / .ART | Oui | Pfaff/Melco (avec .INF pour couleurs) |
| .JEF | Oui | Janome/Elna |
| .VP3 / .VIP | Oui | Husqvarna Viking |
| .PCS | Oui | Pfaff ancien |
| .XXX | Oui | Singer |
| .HUS | Oui | Husqvarna Viking ancien |
| .SEW | Oui | Janome ancien |
| .CSD | Oui | Singer ancien |
| .EMB | — | Format édité Wilcom, NON utilisé par Pfaff |

> Le Pfaff 750 est un **client d'import** : il n'a pas de logique de numérisation native. Les designs sont soit intégrés, soit importés depuis un fichier.

## 3. Moteur de broderie Pfaff (ActivStitch™)

- **ActivStitch™** : mesure l'épaisseur du tissu, les réglages de fil et les conditions sous le pied pour réguler la tension en temps réel.
- **IDT™ (Integrated Dual Feed)** : double alimentation synchrone du tissu (haut et bas).
- **Hoop Scanning** : caméra de perle qui projette le motif en arrière-plan pour prévisualiser l'implantation.
- **Stitch Density** : densité ajustable sans modifier la longueur de point.
- **Resize Designs On Screen** : redimensionnement conserve la densité.

## 4. Règles de test à ajouter (proposition T9–T11)

### T9 — Zone de broderie
```python
def t9_zone_broderie(motif: Motif) -> TestResult:
    """Zone maxi Pfaff : 360×350 mm (Grand Dream) / 360×200 mm (Deluxe)."""
    max_w, max_h = 360.0, 350.0  # Grand Dream
    if motif.width_mm > max_w or motif.height_mm > max_h:
        return TestResult(test_id="T9", label="Zone de broderie", ok=False, ...)
    return TestResult(test_id="T9", label="Zone de broderie", ok=True)
```

### T10 — Longueur de point Pfaff
```python
def t10_longueur_point_pfaff(motif: Motif) -> TestResult:
    """Longueur maxi Pfaff : 6 mm."""
    for i, s in enumerate(motif.stitches):
        if s.length > 6.0:
            return TestResult(test_id="T10", label="Longueur Pfaff", ok=False, ...)
    return TestResult(test_id="T10", label="Longueur Pfaff", ok=True)
```

### T11 — Fréquence de coupes (trim)
```python
def t11_frequence_coupes(motif: Motif) -> TestResult:
    """Trop de coupes (trim) peut causer des problèmes d'enfilage."""
    trim_count = sum(1 for s in motif.stitches if s.stitch_type is StitchType.TRIM)
    if trim_count > 10:  # seuil à ajuster
        return TestResult(test_id="T11", label="Coupe excessive", ok=False, ...)
    return TestResult(test_id="T11", label="Coupe excessive", ok=True)
```

## 5. Recommandations par type de tissu

| Tissu | Stabilisateur recommandé | Note Pfaff |
|---|---|---|
| Tissu meuble / stretch | Tear-away ou water-soluble | IDT™ aide mais stabilisateur indispensable |
| Denim | Tear-away | ActivStitch™ régule la tension |
| Tricot | Water-soluble | IDT™ double alimentation |
| Cuir | Non supporté | Nécessite aiguille spécifique + sous-cout plus épais |
| Tissu fin | Tear-away léger | Tester sur échantillon |

## 6. Liens avec le dispositif de test existant

Le dispositif actuel (`C:/DEV/projet_broderie/tests/moteur/`) implémente T1–T8.  
Pour la conformité Pfaff 750, il faut ajouter T9–T11 et les fixtures correspondantes.

## 7. Source

- Fiche technique complète : `C:/DEV/projet_broderie/documentation/specs/PFAFF_Expression_750_technique.md`
- Voir aussi : `PROJET_BRODERIE.md` à la racine du dossier documentaire.
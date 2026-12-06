# Référence technique — formats de broderie (standard industriel 2026)

## Table de correspondance : format ↔ machine / usage

| Format | Marque principale | Type | Données couleur | Usage |
|---|---|---|---|---|
| **.DST** | Tajima, Barudan, SWF, Happy, Ricoma, ZSK, Toyota | Stitch-only | Non (changements de couleur uniquement) | Industriel, multi-têtes, commercial |
| **.PES** | Brother, Baby Lock | Stitch + couleur | Oui (couleurs + aperçu) | Domicile, boutique, petite production |
| **.EXP** | Melco, Bernina | Stitch | Limitée (avec .INF) | Commercial Melco, Bernina |
| **.JEF** | Janome, Elna | Stitch | Oui | Janome/Elna, utilisation domestique |
| **.VP3** | Husqvarna Viking, Pfaff | Stitch | Oui | Vaksque/SWF, Pfaff moderne |
| **.HUS / .VIP** | Husqvarna Viking / Pfaff anciens | Stitch | Oui | Mobiles anciens |
| **.XXX** | Singer (XL) | Stitch | Oui | Singer moderne |
| **.PCS** | Pfaff ancien | Stitch | Oui | Pfaff avant VP3 |
| **.SEW** | Janome/Elna ancien | Stitch | Oui | Janome ancien |
| **.CSD** | Singer/ Poem ancien | Stitch | Oui | Vieux Singer |
| **.PIC / .PEC** | Brother ancien | Stitch | Oui | Cartes Brother anciennes |
| **.ART** | BERNINA | Design editable | Oui | Logiciel BERNINA (export en .EXP) |
| **.EMB** | Wilcom | Design editable (natif) | Oui | Logiciel Wilcom (export de .DST/.PES) |
| **.PXF** | Tajima (Pulse) | Design editable | Oui | Logiciel Tajima/Pulse |

## Remarques
- **DST** : le plus stable pour l'industrie par "mots" — il n'y a pas de données de couleur. Apostrophe des machines multi-aiguilles.
- **PES** : les données de couleur sont intégrées — c'est le format de "boutique" (Brother/Baby Lock).
- **EXP** : précis, mais souvent utilisé avec un fichier .INF pour les couleurs.
- **JEF** : format du réseau Febiana (Janome/Elna), très répandu en Europe de l'Ouest.
- **ART / EMB** : des formats "éditables" — vous pouvez rouvrir le design, mais pas le brancher dessus (sont pas des fichiers de machines).
- **Les anciens formats (.HUS, .PCS, .SEW, .CSD, .PEC)** sont lus par beaucoup de logiciels mais doivent être convertis.

## Conseils de transition
- `DST` → `PES` : universel, entre Industriel et Domicile.
- `EXP` (.EXP/.ART) → `PES` : cas fréquent avec BERNINA.
- `JEF` → `DST` : cas avec Janome en petite série commerciale.
- Toujours vérifier la compatibilité de la machine cible avant le prime export.

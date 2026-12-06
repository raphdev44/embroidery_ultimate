# Technique — Moteur de numérisation (digitalisation)

> Veille technique, sources 2025/2026. Données récoltées pour le POC sur un moteur de broderie open-source, ciblant les artisans costumiers.
> Ce document décrit comment les moteurs concurrents calculent les points, les règles de calcul, les formats et les limites.

---

## 1. Vision d'ensemble — comment un moteur de broderie fonctionne

Un moteur de broderie ne "brode pas". Il transforme un objet vectoriel (ou image) en une **séquence chronologique de positions de l'aiguille** (coordonnées X/Y en 0.1 mm, plus commandes machine : jump, trim, stop, change de couleur), puis exporte ce plan dans un fichier (DST, PES…).

```
Artwork (SVG/vector/image) 
  → 1. Affectation type de point (satin / fill / run / zigzag)
  → 2. Angle, densité, sous-couche
  → 3. Compensation traction/poussée
  → 4. Ordonnancement (order des éléments, minimisation des sauts)
  → 5. Encodage du plan (DST / PES / JEF)
  → 6. Simulation et export pour la machine
```

---

## 2. Règles de génération des types de point

### 2.1 Satin (colonne)
| Paramètre | Valeur / règle | Origine |
|---|---|---|
| Largeur utile | **0,8 – 5 mm** (sur 0,5 à 10 mm selon sources). Au-delà de 5 mm, on passe en fill. | Embroidly, Ink/Stitch, digitizingguides |
| Espacement (zigzag peak-to-peak) | **0,40 mm** (40 wt) | Embroidly, Embird, Ink/Stitch |
| Angle | Perpendiculaire à l'axe de la ligne (ou à l'axe central du motif) | Embroidly, Ink/Stitch |
| Longueur du point (run) | 1,8–2,0 mm par défaut | Embroidly |
| Compensation traction (pull comp) | 2 mm wide → +0,15 mm ; 5-6 mm → +0,25-0,30 mm ; pique → +0,40 mm | Embroidly, Wilcom, DigitizingCraft |
| Split des colonnes larges | Colonnies > 7 mm découpées en segments plus courts (s'accords entre les rangs) | Ink/Stitch, Embroidly |
| Sous-couche | — | — |
| Randage (edge walk) | 2,5-4 mm : edge run simple ; 4 mm+ : edge run + zigzag | DigitizingCraft, EmbroidAI |
| Centre (centre run) | 1-3 mm : centre run (ligne médiane) ; sinon : aucune ou simple edge run | EmbroidAI, DigitizingCraft |

**Décomposition satin** (StitchCraft — implémentation open-source analogique) :
- Deux "rails" (bords) on parallèles, des "rungs" (échelles) relient les deux rails.
- Un couple de rails est défini par la paire de points de la colonne, mesuré perpendiculairement.
- Pull compensation : les rails s'éloignent de `pull_compensation_mm` + `pull_compensation_percent` du pourcentage de la largeur de la colonne.
- Angle de zigzag : chaque point est décalé de `zigzag_angle` (de −89° à 89°) par rapport à un angle "carré".
- Point A→B est une ligne droite, B→A est inclinée.

### 2.2 Fill (tatami / remplissage)
| Paramètre | Valeur / règle | Origine |
|---|---|---|
| Espacement des lignes | **0,40 mm** (40 wt) ; 2,5 lignes par millimètre | Embroidly, Embird, Ink/Stitch |
| Longueur du point | **3 mm** (par défaut) | Embroidly |
| Dernier point d'une ligne | Jusqu'à 1/4 plus long | Ink/Stitch, geekychris |
| Stagger (décalage) | Lignes décalées de 1/2 étage de point par rapport à la ligne précédente (motif brique) | Ink/Stitch |
| Sous-couche fill | Fill ouvert à ~90° par rapport au top, 2 mm d'espacement, sous-couche | Ink/Stitch, geekychris |
| Taille minimale sous-couche | Formations sous 25 mm² → aucune sous-couche | geekychris |
| Limites de densité | Coton 110-140 g/m² → 70-80% ; denim 220-320 → 85-95% ; jersey 140-200 → 60-70% | Alibaba (data market) |
| Contrainte de longueur minimale | Min 1,2 mm pour les fils fins | Alibaba AI digitizing |
| Max stepover (tissu fin) | ≤0,35 mm pour 200+ fils | Alibaba AI digitizing |

**Estimation du nombre de points (tatami)** :
- `area_per_stitch = stitch_length × row_spacing = 3,0 mm × 0,38 mm = 1,14 mm²` (ou 1,52 mm² avec 4,0 mm de longueur)
- `stitches = area / area_per_stitch`
- 1 sq inch = 645,16 mm² → 424-450 stitches/sq inch à 0,38 mm × 4,0 mm (1,52 mm²/stroke)
- **Sous-couche ≈ +15-35%** du total (edge run + tatami/grid)
- Ratio fil/point : 1,3-1,5 (fil consommé / longueur de point)

### 2.3 Point de liaison (running)
| Paramètre | Valeur / règle | Origine |
|---|---|---|
| Longueur minimale | **≥ 0,5 mm** (ne jamais être sous 0,5 mm) | EmbroideryHoopStore |
| Longueur recommandée | 1,8-2,0 mm | Embroidly |
| Usage | Lignes fines, travel, sous-couche | — |

---

## 3. Sous-couche (underlay) — l'architecture de la stabilité

| Type de sous-couche | Utilisation | Paramètres typiques |
|---|---|---|
| **Center run** | Colonnes fines (1-3 mm), lettrage fin | Ligne médiane, run |
| **Edge run** | Colonnes courbes 2-8 mm ; base des fills | 0,3-0,5 mm de marge intérieure |
| **Zigzag** | Satin 4 mm+ ; fills larges | Espacement 2 mm, angle perpendiculaire |
| **Tatami (fill)** | Fill (sous-couche) : point libre, espacement 2-4 mm, 90° par rapport au top | 1,8 mm d'espacement, longueur 2,5-3 mm |
| **Cross-hatch** | Tissus élastiques : deux angles séparés par 90° | `45 -45` |
| **German underlay** | Satin large + élastique : zigzag + contour | Les deux |

Règles d'or :
- **Ne jamais ignorer la sous-couche sur un objet > 5 mm dans une dimension** ;
- L'angle de la sous-couche est **antidroit** par rapport au point de couverture (Wilcom : "counter to, not necessarily exactly ninety degrees");
- Ne pas mettre en premier le zigzag, toujours l'edge run d'abord puis zigzag.

---

## 4. Compensation traction / poussée (push/pull)

| Facteur | Influence |
|---|---|
| Type de tissu | Tricot (stretch) → plus de comp. Que les tissus tricotés (feel) |
| Largeur de colonne | Plus la colonne est large, plus la traction est importante |
| Longueur du point | Plus le point est long, plus il tire |
| Sous-couche | Ajoute de la stabilité, réduit la nécessité de comp. |
| Nœud de point, stabilisant, hoop, vitesse | Tous influencent |

Règles indicatives (Wilcom, The Embroidery Coach, Absolute Digitizing) :

| Largeur de colonne satin | Pull compensation indicatif |
|---|---|
| 2 mm | +0,15 mm |
| 5-6 mm | +0,25 à 0,30 mm |
| Pique / élastique intense | +0,40 mm |
| Lettrage | 0,2-0,3 mm |

**Push compensation** : couper les extrémités selon la même mesure que la traction ajoutée. Exemple : si la traction est de +0,40 mm, on rétrograde le push d'environ 0,40 mm.

**Facteurs de calcul** :
- Certains logiciels proposent % (ex: +5%), d'autres en mm absolus.
- Il n'y a pas de formule universelle : le réglage vient de tests sur le vrai tissu.

---

## 5. Optimisation du cheminement (ordonnancement)

### 5.1 Objectif
Minimiser les sauts de fil, les longueurs de travel et les trims, en maintenant un ordre logique (même couleur ensemble, sous-couches d'abord, détails après).

### 5.2 Règles de base
- **Seuil de saut** : **2,0 mm** (si deux objets de la même couleur se terminent et commencent à moins de 2 mm, le fil est traîné comme un petit point ; sinon, saut) — Bernina V8, EmbroideryHoopStore
- **Longueur de saut machine** : 12,1 mm (Tajima-type), 12,7 mm (Barudan-type). Au-delà, le point est interprété comme un jump ;
- **Trim** = 3 sauts de suite (sur la plupart des machines, réglage par défaut 3, certains 5) — Embroidly, Embilliance, StitchCraft
- **Nombre de sauts de taille** : 5-50 mm (choisi sur la machine ou dans le logiciel) ; choisir un réglage élevé réduit les coups de couteau mais augmente les sauts visibles

### 5.3 Algorithmes
| Approche | Méthode | Résultat mesuré |
|---|---|---|
| Plus proche voisin (nearest-neighbor) | Chaque bloc se dirige vers le prochain plus proche | Simple, réduit les sauts (début) |
| 2-opt hill-climb | Inversion de morceaux pour réduire la longueur totale des connecteurs | Réduction % des sauts |
| Greedy nearest-free + 2-opt | Commande initiale par plus proche, puis inversion 2-opt pour améliorer | 2-opt > 500 itérations, tout ce qui ne donne pas de raccourcissement |
| Graph-based routing | Nœuds = segments, arcs = coût spatial ; routing contraint (Lin-Kernighan, Ant Colony, NSGA-II) | NP-hard, résolu par heuristiques |
| DT-GAT-PPO (robotics) | Graph Attention Network + Reinforcement Learning | -9,0% distance non productive, -15,4% sauts, -8,2% temps |

**Coût de l'ordre de couverture** (implémentation recommandée) :
- N×N matrix `cost[i][j]` = distance euclidienne minimale entre le point de sortie de i et l'entrée de j ;
- Diagonal = 0 ; seuil (~32000) pour interdits ;
- 2-opt : accepter toute inversion qui réduit la longueur totale ;
- Terminer après 50 pas sans amélioration ; exiger ≥3 nœuds.

**Règle de routage** :
- Préférences : sous-couches en premier, puis les fonds, puis les détails ;
- Même couleur regroupée ;
- Voir les "connecteurs" (jump vs run) : sous 2 mm → traîner (run), au-delà → saut ;
- Fusionner les objets qui se touchent (joinTolerance en mm) ; les sous-couches isolées dans la même couleur peuvent être mélangées.

---

## 6. Limites techniques des fichiers (DST / PES / jef)

### 6.1 DST (Tajima, standard industriel)
| Champ | Valeur |
|---|---|
| En-tête | 512 octets ASCII, champs `LA:` (nom), `ST:` (compte de points), `CO:` (changements de couleur), `AX/AY` (décalages), `MX/MY` (étendues) |
| Enregistrement de point | 3 octets (big-endian), X/Y en ternaire pondéré ±1,±3,±9,±27,±81 (unité 0,1 mm), drapeaux de contrôle |
| Portée par enregistrement | ±121 unités = **12,1 mm** |
| Codes | Jump `0x83`, changement de couleur `0xC3`, fin `0xF3` |
| Couleurs | **Non stockées** (lines `CO:` = nombre de changements) |
| Compression | Aucune |

### 6.2 PES (Brother, peut-être家庭)
| Champ | Valeur |
|---|---|
| En-tête | `#PES####` (4 caractères, version) |
| Bloc PEC | `#PEC` — contenant les données de point machines |
| Coordonnées | 16 bits signés (s16), unité 0,1 mm |
| Points normaux | 2 octets signés (dx, dy) |
| Grandes déplacements | Bit 0x80 → 12 bits (4 bits + octet suivant) |
| Saut | Bit 0x10 → jump (aiguille sans coudre) |
| Changement de couleur | Bytes `0xFE 0xB0` + index dans la liste des couleurs |
| Couleurs | Oui (liste des fils de la marque) |

### 6.3 JEF (Janome)
- Format japonais ; couleurs incluses dans la table fixe de fils.

### 6.4 Limite machine « invisible » critique
- **12,1 mm** (Tajima) / **12,7 mm** (Barudan) : un point de liaison qui dépasse devient un "jump" → trims internes, temps perdu, fil levé ;
- Les stitches de liaison doivent rester **< 7 mm** pour les vêtements (échappement, bijoux), **< 10 mm** pour les non-portables.

---

## 7. Comptabilité du point et fil

| Métrique | Formule / valeur |
|---|---|
| **Points par carré pouce** | 420-450 (tatami, 0,38 mm × 4 mm) |
| **Superficie par point** | `L_point × E_spacing` (ex: 4,0 mm × 0,38 mm = 1,52 mm²) |
| **Overhead sous-couche** | +15-35% du count (edge walk + tatami/grid) |
| **Ratio fil/point** | 1,3-1,5 (fil consommé / longueur de point) ; 1,4 normal pour les marchandises plates |
| **Cout au millier de points** | Prix en "K/1000" (milliers de points) |

### Exemple de calcul (POC)
- Design : 50×40 mm = 2000 mm², fill 65% = 1300 mm²
- Tatami : 1300 / 1,52 = **855 points** de couverture
- Sous-couche : ×1,22 (edge run + tatami) → 1043
- **Total ≈ 1 898 points** (couv. + sous-couche)
- Fil : 1898 × 1,4 = **2 657 mm fidèle** (≈2,7 m)

---

## 8. Moteur technologie conseillé pour le POC

| Composant | Choix | Pourquoi |
|---|---|---|
| **Langage moteur** | C++ ou Rust | Performances, cross-plateforme, calcul géométrique |
| **Interface** | Qt (C++) | Stable, multi-plateforme, professionnel |
| **Approche** | Algorithme open-source | `StitchCraft` (Rust), `Ink/Stitch` (Python/JS), `OpenStitch` (C#) |
| **Chapitre de la POC** | Implémenter : générateur de points + ordonnancement 2-opt + export DST | Cœur du moteur, vérifiable |
| **Format de sortie** | DST (Tajima) + test avec machine locale | Standard industriel, vérifiable |
| **Évaluation** | Nombre de points, temps de calcul, sauts, trims, simulation machine | Indicateurs objectifs |

### Contrainte de la POC
- **Cible** : artisan costumier, matériaux finis (coton, jersey, pique), colliers, accessoires
- **Taille** : idéalement < 100 mm² (360×200 mm = 72000 mm² selon perle Pfaff ou personal)
- **Nombre de points** : < 5 000-10 000 (au-delà, la production devient longue)

---

## 9. Indicateurs clés pour valider une POC

| Indicateur | Objectif |
|---|---|
| Nombre de points (mixte) | < 10 000 |
| Densité moyenne | 0,4-0,45 mm (couverture) + sous-couche |
| Sauts / pénibles | < 5% du nombre total |
| Longueur max de saut | < 12,1 mm (machine) |
| Temps de calcul | < 30 s pour un design de 100 mm² |
| Qualité | Aucun point cassé, aucun raccord mal aligné (sur machine) |
| Compatible | Exporter DST → machine locale validée |

---

## 10. Étapes de vérification pour la POC

1. **Générer** un motif (satin, fill, sous-couche) → fichier DST
2. **Importer** dans la machine locale et **coté couture**
3. **Compter** les points réels vs théorique (tolérance ±5%)
4. **Mesurer** la longueur des sauts vs la machine (12,1 mm)
5. **Vérifier** la simulation sur l'écran (pattern, éventuellement 3D)
6. **Ajuster** la densité et la sous-couche pour le matériau local

---

## 11. Sources

- Embroidly, "How Embroidery Digitizing Works: Stitches to Sewing Order" (2025/2026)
- Ink/Stitch, "Stitch Path Optimization", "Underlay", "Push/Pull Compensation" (inkstitch.org)
- StitchCraft, "algorithms/strokes.md", "algorithms/satin.md", "formats.md" (GitHub KaboomFox)
- OpenStitch, "2-opt minimum jump length" (GitHub cristianonescu/OpenStitch)
- Wilcom docs, "Apply automatic pull compensation" (docs.wilcom.com)
- EmbroideryHoopStore, "Digitizing That Actually Stitches Out" (jump threshold 12,1 mm)
- Smoothieware, "Embroidery Machine Control" (jump/trim encoding)
- DecisionTreeClassifier (fruit) : Jiang (2026) "Digital twin-driven GAT and PPO for semantic fidelity preserving robotic embroidery path optimization" — J. Engineering and Applied Science, vat.ft.tul.cz, Springer, bioengineer.org
- Alibaba Product Insights, "AI-generated embroidery patterns vs SVG Import" (density mapping, satin 0,35 mm, fill 0,45 mm)
- MerchToolkit, "Embroidery Stitch Count Formula" (tatami, 424-450 stitches/sq inch)
- Embroidery Legacy, "Satin Stitch Explained" (1,5-10 mm width limit)
- Embroad.ai, "How Embroidery Digitizing Works" (satin 0,40 mm, tatami 0,40 mm)
- Machine formats : DST (Tajima), PES (Brother), JEF (Janome) — file-extensions.com, stitchtoolbox.com

---

> *Document de veille numérique pour la POC. À adapter selon les résultats de la machine locale.*

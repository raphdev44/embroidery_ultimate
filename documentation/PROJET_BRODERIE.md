# Projet Broderie — Documentation et suivi (Michel / Michmich)

Date : 2026-12-03 (UTC+01:00)  
Contexte : échanges avec Raph autour du logiciel de broderie, de sa machine Pfaff Creative Expression 750, et de la vérification de l’outil de test de motif de broderie.

---

## 1. Machine — Pfaff Creative Expression 750

| Champ | Valeur |
|---|---|
| Nom complet | PFAFF® *creative expression™* 750 |
| Fabricant | PFAFF (Singer Sourcing Limited) |
| Type | Machine à coudre et à broder électronique / informatisée |
| Unité de broderie | Incluse |
| Groupe machine | PFAFF Machine Group J (IDT™ Original) |
| Poids total | ~14,7 kg |
| Vitesse de couture max | 1 050 pts/min (certaines sources : 1 000) |
| Écran tactile | 8" (203 mm) couleur capacitive |
| Connectivité | 1 port USB + Wi-Fi CREATIVATE™ |
| Taille maxi broderie | 360 × 350 mm (perle Grand Dream optionnelle) ; ~360 × 360 mm (perle Deluxe 360×200) |
| Largeur de point max | 9 mm |
| Longueur de point max | 6 mm |
| Designs intégrés | 638 (parfois 789 selon sources) |
| Polices de broderie | 8 |
| Polices de couture | 6 |
| Moteur broderie | ActivStitch™ (tension temps réel), IDT™ (double alimentation), Hoop Scanning (caméra de perle) |
| Formats supportés | PES, DST, EXP/ART, JEF, VP3/VIP, PCS, XXX, SEW, CSD, HUS |
| Non supporté | EMB natif (format éditable Wilcom, non utilisé par Pfaff) |
| Limites | Une seule aiguille, pas de cuir, pas de multi-perles, pas de numérisation native |
| Bonne pratique | Exporter en PES depuis un logiciel externe, utiliser stabilisateurs, tester sur échantillon |
| Source locale | `C:/DEV/projet_broderie/documentation/specs/PFAFF_Expression_750_technique.md` |

---

## 2. Consignes enregistrées (Raph → Michel)

- Répondre toujours en français.
- Documenter toutes les informations échangées autour de ce projet (markdown).
- Retrouver toute la documentation déjà produite sur les logiciels de broderie et les spécifications Pfaff.
- Vérifier que l’outil de test de motif de broderie (créé hier soir) prend bien en compte les spécificités de la machine (épaisseurs, coupes, zones trop épaisses, trop de coupes, etc.) pour détecter ce qui passerait mal sur la Pfaff 750.
- Le développement du logiciel de broderie est délégué à OpenCode.

---

## 3. Documentation Markdown (classée le 05/12/2026 dans `C:/DEV/projet_broderie/documentation/`)

Tous les fichiers sont au format Markdown et classés sous `C:/DEV/projet_broderie/documentation/` : fiches des logiciels concurrents dans `logiciels/`, briefs du nouveau logiciel dans `fonctionnelles/`, spec du moteur dans `techniques/`, fiche technique Pfaff dans `specs/`.

### Fiche machine
- `specs/PFAFF_Expression_750_technique.md` — fiche technique complète de la Pfaff Creative Expression 750.

### Références générales
- `README.md` — index des 13 logiciels + synthèse marché.
- `REFERENCES_formats.md` — table de correspondance formats ↔ machines (DST, PES, EXP, JEF, VP3, PCS, XXX, SEW, CSD, HUS, EMB, PXF…).
- `SELECTION_tableau.md` — quel logiciel pour quel besoin (par profil, facteurs de décision, évolution).
- `PRODUCTION_BRIF_Nouveau_logiciel.md` — brief V1 (vision, concurrentiel).
- `PRODUCTION_BRIF_Nouveau_logiciel_V2.md` — brief V2 (artisans costumiers, open-source, multiplateforme).
- `TECHNICAL_SPEC_DIGITIZATION_ENGINE.md` — spécification technique du moteur de numérisation (règles satin, fill, sous-couche, compensation, formats).

### Fiches logicielles (13)
1. `wilcom-embroiderystudio.md`
2. `hatch-embroidery.md`
3. `brother-pe-design11.md`
4. `embird.md`
5. `bernina-embroidery-software-v9.md`
6. `tajima-dg17-pulse.md`
7. `floriani-total-control-u.md`
8. `janome-artistic-digitizer.md`
9. `embrilliance-stitchartist.md`
10. `stitch-era-universal.md`
11. `inkstitch.md`
12. `embroidery-legacy.md`
13. `mysweenet.md`

---

## 4. À vérifier / actions (outil de test de motif de broderie)

- Identifier le fichier de test créé hier soir (probablement dans `img2stitch/tests/` ou `Projets/img2stitch/`).
- Vérifier qu’il prend en compte :
  - taille maxi 360 × 350 mm (ou 360 × 200 mm selon perle),
  - largeur de point max 9 mm, longueur max 6 mm,
  - densité, compensation de tirage, sous-couche,
  - formats export compatibles Pfaff (PES, DST, JEF…),
  - zones trop épaisses (tissus meubles, stabilisateurs requis),
  - trop de coupes (trim excessive),
  - stabilisateur nécessaire (tear-away / water-soluble).
- Détecter ce qui passerait mal sur la Pfaff 750 (dépassement de zone, densité non adaptée, coupe trop fréquente, tissu non supporté).
- Déléguer l’implémentation des fonctionnalités manquantes à OpenCode.

---

## 5. Journal des échanges (résumé)

- 2026-12-03 : Raph communique le modèle **Pfaff Creative Expression 750**.
- Consignes : répondre en français, documenter tout, retrouver la doc existante, vérifier l’outil de test, déléguer le dev à OpenCode.
- Michel : documentation consolidée dans ce fichier ; recherche des fiches Markdown effectuée ; aucune machine spécifique trouvée dans l’historique de conversation avant ce message.
- 2026-12-05 : documentation classée dans `C:/DEV/projet_broderie/documentation/` (`logiciels/`, `fonctionnelles/`, `techniques/`, `specs/`) ; ancien dossier `03_Outils/embroidee-logiciels/` supprimé après déplacement des 21 fichiers.
- 2026-12-05 : spécifications fonctionnelles du logiciel cible rédigées dans `fonctionnelles/SPECIFICATIONS_FONCTIONNELLES.md` à partir de la veille `logiciels/` (13 fiches) et du brief V2.
- 2026-12-05 : priorisation et backlog constitués dans `fonctionnelles/BACKLOG.md` (MVP = boucle SVG → presets → génération → qualité → aperçu → export DST vérifié ; sprints 1 à 4 jusqu’au MVP).
- 2026-12-05 : stack technique actée par Raph — application en **Lazarus** (Free Pascal/LCL, `C:\lazarus` vérifié, FPC 3.2.2) ; décision dans `techniques/DECISION_STACK_LAZARUS.md`, moteur Python du lot 1 conservé pour le MVP via CLI.
- 2026-12-05 : raffinage du lot 1 avec le PO — stories détaillées dans `fonctionnelles/USER_STORIES_LOT1.md` ; décisions PO : portage Pascal du moteur dès le lot 1 (remplace la CLI Python), Windows d’abord, SVG+PNG en affichage seul. `DECISION_STACK_LAZARUS.md` et `BACKLOG.md` corrigés en conséquence.
- 2026-12-05 : périmètre du lot 1 confirmé par le PO (« oui ») — Sprint 1 du backlog, jalons J1-J3 ; question §8-1 des stories résolue et consignée dans `USER_STORIES_LOT1.md`.
- 2026-12-05 : J1 livré par Freebuff (squelette Lazarus `sources/ui/`, chargeur SVG/PNG/JPEG, zoom/pan) ; vérifié par Michel — `lazbuild --build-all` OK (0 erreur), exécutable lancé et arrêté proprement (fenêtre « Projet broderie »), `sources/engine/` et `documentation/logiciels/` intacts ; interactions GUI (dialogue, glisser-déposer, zoom centré) restent à valider par le PO.
- 2026-12-05 : J2 livré par Freebuff (moteur Pascal `sources/engine_pascal/`, vue Motif, motif de démonstration) ; vérifié par Michel — build complet OK, harnais Pascal rebuildé et relancé : 44 vérifications, 0 échec, parité oracle exacte sur les fixtures (satin 152, fill 50×40 avec sous-couche 2078, démo 739 points), pytest Python 70 passed, oracle Python intact ; interactions vue Motif (menu démo, bascule de vues, zoom/pan, compteur) restent à valider par le PO.
- 2026-12-05 : J3 livré par Freebuff (sequencing + export DST Pascal, menu d’export, légende sous-couche corrigée) ; vérifié par Michel — build complet OK, harnais rebuildé : 95 vérifications, 0 échec, pytest 70 passed, DST de démonstration Python vs Pascal identique octet pour octet (2741 octets, SHA-256 0b221f92…) reproduit indépendamment ; export via le dialogue et rendu sur machine restent à valider par le PO.
- 2026-12-05 : à la demande du PO, le Sprint 3 est redéfini — bases de l’interface graphique définitive (shell, modes Assister/Créer/Expert, design tokens) avec les deux premiers parcours utilisateurs (Assister « Première broderie » et Créer artisan) ; l’aperçu/simulation deviennent l’étape Aperçu des parcours, le tri des couleurs passe au post-MVP (BL-510). `BACKLOG.md` mis à jour.
- 2026-12-06 : diagnostic digitalisation bitmap consigné (`documentation/techniques/DIAGNOSTIC_DIGITALISATION_BITMAP.md`) — causes des résultats médiocres : classification par boîte englobante (satin rectangulaire), fond intérieur non retiré, quantification RGB fragmentée sur image texturée, trous non soustraits, angle de fill fixe 0° ; protos img2stitch Express relus en comparatif à la demande du PO (règles wizard documentées : fond par couleur de bord, épaisseur par disque inscrit, ordre satin→fill→contours) sans reprise de code.
- 2026-12-06 : prompt bitmap v3 préparé (`documentation/fonctionnelles/PROMPT_FREEBUFF_DIGITALISATION_BITMAP_V3.md`) à la demande du PO — mode ligne dédié (détection auto quasi-monochrome, satin/run sur squelette), invariants durs de génération (aucun segment hors jump au-dessus de la limite du profil, fills serpentins avec jumps entre intervalles), et **suppression de la couleur de fond activée par défaut** (case cochée, portée « toutes zones » en mode ligne) comme sur l’assistant concurrent ; prompts bitmap v1/v2 superseded.
- 2026-12-06 : décision PO sur l’icône de référence — rendu par défaut = icône complète propre (cerceau + aiguille + fil + fleur, fond intérieur retiré) ; prompt v2 corrigé sauvegardé (`documentation/fonctionnelles/PROMPT_FREEBUFF_DIGITALISATION_BITMAP_V2.md`), l’ancien prompt bitmap est superseded (il réutilisait l’affectation par boîte englobante, maillon fautif pour le raster).
- 2026-12-06 : spécifications techniques des aperçus rapide/réaliste rédigées (`documentation/techniques/SPECIFICATIONS_TECHNIQUES_APERCUS.md`) — état global partagé + switch sur chaque écran affichant un motif (PatternCanvas), zoom/pan/simulation/sélection préservés au toggle ; aucun code touché (Freebuff sur le bitmap en parallèle).
- 2026-12-06 : prompt Freebuff digitalisation bitmap préparé (`documentation/fonctionnelles/PROMPT_FREEBUFF_DIGITALISATION_BITMAP.md`) — sources : veille PhotoStitch/Sfumato + moteur Rust actuel (segmentation → contours → assign_artwork existant) ; inspection/copie d’img2stitch explicitement interdite dans le prompt (une session background précédente était partie lire l’ancien labo et a planté sans livrable — corrigé à la demande du PO).
- 2026-12-05 : redémarrage architecture acté par le PO — Rust (back) + front web (`techniques/DECISION_ARCHITECTURE_RUST_WEB.md`) ; les outils de vibe coding gèrent mal Lazarus, les Sprints 1-4 Lazarus et leurs prompts sont superseded. **Code Lazarus supprimé sur demande du PO** (`sources/ui/`, `sources/engine_pascal/`, jamais commité) ; conservés : spec, backlog affiné, oracle Python (70 tests pytest), traces des vérifications J1-J3 au présent journal.

---

## 6. Source des fichiers locaux

Tous les fichiers cités se trouvent sous `C:/DEV/projet_broderie/documentation/`.

Ce fichier doit être mis à jour à chaque nouvel échange sur ce projet.


## 5. Emplacement du projet

Le projet de moteur de broderie se trouve à **`C:/DEV/projet_broderie/`**.  
Ne pas confondre avec le dossier `img2stitch` qui était un laboratoire d'expérimentation séparé et sans rapport avec ce projet en cours.

Voir l'arborescence :
- `documentation/` — specs fonctionnelles et techniques (encodes à rédiger)
- `sources/` — moteur, UI, outils (code à écrire)
- `tests/` — tests unitaires, d'intégration, du moteur (code POC existant)

Tous les échanges et livrables de ce projet doivent êtreréférencés depuis cet emplacement.



## 6. Analyse de compatibilité — Pfaff Creative Expression 750

### Dispositif de test de motifs (projet `C:/DEV/projet_broderie/tests/moteur/`)
Le dispositif actuel implémente 11 règles (T1–T11) de vérification génériques pour les motifs de broderie.

#### ✅ Ce qui est couvert (en partie)
- **Largeur de point** : T2 vérifie 0,8–5 mm (plus restrictif que les 9 mm max Pfaff, donc compatible mais limitant)
- **Longueur de point** : T1 vérifie 0,5–12,1 mm (dépasse la limite Pfaff de 6 mm ; non contraignant pour Pfaff mais pas vérifié)
- **Densité** : T3 vérifie 0,35–0,60 mm (recommandé pour Pfaff)
- **Sous-couche** : T4 vérifie présence si ≥ 5 mm (Pfaff recommande stabilisateur pour tissus meubles)
- **Sauts de fil** : T5 vérifie jumps < 12,1 mm (Pfaff non spécifié mais compatible)
- **Compensation traction** : T6 vérifie selon largeur (Pfaff ActivStitch™ régule en temps réel, mais la règle vérifie des valeurs statiques)

#### ❌ Ce qui MANQUE pour Pfaff 750
1. **Taille maximale de broderie** : Aucune règle ne vérifie que width_mm ≤ 360 mm et height_mm ≤ 350 mm (perle Grand Dream) ou ≤ 360×200 mm (perle Deluxe).
2. **Largeur de point max 9 mm** : T2 vérifie seulement 0,8–5 mm (plus bas que le max Pfaff). Pas de vérification `width > 9 mm`.
3. **Longueur de point max 6 mm** : T1 autorise jusqu'à 12,1 mm. Pour Pfaff, toute longueur > 6 mm serait anormale.
4. **Formats d'export** : Aucune règle ne vérifie la compatibilité avec formats Pfaff (PES, DST, JEF).
5. **Stabilisateur / tissu meuble** : T4 mentionne sous-couche, mais pas de vérification tissu/meuble/stabilisateur.
6. **Fréquence de coupes (trim)** : Aucune règle ne compte les commandes TRIM.
7. **Zone de brodeuse / hoop scanning** : Pfaff dispose d'une caméra de perle non modélisée.
8. **Tension automatique ActivStitch™** : Non modélisée (régulation en temps réel non capturée).

#### Recommandations (Niveau 1)
- **Règle T9** : Vérifier que `width_mm ≤ 360` et `height_mm ≤ 350` (Grand Dream) / `≤ 360×200` (Deluxe).
- **Règle T10** : Vérifier que aucune longueur de point ne dépasse 6 mm (limite Pfaff).
- **Règle T11** : Détecter les points de type TRIM dont la longueur dépasse un seuil (ex: > 5 mm).

#### Mise à jour 2026-12-05 — Lot 1 (règles T9–T11 implémentées)
- `tests/moteur/rules.py` : T9 (taille ≤ 360 × 350 mm ; variante Deluxe 360 × 200 en constante), T10 (longueur > 6 mm hors jump), T11 (> 10 coupes TRIM ou > 10 jumps ≥ 5 mm). Les trois règles sont enregistrées dans `ALL_RULES`.
- `tests/moteur/fixtures.py` : fixtures OK/KO `t9_*`, `t10_*`, `t11_*`.
- `sources/engine/` : package moteur Python stdlib (satin, fill tatami, sous-couche, ordonnancement voisin + 2-opt, export DST).
- `tests/unit/` : couverture satin, fill/sous-couche, ordonnancement, DST et T9–T11 via `python -m unittest discover`.

Toutes les informations ont été documentées en français dans le fichier `PROJET_BRODERIE.md` à la racine de `documentation/` dans `C:/DEV/projet_broderie/`.

---

## 7. Mise à jour 2026-12-05 — Validation du moteur par le dispositif de test

### Test de bout en bout
- Motif généré par `sources/engine/` : colonne satin 3 mm (40 mm de long) + remplissage tatami 50 × 40 mm avec sous-couche à 90° et changement de couleur.
- Résultat : **2 280 points**, encombrement **109,5 × 49,5 mm**, export DST de **7 373 octets**.
- Motif sérialisé en JSON puis rechargé par le dispositif (`python -m tests.moteur --motif ...`) :
  **OK — 11/11 règles passées (T1 à T11)**.
- Contre-test volontaire (colonne satin de 7 mm, hors norme) : **KO — 8/11**,
  règles déclenchées : **T2** (largeur satin > 5 mm), **T4** (≥ 5 mm sans sous-couche),
  **T10** (longueur de point 7,4 mm > 6 mm Pfaff). Le dispositif détecte donc bien
  les défauts réels.

### Corrections apportées au dispositif de test pendant la validation
- `tests/moteur/__main__.py` : `python -m tests.moteur` n'appelait pas le CLI (aucune sortie) ;
  ajout de `SystemExit(cli.main())`.
- `tests/moteur/io.py` : l'export JSON ne sérialisait pas `StitchType` (`TypeError`) et
  l'import ne restaurait pas l'enum ; conversion aller-retour ajoutée.
- `tests/moteur/report.py` : badge toujours `[KO]`, libellé `T` doublé, résultat global
  inversé et recommandation « aucun ajustement » sur les échecs ; rendu corrigé.
- `tests/moteur/fixtures.py` : `base_stitches` avait des écarts de 3 mm pour des points
  déclarés à 2 mm (faux positif T5) ; coordonnées alignées sur la longueur réelle.
- `tests/moteur/rules.py` : T5 signale désormais les écarts **> 2 mm** (et non ≥ 2 mm),
  en cohérence avec le seuil RUN/JUMP de l'ordonnanceur.

### Tests automatisés
- Ajout de `tests/unit/test_io.py` (aller-retour JSON), `tests/unit/test_report.py`
  (rendu OK/KO) et `tests/integration/test_engine_dispositif.py` (moteur → JSON → 11 règles + DST).
- `python -m unittest discover` : **36 tests, tous OK**.

---

## 8. Mise à jour 2026-12-05 — Rapport enrichi, scores et dashboard

Le testeur ne se contente plus de lister les règles : il produit un **rapport
complet** (faits mesurés + scores + verdict) utilisable à la main, en terminal et
en intégration continue.

### 8.1 Quatre formats, un seul moteur d'évaluation

| Format | Usage | Sortie |
|---|---|---|
| `console` (défaut) | lecture humaine, session OpenCode | texte structuré, couleurs ANSI désactivables |
| `json` | CI, scripts, archivage | document stable `projet_broderie/rapport-moteur/1` |
| `html` | dashboard visuel | fichier autonome (CSS inline, aperçu SVG inline, aucun JavaScript, aucune ressource externe) |
| `svg` | aperçu seul | représentation vectorielle du motif, réutilisable dans un document |
| `all` | CI complète | console + dashboard HTML + JSON + SVG |

Commandes :

```powershell
# Rapport console
python -m tests.moteur --motif motif.json

# Dashboard HTML prêt à ouvrir
python -m tests.moteur --motif motif.json --format html --output rapports/dashboard.html

# Aperçu vectoriel seul
python -m tests.moteur --motif motif.json --format svg --output rapports/apercu.svg

# CI : JSON + HTML + SVG dans un dossier, échec si score < 85
python -m tests.moteur --motif motif.json --format all --output rapports/ --fail-under 85 --quiet

# Comparer une fixture de défaut
python -m tests.moteur --fixture t10_point_trop_long_pfaff --no-color
```

Codes retour : `0` si toutes les règles passent **et** si le score global atteint
`--fail-under` ; `1` sinon. `--quiet` masque le rapport console (utile en CI).

### 8.2 Métriques mesurées (`tests/moteur/metrics.py`)

Toutes les valeurs sont calculées sur la séquence réelle de points, sans seuil
caché ; les seuils Pfaff sont appliqués ensuite par les règles et le scoring.

- **Volume** : points totaux, points productifs (run/satin/fill/zigzag), sauts, coupes,
  changements de couleur, sections, répartition satin/fill/run/zigzag.
- **Couleurs** : par fil (index, points, longueur, sections, sauts, coupes), nombre de
  fils et de changements.
- **Mouvements** : nombre de sauts, longueur totale/max, sauts longs (≥ 5 mm),
  sauts critiques (≥ 12,1 mm), coupes et sauts pour 1 000 points, déplacements
  implicites suspects (> 2 mm hors JUMP).
- **Longueurs** : longueur totale de point, fil estimé (× 1,4), points < 0,5 mm,
  points > 6 mm et > 9 mm.
- **Remplissage** : largeur satin min/moy/max, espacement satin moyen, densité tatami
  min/moy/max, écarts de compensation de traction.
- **Sous-couches** : couverture avec/sans sous-couche, ratio fill et satin large,
  conformité T4.
- **Synthèse** : densité points/cm² (boîte englobante), temps estimé.

Hypothèses de temps et de fil, affichées dans le dashboard pour rester transparentes :
1 050 points/min, +20 s par changement de couleur, +4 s par coupe, fil = longueur
productive × 1,4.

### 8.3 Scores explicables (`tests/moteur/scoring.py`)

Chaque score part de 100 et retire des points selon des pénalités listées dans le
rapport (`−X pts — raison`). Aucune note « magique ».

| Score | Poids | Ce qu'il mesure |
|---|---|---|
| Conformité machine | 35 % | règles T1–T11 (pénalité = poids de la règle en échec) |
| Fiabilité / risque machine | 25 % | sauts critiques/longs, coupes, points extrêmes, densités, sous-couches, points/cm² |
| Qualité de rendu | 25 % | sous-couches, densités tatami, largeurs satin, compensation, points hors plage |
| Efficacité / vitesse | 15 % | événements non productifs, sauts et coupes pour 1 000 points, changements de couleur, temps estimé |

Garde-fous de verdict :

- échec **T9/T10** (zone machine, longueur de point Pfaff) → verdict **NE PAS BRODER**
  et score global **plafonné à 49/100** (note E) ;
- motif **vide** (aucun point) → verdict **MOTIF VIDE — RIEN À BRODER**, score 0 et
  alerte critique, plutôt qu'un faux « prêt à broder » ;
- autre règle en échec → **CORRECTIONS NÉCESSAIRES**, score **plafonné à 69/100** ;
- tout OK et score ≥ 85 avec fiabilité ≥ 80 → **PRÊT À BRODER** ;
- tout OK mais score plus bas → **À VÉRIFIER AVANT BRODERIE** / **RISQUE ÉLEVÉ**.

Le plafonnement est affiché explicitement sous le score pour éviter l'effet
« 92/100 mais ne pas broder ».

### 8.4 Dashboard HTML

Le dashboard (`tests/moteur/dashboard.py`) contient :

- bandeau verdict coloré (vert / jaune / orange / rouge) avec score, note et contrôles ;
- 9 indicateurs clés (points, couleurs, sauts, coupes, dimensions, temps, fil, densité,
  sous-couche) ;
- **aperçu visuel du motif** (voir 8.5) avec légende des fils et des mouvements ;
- 4 jauges SVG pour les scores, avec détail dépliable des pénalités ;
- tableau des règles T1–T11 avec statut et observation/seuil ;
- cartes « points à surveiller » triées par gravité (critique / majeur / mineur) avec
  recommandation ;
- répartition des points et tableau des fils, puis hypothèses de calcul.

Le fichier est **autonome** : il s'ouvre directement dans un navigateur, s'archive en
CI et peut être joint à un compte rendu. Aucune police, image ou script externe.

### 8.5 Aperçu vectoriel du motif (`tests/moteur/preview.py`)

Le rapport intègre une **représentation visuelle réelle** de la séquence de points,
générée en SVG sans dépendance :

- coordonnées réelles, échelle automatique, grille de repère et barre d'échelle ;
- un tracé par fil, avec les couleurs de la légende ;
- sous-couche en trait clair (opacité réduite) ;
- sauts en pointillés orange, sauts critiques (≥ 12,1 mm) en pointillés rouges ;
- coupes en croix, pastille verte au départ et pastille sombre à la fin ;
- nom du motif échappé (aucune injection HTML possible).

L'aperçu est inséré dans le dashboard et peut aussi être exporté seul en `.svg`
(`--format svg`, ou `--format all`). Il montre donc d'un coup d'œil la forme, les
couleurs, les déplacements à vide et les défauts de placement.

### 8.6 Exemple de résultat

Motif satin + fill du moteur (2 280 points, 2 couleurs) :

- 11/11 règles OK, verdict **PRÊT À BRODER**, score global **98/100 (A)** ;
- fiabilité 94/100 (4 sauts longs entre 5 et 12,1 mm), autres scores 100/100 ;
- temps estimé ~2 min 30 s, fil estimé 9,6 m, densité 42 points/cm².

Contre-test `t10_point_trop_long_pfaff` (point de 8 mm) :

- T10 KO, verdict **NE PAS BRODER**, score **49/100 (E)** avec mention du plafond ;
- les autres scores restent élevés : le plafond et le verdict portent le risque réel.

### 8.7 Tests ajoutés

- `tests/unit/test_metrics.py` : comptage, sauts/coupes, densités, compensation,
  densité/cm² et temps.
- `tests/unit/test_scoring.py` : verdict prêt, plafonds T9/T10 et règles non critiques,
  motif vide, sérialisation JSON.
- `tests/unit/test_dashboard.py` : contenu console, HTML autonome (namespace SVG
  autorisé, pas de `<script>` ni de ressource distante), échappement du nom de motif,
  JSON valide.
- `tests/unit/test_preview.py` : tracés et couleurs, sous-couche, saut critique, coupe,
  motif vide, échappement, coordonnées finies.
- `tests/unit/test_cli.py` : codes retour, `--fail-under`, sorties JSON/HTML/SVG, mode
  `all`, fixture inconnue.

`python -m unittest discover` : **64 tests, tous OK**.



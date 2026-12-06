# Diagnostic — digitalisation bitmap médiocre (retour icône fleur)

> **Date :** 06/12/2026 · **Déclencheur :** capture avant/après fournie par le PO —
> l’image source est une icône (fleur rose à centre jaune et feuilles vertes dans un
> cerceau marine, aiguille et fil rose à droite, sur fond intérieur marbré), le plan
> de points produit est illisible : hachures bleues horizontales sur tout l’intérieur
> du cerceau, pavés rouges rectangulaires sur les pétales, contours verts partout,
> sauts en toile d’araignée, couleurs réelles absentes.
> **Méthode :** lecture du pipeline actuel (`crates/engine/src/bitmap.rs`,
> `assign.rs`, aperçu rapide de `PatternCanvas`), comparaison aux fiches de veille
> du projet et — à la demande explicite du PO — relecture comparative des protos
> `img2stitch` (Express documenté dans le code ; dossiers Hatch/Wilcom = audits UX
> et décompilation, pas des algorithmes réutilisables). Aucun code issu d’img2stitch
> n’est repris ici : uniquement des règles produit documentées, à réécrire en Rust.

---

## 1. Causes racine (chacune visible sur la capture)

### D1 — Classification par boîte englobante, pas par épaisseur locale
`assign.rs:97` calcule `thickness = min(bbox.width, bbox.height)` et
`assign.rs:160` construit le satin sur des rails **égaux aux bords de la boîte**
(`satin_rails(bbox)`, lignes 53-73). Conséquences sur la capture :
- tout contour dont la boîte fait 1-5 mm de côté minimal devient une **colonne
  satin rectangulaire** qui déborde le contour réel → les pavés rouges ;
- un anneau (le cerceau), une aiguille diagonale ou le fil courbé ont une grande
  boîte englobante → classés « pleins » alors que localement ce sont des traits.
Le proto Express classe chaque zone par le **diamètre du plus gros disque inscrit**
(distance transform, `algorithm_express.py:171-172,197-210`) et l’allongement —
l’épaisseur locale, pas la boîte.

### D2 — Aucune suppression du fond métier
`bitmap.rs` n’ignore que les pixels alpha < 128. L’intérieur du cerceau est opaque
et marbré (rose/gris/vert) : la median-cut RGB (8 couleurs par défaut) y découpe
des clusters qui deviennent des contours fermés géants ; leur boîte fait ~100 mm
→ **fill** (`assign.rs:120-143`, angle fixe 0°) sur tout l’intérieur. C’est le
bleu horizontal partout.
Le wizard Express, lui, retire le fond par **couleur de bord dominante + tolérance**,
avec portée « zones reliées aux bords » ou « toutes les zones de cette couleur »,
plus une liste de couleurs exclues (`_express_masks`, `background_scope`,
`exclude_colors`).

### D3 — Quantification RGB sur image texturée, sans lissage
L’icône est déjà « brodée » dans sa source (hachures diagonales dans les pétales) :
l’histogramme exact-RGB explose en micro-variantes, la median-cut par population
alloue ses 8 clusters au fond marbré autant qu’au sujet, et chaque fragment donne
un contour satin/run. Aucun lissage pré-quantification n’existe (le resize
Triangle ne sert qu’au-dessus de 1200 px). Le proto, lui, quantifie en **CIELAB**
avec sensibilité de surface réglable (seuils en mm², `SENSITIVITY_MM2`) et
composantes connexes filtrées par aire (`_components`, `cv2.connectedComponents`).

### D4 — Trous non soustraits
`bitmap.rs:223-228` compte les contre-contours mais ne les soustrait pas : le
centre jaune (un trou dans le cluster rose des pétales) est recouvert par les
fills voisins selon l’ordre des objets.

### D5 — Ordre de piquage et contours partout
Aucune notion de passes : les objets partent dans l’ordre de génération, le
sequencer regroupe par couleur puis fait du plus-proche-voisin sur des centaines
de fragments → la toile de sauts grise. Et les « run » verts de la capture sont des
**périmètres de contours** (un contour fin est piqué sur son pourtour), pas des
lignes de liaison axiales.
Le guide Express impose l’ordre **satin → remplissage → contours**, les contours
n’étant ajoutés **qu’aux zones remplies**, avec fusion des couleurs identiques
consécutives. C’est l’inverse de notre comportement actuel.

### D6 — Angle de remplissage fixe à 0°
`assign.rs:138` passe littéralement `0.0` comme angle de fill pour toute forme
pleine. Les hachures horizontales traversent pétales et feuilles sans suivre
leur axe. Le proto calcule un angle par zone (`fill_angle_deg`, axe principal).

### D7 — L’aperçu rapide masque une partie du problème (et le révèle)
`PatternCanvas` colore par **type** (fill=bleu, satin=rouge, run=vert) : même une
géométrie correcte y perd les couleurs de fil réelles (rose/jaune/vert). Le défaut
restera visible tant que l’aperçu réaliste (spec du 06/12) ne sera pas implémenté —
mais D1-D6 sont des défauts de géométrie réels, pas un artefact d’affichage.

### D8 — Aucun contrôle de sélection pour l’utilisateur
Pas de recadrage, pas d’exclusion de couleur/fond, pas de choix de zones : sur
cette icône, impossible de dire « la fleur seule, ni le cerceau, ni l’aiguille,
ni le fond intérieur ». Les wizards produits (Express, PhotoStitch) ont tous une
étape fond/recadrage pour exactement cette raison.

---

## 2. Ce que les protos img2stitch enseignent (et ne donnent pas)

| Source relue | À retenir (règles produit, à réécrire en Rust) | À ne pas reprendre |
|---|---|---|
| `algorithm_express.py` (wizard 5D documenté) | Retrait du fond par couleur de bord + tolérance + portée ; sensibilité de surface en mm² ; traits fins épaissis ou amincis selon le besoin ; tissu → sous-couche par zone ; classification par disque inscrit + allongement, limite satin réglable par curseur (3-12 mm) ; ordre satin→fill→contours ; fusion des couleurs consécutives ; sous-couche de fond optionnelle | Le code Python/OpenCV lui-même (autre stack, autre licence de fait), ses heuristiques fines non testées chez nous, et le mode « contours partout » |
| `photo.py` (rendu photo) | Le fil comme cylindre bombé (relief dôme) sur tissu tissé : valide notre spec d’aperçu réaliste (cf. `SPECIFICATIONS_TECHNIQUES_APERCUS.md`) | Le moteur de rendu complet (OpenCV/numpy) — le canvas 2D du front suffit en v1 |
| Dossiers Hatch3/Wilcom d’img2stitch | Audits UX et décompilation : confirment que le contrôle **par zone** et l’édition manuelle priment sur l’auto aveugle chez les pros | Tout binaire/symbole décompilé ; aucun algorithme de digitalisation réutilisable là-bas |

Conclusion de la relecture : l’erreur de la session précédente n’était pas de
regarder img2stitch, mais d’y chercher le pipeline du nouveau moteur au lieu de
s’en servir — comme ici — de contre-exemples et de règles produit déjà présentes
dans notre propre veille.

---

## 3. Plan correctif proposé — lot « Digitalisation bitmap v2 »

À lancer via Freebuff **après** le lot aperçus (ou en parallèle des seuls fichiers
`bitmap.rs`/`assign_bitmap` neufs, sans toucher `assign_artwork` du vectoriel).

1. **Verrouiller par un test doré avant de toucher au code** : fixture synthétique
   proche de l’icône (fond marbré opaque, forme annulaire, pétales texturés) +
   l’icône du PO en fixture d’acceptation manuelle. Le comportement actuel y échoue
   (fond rempli, satin hors contour) — le test doit d’abord le prouver.
2. **Segmentation v2** (`bitmap.rs`) : lissage léger avant quantification
   (majorité 3×3 sur labels après une première passe, ou flou boîte sur l’image
   réduite) ; quantification déterministe en **CIELAB** (conversion D65 maison,
   pas de nouvelle dépendance) ; sensibilité de surface par paliers
   (basse/moyenne/haute → seuils mm² documentés) ; micro-contours fusionnés dans
   le cluster voisin majoritaire plutôt qu’écartés secs.
3. **Retrait du fond** : options `background` (options : aucune / couleur auto
   dominante des bords / couleur explicite), `background_tolerance`, portée
   (reliées aux bords par flood-fill sur la grille de labels, ou toutes zones de
   la couleur), `exclude_colors` (liste hex). Défaut v1 : auto-bords + portée
   connectée, qui sur l’icône retire le noir extérieur déjà transparent mais pas
   le fond intérieur — d’où l’exclusion explicite par couleur pour le marbré.
4. **Classification par épaisseur locale** : distance transform approchée
   (chamfer 2 passes) sur la grille d’analyse ; par composante connexe :
   épaisseur = 2 × max distance, allongement par moments/PCA.
   Seuils v1 alignés Express : < 0,9 mm → trait/run **axial** (squelette ou axe
   médian, jamais le périmètre) ; ≤ limite satin (défaut 5 mm, réglable 3-12) et
   (allongement ≥ 1,2 ou épaisseur ≤ 2,2) → satin ; sinon fill.
5. **Nouvelles affectations dédiées bitmap** (module séparé, `assign_artwork`
   SVG inchangé) :
   - satin sur rails = les deux moitiés du contour appariées par arc —
     `generate_satin` resample déjà les rails appariés ; finir le satin
     « bordure de largeur constante » pour les traits fins préférant le satin ;
   - fill avec angle = axe principal de la zone, **trous soustraits**
     (scanline pair-impair multi-contours) ;
   - ordre par couleur : passes satin → fill → contour (1 passe, zones remplies
     seulement) ; fusion des objets adjacents même couleur avant sequencing.
6. **UX** : contrôles fond (auto/manuel, tolérance, portée, couleurs exclues en
   liste simple), sensibilité de surface, aperçu avant/après (original vs motif
   en couleurs réelles une fois le réaliste livré), estimation de points avant
   génération et garde-fou si dépassement massif.
7. **Critères d’acceptation sur l’icône** : fond intérieur exclu avec le réglage
   fond adapté ; pétales en satin **dans** leur contour (aucun point satin hors
   du contour dilaté de 0,5 mm) ; centre jaune distinct des pétales ; tige et
   feuilles axiales lisibles ; couleurs d’affectation rose/jaune/vert/navy
   présentes ; sauts < 2 % des points (seuil doré à calibrer en P1) ; DST exporté
   inchangé en structure. La question « icône complète ou fleur seule par défaut »
   est une décision PO (voir §4) — le logiciel doit offrir les deux.

## 4. Décision du PO (résolue le 06/12/2026)

Sur l’icône fournie, le rendu par défaut attendu est **l’icône complète propre** :
cerceau + aiguille + fil + fleur conservés, fond intérieur retiré. Le PO l’a
confirmé (« oui c’est le complet que j’attends », 06/12/2026) en réponse à la
question (a) ci-dessus. La « fleur seule » reste possible via fond + exclusions
manuelles, mais ce n’est pas le défaut du test doré. Le prompt d’implémentation
correspondant est `documentation/fonctionnelles/PROMPT_FREEBUFF_DIGITALISATION_BITMAP_V2.md`
(l’ancien prompt bitmap, qui réutilisait `assign_artwork`, est superseded).

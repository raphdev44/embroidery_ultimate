# Spécifications techniques — Aperçu rapide & aperçu réaliste

> **Date :** 06/12/2026 · **Statut :** spec de conception (implémentation en lot ultérieur,
> Freebuff étant occupé par la digitalisation bitmap — aucun code touché par ce document).
> **Exigence PO :** sur chaque écran affichant un motif, on peut basculer entre
> l’aperçu **rapide** et l’**aperçu réaliste**, sans perdre ni le cadrage, ni la
> simulation en cours, ni les surlignages.
> Sources de l’existant : `apps/web/src/sections/PatternCanvas.tsx` (rendu actuel,
> 640 lignes), `PreviewSection.tsx`, `state.ts`/`simulation.ts`,
> `crates/engine/src/presets.rs`, spec fonctionnelle M10 (SF-10.1 à SF-10.3),
> backlog BL-304 (Sprint 3 redéfini).

---

## 1. Constat sur l’existant (point de départ)

Aujourd’hui, `PatternCanvas` est le **seul** moteur de rendu, réutilisé par quatre
écrans : Motif (`PatternSection`), Aperçu & simulation (`PreviewSection`),
Composer (`ComposeSection`) et Éditer (`EditSection`). C’est un hybride :

- cadre/cercle et grille à dominante réaliste (dégradés, ombre, vis de bride…) ;
- points dessinés en traits techniques : couleur **par type de point**
  (satin rouge, fill bleu, run vert, zigzag violet, jump gris pointillé),
  largeur d’écran constante (`1.1 / scale`), trims ignorés ;
- **sous-couche non distinguée** de la couverture (même couleur de type) ;
- simulation par **troncature** : les points après `visibleCount` ne sont pas dessinés ;
- fond tissu = couleur plate passée en prop (`#e9dcc3` codée en dur dans
  `PreviewSection`, défaut `#fbf9f3` dans le canvas), indépendante du tissu choisi ;
- zoom/pan = état **local à chaque instance** de canvas (changer d’écran les réinitialise) ;
- aucun mode d’affichage : pas de switch rapide/réaliste.

La spec ci-dessous fait évoluer ce rendu unique en **deux modes stricts**, rendus
par le même composant, avec un état de mode **global et partagé**.

---

## 2. Les deux modes — contrat visuel

| Aspect | **Rapide** (technique) | **Réaliste** (maquette) |
|---|---|---|
| Objectif | Lire la géométrie et l’ordre de piquage, diagnostiquer | Juger le rendu final avant broderie |
| Fond | Plat, uni (couleur tissu atténuée) | Tissu du preset : couleur + trame tissée procédurale ancrée en mm |
| Traits | Lignes 1 px écran constant, couleurs **par type** (palette actuelle conservée) | Capsules à l’épaisseur réelle du fil (~0,38 mm), couleur du **fil** du point, ombre portée + reflet longitudinal |
| Sous-couche | Teinte claire (mélange blanc 45 %) + légende dédiée — visible comme passe distincte | Dessinée dans l’ordre de piquage, donc naturellement couverte par la couverture ; visible seulement où elle dépasse |
| Sauts (jump) | Pointillés gris, toujours visibles | **Non dessinés** au repos (le fil sauté est coupé/inexistant visuellement) ; pendant une simulation, le saut en cours s’affiche en pointillé translucide couleur du fil |
| Coûpes (trim) | Glyphe losange à la position du trim (aujourd’hui ignorés — à ajouter) | Non dessinées (fil coupé = rien) |
| Grille 1 cm / repère centre | Visibilité courante (réglage existant) | Conservées mais fondues (alpha × 0,35 / × 0,6) |
| Cadre (hoop) | Conservé tel quel | Conservé tel quel |
| Simulation | Troncature nette à `visibleCount` (comportement actuel) | Points joués en plein, points futurs en **fantôme alpha 0,12**, point courant cerclé |
| Surbrillance d’alerte | Halo orange existant | Même halo, même indices (couleur réservée, jamais une couleur de fil) |
| Légende | Par type de point + sous-couche claire + saut + alerte | Par couleur de fil présente dans le motif + mention « aperçu indicatif, ne remplace pas un test de broderie » |

Règle d’or : **les deux modes dessinent exactement le même motif, dans le même
ordre de piquage.** Seule la peau change. Aucun basculement ne régénère, ne
réordonne ni ne recalcule le motif — c’est un changement de rendu pur, côté front.

---

## 3. Le switch sur chaque écran

### 3.1 État global unique
- Nouveau type `PreviewMode = "quick" | "realistic"` dans `state.ts`, porté par
  `App.tsx` (état React global) et passé en prop à tout `PatternCanvas`.
- Défaut au premier lancement : `"quick"` (rendu technique = mode de confiance).
- Persistance `localStorage` clé `broderie.previewMode` ; valeur absente ou
  invalide → `"quick"` silencieusement (lecture défensive, testée).
- Aucune copie locale du mode dans les écrans : une seule source de vérité,
  deux écrans ne peuvent jamais être en désaccord.

### 3.2 Positionnement du contrôle
- Le switch est rendu **dans l’en-tête du canvas** (`canvas-head`, à côté du
  bouton Grille existant) sous forme de contrôle segmenté à deux boutons
  **Rapide | Réaliste** (`role="radiogroup"`, `aria-pressed`/`aria-checked`).
  Comme tous les écrans motif passent par `PatternCanvas`, le switch est
  automatiquement présent sur Motif, Aperçu, Composer et Éditer.
- L’écran Export reçoit une **miniature** `PatternCanvas` (même prop, même
  switch en version compacte) : on y vérifie le rendu final avant téléchargement.
- Raccourci clavier `Alt+A` (hors champ de saisie) qui bascule le mode — à
  côté des raccourcis existants (Ctrl+O, Ctrl+E, Ctrl+0), sans les déplacer.

### 3.3 Invariants du basculement (testables)
Le toggle ne touche à **rien d’autre** que le rendu :
- zoom et pan de la vue courante inchangés (même `ViewState`) ;
- index, lecture/pause et vitesse de simulation inchangés — basculer pendant
  une lecture ne l’arrête pas ;
- sélection et surlignages d’alertes inchangés (mêmes indices) ;
- visibilité grille, cadre choisi, tissu choisi inchangés ;
- aucun appel réseau, aucune régénération.
Le zoom/pan restent par écran comme aujourd’hui (état local au canvas) : seul
le **mode** est global dans ce lot. (Le jour où le cadrage devra aussi être
partagé entre écrans, ce sera un lot séparé — hors périmètre ici.)

---

## 4. Rendu rapide — durcissement de l’existant

1. **Batching par style** : regrouper les segments par clé
   `(type, couleur effective, sous-couche)` et ne faire qu’un `stroke()` par lot
   (Path2D ou beginPath groupé), au lieu d’un begin/endPath par segment comme
   aujourd’hui. Objectif : interaction fluide jusqu’à ~50 000 points.
2. **Largeur écran constante** clampée entre 1 et 2,5 px CSS effectifs (évite
   les traits invisibles en dézoomé comme les pavés en zoomé).
3. **Couleur effective d’un point** (ordre de résolution, fonction pure testée) :
   type → couleur de la palette technique actuelle, **sauf** sous-couche :
   teinte claire du type (mélange blanc 45 %). Les trims ne sont pas des segments.
4. **Trims** : glyphe losange teinté alerte à la position du point trim
   (aujourd’hui skippés sans trace — un passage doit rester lisible).
5. **Simulation** : comportement actuel conservé (troncature nette), point
   courant cerclé en plus pour matérialiser la position de lecture.
6. Grille, cadre, repère centre : inchangés.

## 5. Rendu réaliste — construction

### 5.1 Fond tissu
- `FabricProfile` (presets.rs) gagne deux champs optionnels sérialisés :
  `preview_color` (hex sRGB, ex. coton `#f3ecdd`, jersey `#e9e2d2`, denim `#66788f`)
  et `weave_pitch_mm` (pas de trame, ex. 0,5 mm coton, 0,35 mm denim).
  Absents → repli front sur une table par `fabric_id`, puis `#e9dcc3` (valeur actuelle).
- Trame procédurale ancrée dans le repère mm du cadre (pas d’écran) : lignes
  verticales/horizontales au pas du preset, alpha faible, clipée à l’ouverture
  du cadre. **Anti-moiré** : alpha de la trame ramené à 0 quand l’échelle
  descend sous ~1,5 px/mm (la trame devient illisible et parasite).
- Le dégradé d’ombre existant sur le tissu est conservé par-dessus la trame.

### 5.2 Fils
- **Résolution de la couleur d’un point** (fonction pure testée, ordre strict) :
  1) `payload.assignment` : première entrée dont `color_index` égale celui du
  point → sa couleur sRGB ;
  2) sinon palette par type du mode rapide ;
  3) sinon noir. (Le motif JSON ne porte que des `color_index` : pas de changement
  d’API requis en v1 ; un futur champ couleur par point reste compatible.)
- Épaisseur : diamètre de fil en mm par type — satin/fill/run/zigzag : 0,38 mm
  par défaut en v1 (constante documentée, pas un réglage utilisateur).
- Dessin en trois passes batchées par (couleur, type) :
  1. **ombre** : mêmes segments, couleur noir alpha 0,18, décalés de
     (+0,6 px, +0,8 px écran), largeur × 1,15 ;
  2. **base** : couleur du fil, caps ronds ;
  3. **reflet** : trait fin (largeur × 0,35) décalé perpendiculairement de
     −25 % de l’épaisseur, blanc alpha 0,35, passes satin/fill uniquement.
- Sous-couche dessinée dans l’ordre de piquage (aucun sur-dessin comme en J2
  Pascal — en réaliste, elle est couverte là où la couverture passe).
- Sauts : non dessinés ; pendant la simulation, le saut traversé par l’index
  courant s’affiche en pointillé translucide de la couleur du fil qui suit.
- Trims : rien (fil coupé).

### 5.3 Performance et progressivité
- **Pendant** un zoom/pan en cours (interaction active), on dessine en mode
  rapide même si le mode réaliste est sélectionné ; le rendu réaliste se
  recalcule **120 ms après la fin de l’interaction** (debounce). Le basculement
  se fait en pleine page, sans flash ni perte de cadrage.
- **Pendant** la lecture simulée, rendu réaliste direct à chaque frame via les
  lots batchés (§5.2) — pas de couche cachée dans ce cas.
- **À l’arrêt** (`visibleCount ≥ total`), cache du rendu réaliste complet dans
  un canvas hors écran, clé = (motif, tissu, bucket d’échelle quantifié en
  puissances de 2, DPR plafonné à 2). Cache borné à 3 entrées (LRU simple).
  Un changement de motif/tissu/échelle invalide l’entrée concernée.
- Budgets cibles sur la machine du PO : rapide fluide (pan/zoom) jusqu’à
  50 000 points ; réaliste stabilisé < 300 ms à 10 000 points, < 1 s à 50 000.
  Au-delà de ~150 000 points, décimation **visuelle seulement** (fusion des
  segments < 0,4 px par lots de couleur) avec avertissement discret — les
  données et l’export restent inchangés.

---

## 6. Changements par fichier (plan pour le lot d’implémentation)

| Fichier | Changement |
|---|---|
| `apps/web/src/state.ts` | Type `PreviewMode`, persistance localStorage défensive, résolution de couleur de point (fonction pure). |
| `apps/web/src/state.test.ts` | Tests : défaut/persistance/valeur invalide, résolution de couleur, clamps existants inchangés. |
| `apps/web/src/sections/PatternCanvas.tsx` | Props `previewMode` + `onPreviewModeChange` ; switch segmenté dans `canvas-head` ; extraction `drawQuick` / `drawRealistic` / `fabricPattern` ; batching ; glyphe trim ; teinte claire sous-couche (rapide) ; fantôme simulation (réaliste) ; debounce de stabilisation ; cache hors écran. |
| `apps/web/src/sections/PreviewSection.tsx` | Fond tissu lu depuis le preset (fini le `#e9dcc3` codé en dur) ; le switch est celui du canvas, pas un doublon local. |
| `apps/web/src/sections/PatternSection.tsx`, `ComposeSection.tsx`, `EditSection.tsx` | Passent la prop `previewMode` (reçoivent l’état global d’`App`) — aucun état local du mode. |
| `apps/web/src/sections/ExportSection.tsx` | Miniature `PatternCanvas` avec le même switch (aperçu du rendu final avant téléchargement). |
| `apps/web/src/App.tsx` | État `previewMode` global + persistance + raccourci Alt+A ; le transmet aux sections. |
| `apps/web/src/types.ts` | Champs optionnels tissu (`preview_color`, `weave_pitch_mm`) alignés sur l’API. |
| `crates/engine/src/presets.rs` | Champs `preview_color` / `weave_pitch_mm` sur les 3 recettes tissu (valeurs documentées). |
| `apps/web/src/styles.css` | Styles du contrôle segmenté + états `aria-pressed`, focus visible. |
| `apps/web/README.md` | Section « Aperçus » : les deux modes, le switch par écran, limites du réaliste. |

Aucun changement d’API de génération/export, aucun changement du moteur de
points : le réaliste est un rendu **front-only** à partir du motif déjà reçu.

## 7. Tests et validation

Unitaires (logique pure, environnement node existant) :
- persistance du mode : défaut rapide à froid, valeur valide relue, valeur
  corrompue → rapide sans crash ;
- résolution de couleur : assignment trouvé / repli type / repli noir ;
  sous-couche claire en rapide, couleur pleine en réaliste ;
- progression de simulation : comptage des points pleins/fantômes selon l’index,
  dans les deux modes.

Manuels (checklist PO, à consigner au README web) :
- bascule Rapide↔Réaliste sur chacun des écrans Motif, Aperçu, Composer, Éditer, Export ;
- bascule **pendant** une simulation en lecture : la lecture continue, même index ;
- bascule avec une alerte sélectionnée : même surlignage dans les deux modes ;
- zoom/pan : pendant le geste l’aperçu reste fluide, le réaliste se stabilise après ;
- motif démo (739 points) dans les deux modes ; gros motif ≥ 40 000 points :
  pas de gel durable, avertissement de décimation éventuel ;
- le rendu réaliste reste honnêtement indicatif : la mention de légende est visible.

Non-régression : import artwork, génération, corrections qualité, simulation
et export DST/PES inchangés (le rendu ne modifie aucune donnée).

## 8. Hors périmètre

- Rendu WebGL/3D, texture photo de tissu, ombres dynamiques, aperçu du dos du motif.
- Export d’image de l’aperçu (PNG du canvas) — piste future, pas ce lot.
- Partage de l’état de cadrage (zoom/pan) entre écrans.
- Mode « photo mélangée » type Sfumato (rendu du fil par zones dégradées) —
  lié à BL-502/digitalisation bitmap, pas à l’aperçu.
- Tout changement au moteur de points ou aux formats d’export.

## 9. Phasage d’implémentation proposé

- **Lot A — Switch + rapide durci** : état global, contrôle sur chaque écran,
  batching rapide, teinte sous-couche, glyphe trim. (Petit, sans risque.)
- **Lot B — Réaliste v1** : fond tissu par preset, fils ombrés/reflets batchés,
  fantôme de simulation, debounce de stabilisation, cache hors écran.
- **Lot C — optionnel, après retours PO** : décimation gros motifs, export PNG
  de l’aperçu, texture tissu plus riche par recette.

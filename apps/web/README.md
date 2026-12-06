# Frontend — Broderie MVP

Interface web en React + TypeScript + Vite, entièrement en français. Elle est
servie par le binaire Rust (`broderie-api`) en mode local, ou par Vite en
développement.

## Atelier

## Coque desktop

L'interface est organisée comme une application de dessin, prête à être
encapsulée (Electron/Tauri) : barre de titre glissable (`-webkit-app-region`),
rail d'étapes compact et repliable, canvas central qui absorbe la largeur et la
hauteur disponibles, et panneau latéral repliable qui regroupe les options de
l'étape (import, qualité, export) et le contexte machine/tissu. La fenêtre ne
défile jamais au niveau du document (`100dvh`), ce qui évite les barres de
défilement de page une fois embarquée. Toutes les cartes d'options, les blocs
du panneau et l'inspecteur Éditer/Composer se replient. Raccourcis :
`Ctrl/Cmd + 1…5` pour les étapes, `Ctrl/Cmd + B` pour le panneau latéral,
`Alt+A` pour basculer l'aperçu rapide/réaliste (hors champ de saisie).

Les surfaces utilisent du verre dépoli (`backdrop-filter`), des dégradés chauds
très légers et des bordures claires ; le build Vite cible Chrome 120+ pour que
ces effets restent actifs dans le moteur Chromium de l'enveloppe desktop.

Le cadre **120 Square 120 × 120 mm** est sélectionné par défaut et reste
toujours affiché dans le canvas, même avant tout motif ; changer de cadre dans
le panneau met immédiatement le canvas à jour.

Les canvas présentent le motif dans un cercle Pfaff stylisé : corps plastique,
bride métallique vissée, marquage PFAFF. Le cercle est **à l'échelle réelle**
du profil sélectionné : un Grand Dream 360 × 350 mm affiche 36 × 35 carreaux
de 1 cm. Le bouton **Grille 1 cm** affiche ou masque la grille, ses graduations
en centimètres et les axes ; le centre reste repéré en permanence par un
réticule et l'étiquette « Centre ». Un petit motif dans un grand cercle se
consulte à la molette (zoom au curseur).

L'application est un studio à cinq étapes ; la barre latérale garde sous la
main le nom du motif, et l'inspecteur la machine, le cadre et le tissu. Un
bandeau résume points, couleurs, dimensions et état qualité du motif courant.

1. **Digitaliser** — glisser-déposer un SVG ou une image PNG/JPEG, régler pour
   une image le nombre de couleurs (2 à 16, défaut 8), la largeur cible (20 à
   360 mm, défaut 100) et la simplification (Faible 0,2 / Moyenne 0,4 / Forte
   0,8 mm), le fond (Aucun / Automatique (bords) / Couleur choisie avec
   tolérance 0–60), la portée (Connectées aux bords / Toutes zones) et les
   couleurs exclues (`#rrggbb` séparés par des virgules), choisir machine/cadre
   et tissu (les 14 cercles standard de la Pfaff 750 sont
   des profils distincts, avec leur limite d'export T9), générer
   (multipart vers `/api/generate`) ou charger la démonstration
   (`/api/demo-motif`), puis lire le plan de broderie (zoom molette, glisser).
2. **Éditer** — translation (champs X/Y, pas de 1 mm), rotation libre ou −90°/
   +90°/180°, miroirs horizontal et vertical, échelle (facteur libre ou
   rapide), suppression d'une couleur. Chaque opération part vers `/api/edit`
   et renvoie le motif réévalué : la largeur satin, la densité et la
   compensation sont recalculées, et une valeur hors plage est signalée.
3. **Composer** — assemblage de plusieurs éléments : rectangle, ellipse, étoile,
   cadre, ligne, lettrage et motif déjà brodé. Chaque élément a son centre
   (X/Y), son échelle, sa rotation, ses miroirs et sa couleur ; on peut le
   dupliquer, le réordonner ou le supprimer. La composition est recalculée
   automatiquement (après une courte pause) via `/api/compose` et devient le
   motif courant utilisé par les onglets Éditer, Contrôler et Exporter.
4. **Contrôler** — les onze règles renvoyées par l'API, avec message en
   français, indices de points surlignables et correction automatique pour
   T1/T10 (découpe des points trop longs) et T4 (sous-couche manquante).
   Un bouton **Optimiser le motif** lance la passe d'optimisation du parcours
   machine et affiche le gain chiffré (points, sauts, coupes, déplacements).
5. **Exporter** — simulation sur le fond du tissu (lecture/pause, vitesse, pas
   de ±10 points), puis export dans un format de `export_formats` du profil
   machine (DST, PES), proposé uniquement si le motif existe et qu'aucune
   alerte bloquante (T9) ne subsiste ; message avec points,
   enregistrements/octets ou couleurs/octets renvoyés par l'API. Fiche de
   production HTML générée à partir des données de l'API.

Le **lettrage** utilise une police vectorielle intégrée au moteur (capitales,
chiffres, ponctuation ; minuscules et accents ramenés sur les capitales), en
satin ou en point de liaison. Les tracés d'un même texte sont chaînés par
proximité avec des points de liaison plutôt que des coupes, afin de rester sous
les seuils T5/T11.

Un motif déjà brodé ajouté à la composition conserve ses couleurs d'origine ;
une échelle différente de 1 le transforme géométriquement (la densité réelle
change), ce que l'API signale dans les avertissements.

Le PES est un PES minimal (bloc PEC après l'en-tête, table de couleurs en
indices de palette) : relu par le décodeur du projet, à valider sur une machine
Brother avant usage réel. Le profil Janome n'expose que le DST tant que le JEF
n'est pas écrit.

Aucune donnée métier (presets, indicateurs, alertes, textes) n'est codée en
dur : tout vient de l'API. Seuls les libellés de types de points du canvas et
les intitulés de sections sont de la présentation.

## Aperçus — rapide et réaliste

Chaque écran qui affiche un motif (Motif, Aperçu, Composer, Éditer) porte dans
l'en-tête du canvas un switch segmenté **Rapide | Réaliste** ; l'écran Export en
affiche une miniature avec le même switch. Le mode est **global** (état `App`,
valeur par défaut `rapide`, clé `localStorage` `broderie.previewMode`, valeur
absente ou invalide → rapide). Basculer ne change que le rendu : ni appel API,
ni régénération, ni changement de zoom, de pan, de simulation (index, lecture,
vitesse), de surlignage ou de tissu. Basculer pendant une lecture ne l'arrête
pas.

- **Rapide** (technique) : segments batchés par style effectif, largeur d'écran
  constante, palette par type (satin, remplissage, liaison, zigzag),
  sous-couche distinguée par une teinte claire, sauts en pointillés gris,
  coupes matérialisées par un losange, points futurs tronqués à l'index.
- **Réaliste** (indicatif) : fond du tissu du preset (`preview_color`) avec
  trame procédurale ancrée en millimètres (`weave_pitch_mm`, fondue sous
  ~1,5 px/mm pour éviter le moiré), fils en capsules de 0,38 mm (constante du
  code), couleur résolue par affectation de l'API puis par type, ombre portée
  et reflet sur satin/remplissage. Les sauts et les coupes ne sont pas dessinés
  au repos ; pendant la lecture, les points futurs restent en fantôme (alpha
  0,12), le point courant est cerclé et seul le saut traversé apparaît en
  pointillé. La grille et le repère centre sont fondus. La légende liste les
  fils du motif avec la mention « aperçu indicatif, ne remplace pas un test de
  broderie ».
- **Performance** : pendant un zoom ou un pan actif, le rendu repasse
  provisoirement en rapide et revient au réaliste stabilisé ~120 ms après la
  fin du geste. Au repos, le rendu réaliste complet est mis en cache hors
  écran (3 entrées maximum, clé motif + tissu + échelle quantifiée en puissance
de deux + DPR plafonné à 2) ; pendant la lecture, le dessin reste direct et
  batché.

Checklist manuelle (si vitest n'est pas disponible) :

1. basculer Rapide ↔ Réaliste sur Motif, Aperçu, Composer, Éditer et Export ;
2. basculer **pendant** une lecture : la lecture continue au même index ;
3. basculer avec une alerte surlignée : le halo reste sur les mêmes points ;
4. zoomer et déplacer : le geste reste fluide, le réaliste se stabilise après ;
5. vérifier le motif de démonstration (739 points) dans les deux modes ;
6. vérifier un gros motif (≥ 40 000 points) : pas de gel durable, l'aperçu
   réaliste reste indicatif.

## API consommée

| Méthode | Chemin | Usage |
|---|---|---|
| GET | `/api/presets` | machines, tissus, valeurs par défaut |
| GET | `/api/demo-motif` | motif de démonstration (739 points) |
| POST | `/api/generate` | multipart `artwork` + `machine_id` + `fabric_id` (+ pour un PNG/JPEG : `max_colors`, `target_width_mm`, `simplify_mm`, `satin_limit_mm`, `background_mode`, `background_color`, `background_tolerance`, `background_scope`, `exclude_colors`) |
| POST | `/api/correct` | `{motif, rule, indices, machine_id}` |
| POST | `/api/optimize` | `{motif, machine_id}` → motif optimisé + rapport |
| POST | `/api/compose` | `{name, machine_id, fabric_id, elements[]}` → motif composé |
| POST | `/api/edit` | `{motif, machine_id, fabric_id, operation}` → motif édité |
| POST | `/api/export/dst` | `{motif, machine_id}` → octets DST (`x-dst-*`) |
| POST | `/api/export/pes` | `{motif, machine_id}` → octets PES (`x-pes-*`) |

Erreurs : JSON `{ "erreur": true, "message": "…" }` en français (422 pour une
image corrompue ou hors limites, des réglages bitmap hors bornes, un motif hors
cadre, ou une règle non corrigeable).

## Développement

```bash
# depuis la racine du dépôt : lancer d'abord le serveur Rust
cargo run -p broderie-api            # http://127.0.0.1:8080

# dans un autre terminal
npm --prefix apps/web install
npm --prefix apps/web run dev        # http://127.0.0.1:5173 (proxy /api → 8080)
```

## Build de production

```bash
npm --prefix apps/web run build      # apps/web/dist, servi par le binaire Rust
npm --prefix apps/web test           # tests d'état (vitest)
```

## Fenêtre desktop Tauri

Le crate `src-tauri` (hors workspace Cargo) embarque l'API Axum et le front
`apps/web/dist` dans une seule application Windows :

```bash
npm install                 # à la racine : CLI Tauri
npm run desktop:dev         # compile le front puis ouvre la fenêtre
npm run desktop:build:exe   # exe sans installateur
npm run desktop:build       # exe + MSI/NSIS
```

Au démarrage, l'API se lie à `127.0.0.1` sur un port libre choisi par l'OS et
sert l'interface embarquée ; toutes les requêtes `/api` sont donc de même
origine. Aucun serveur `broderie-api` séparé n'est nécessaire. Les sorties sont
dans `src-tauri/target/release/` et `src-tauri/target/release/bundle/`.

Prérequis : Rust stable MSVC, WebView2 et les Visual Studio Build Tools. Pour
itérer sur l'interface avec HMR, garder le couple `cargo run -p broderie-api`
(port 8080) + `npm --prefix apps/web run dev` (port 5173).

## Limites connues

- La digitalisation bitmap v2 quantifie en CIELAB après un filtre médian 3×3,
  retire le fond par couleur/portée, soustrait les trous et classe chaque
  composante par épaisseur mesurée (run axial, satin sur rails, remplissage
  orienté). Les micro-zones sous 1 mm² sont fusionnées ou comptées comme bruit.
  Les formats GIF, WebP, AVIF et PDF sont refusés ; le mode photo mélangé
  (Sfumato) et l'édition manuelle des contours restent hors périmètre.
- Le canvas affiche tous les points du motif ; l'aperçu réaliste est une
  maquette de fils (épaisseur et couleur uniques par point), pas une simulation
  physique du point de broderie. Le réaliste n'est pas partagé entre écrans
  pour son cadrage : chaque canvas garde son zoom/pan local.
- L'affectation SVG v1 utilise l'emprise (pas de squelette médian) : une bande
  diagonale est traitée comme son cadre, et une forme à plusieurs sous-chemins
  n'est remplie que sur le plus grand.
- La sous-couche déduite par la correction T4 est un rectangle aligné sur
  l'emprise des points signalés.
- Le lettrage n'a pas de crénage fin ni de ligatures ; les minuscules et les
  lettres accentuées sont ramenées sur les capitales.
- La sauvegarde de projets (document de composition réouvrable) n'est pas
  encore proposée : la composition vit dans la session du navigateur.
- Checklist manuelle si vitest n'est pas disponible : charger un SVG puis un
  PNG et un JPEG, modifier couleurs/largeur/simplification et le fond, générer, choisir
  jersey, cliquer une alerte, corriger T4, éditer (rotation, miroir), composer
  un cadre et un texte, contrôler, lancer la lecture, exporter le DST (message
  avec points/enregistrements/octets), télécharger la fiche.

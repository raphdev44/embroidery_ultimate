# Spécifications fonctionnelles — le meilleur logiciel de broderie

> Cible produit, rédigée le 05/12/2026 à partir de la veille marché du projet
> (`documentation/logiciels/`) et du brief V2 (`PRODUCTION_BRIF_Nouveau_logiciel_V2.md`).
> Exigence directrice de Raph : **complet** (contrôle du point, niveau Wilcom/Tajima)
> **et très user friendly** (prise en main sans formation, niveau Hatch/Ink/Stitch).
> Priorités : **P1** indispensable pour la première version publique · **P2** important ·
> **P3** différenciant / phases avancées. Les identifiants SF-x.y servent de références
> pour les tickets de développement.

---

## 1. Vision

**Promesse en une phrase :** « La puissance d’un atelier professionnel, la simplicité d’un
premier pas — on y arrive en moins d’une heure, on n’y est jamais bloqué. »

Le logiciel combine, sans leurs verrous ni leurs prix :

- le **contrôle fin du point** de Wilcom et Tajima (satin, fill, sous-couches,
  compensation, ordonnancement) ;
- la **montée en charge progressive** de Hatch : un seul outil, du simple à l’expert,
  sans jamais repartir de zéro ;
- l’**auto-numérisation photo** de Brother (PhotoStitch) et Hatch ;
- la **souveraineté des fichiers** d’Ink/Stitch : gratuit au cœur, open-source,
  multiplateforme, aucun compte obligatoire ;
- les **recettes tissus** de Tajima/Floriani : choisir son tissu règle 80 % des paramètres ;
- la **formation intégrée** d’Embroidery Legacy : chaque fonction s’explique au point d’usage ;
- la **compatibilité totale** d’Embird : aucun format imposé, aucune machine captive.

Positionnement projet (brief V2, validé) : artisans costumiers et créateurs
d’accessoires d’abord, modèle open-source, Windows/Mac/Linux.

### 1.1 Best-of marché — ce que nous retenons de chaque concurrent

| Source | Force marché retenue | Exigence chez nous |
|---|---|---|
| Wilcom EmbroideryStudio | Contrôle exhaustif de chaque point, simulation pré-brodage, multi-hooping, documents de production | Modules M4 (manuel expert), M10 (simulation), M8 (multi-hooping), M11 (fiche production) |
| Hatch (Wilcom) | 4 niveaux progressifs sur un seul moteur, hybride auto/manuel, interface « pas de stress », multi-hooping 1 clic | Principes UX §3, modes Assister/Créer/Expert, M3+M4 hybrides |
| Brother PE-Design 11 | PhotoStitch, sélecteur de tissu, tri intelligent des couleurs, envoi WiFi machine, 1 300+ designs/polices intégrés | M3 (photo), M6 (fabric selector), M7 (tri couleurs), M11 (WiFi), M1 (bibliothèques) |
| Embird | Modulaire à la carte, 70+ formats, gestionnaire de fichiers, bibliothèque de designs gratuits | M11 (formats), M1 (gestionnaire), modèle modulaire (§10) |
| Ink/Stitch | Gratuit, open-source, multiplateforme, fichiers SVG nets et souverains | §7 (transverse), M2 (SVG source conservée) |
| Tajima DG17/Pulse | « Recipes » tissus, production multi-machines, boutons d’action rapides, fiabilité DST industrielle | M6 (recipes), M12 (séries), M11 (DST de référence) |
| BERNINA V9 / Floriani | Niveaux Creator/DesignerPlus, tout intégré côté machine, densité « fabric-aware » | M6 (densité par tissu), profils machines M11 |
| Janome Artistic Digitizer | Simplicité débutant, format JEF natif | Mode Assister (§3), M11 (JEF) |
| Embrilliance | Natif Mac, lettrage facile | §7 (Mac natif), M5 (lettrage) |
| Stitch Era / mySewnet | Abonnement accessible, cloud et bibliothèque partout | M13 en **optionnel** : bibliothèque locale d’abord, cloud jamais obligatoire |
| Embroidery Legacy | Formation intégrée, « fabric recipes » pédagogiques | M14 (aide), M6 (recettes commentées) |

---

## 2. Personnes (personas)

| Persona | Usage type | Attente principale |
|---|---|---|
| **A. Débutante passion** | Badges, vêtements, cadeaux ; 1 machine domestique | « Je veux une première broderie réussie sans lire un manuel » |
| **B. Artisan costumier / accessoires** (cible brief V2) | Costumes, théâtre, LARP/GN, ceintures, chapeaux, bijoux ; travaille **en couches**, avec transparences et déclinaisons de tailles | Contrôle créatif complet, budgets serrés, communauté |
| **C. Petit atelier / PME** | Logos, petites séries, commandes clients, 1-3 machines de marques différentes | Fiabilité, délais, exports multi-machines sans friction |
| **D. Production professionnelle** | Séries, multi-têtes/aiguilles, matrices | Productivité, DST industriel, documents de production |

Le parcours par défaut vise **A et B** ; les modes Créer/Expert servent **C et D**
sans changer d’outil (leçon Hatch).

---

## 3. Principes UX — « très user friendly » comme exigences testables

Ces principes sont des exigences fonctionnelles à part entière, pas du habillage.

- **SF-UX-01 (P1) — Modes progressifs.** Trois modes sur le même projet :
  **Assister** (guidé, presets, jargon masqué), **Créer** (réglages visibles par objet),
  **Expert** (tous les paramètres point, densité, angles, sous-couches).
  Changer de mode ne perd jamais le travail en cours.
- **SF-UX-02 (P1) — Presets avant paramètres.** On choisit d’abord machine + tissu +
  stabilisateur ; densité, sous-couche et compensation se pré-règlent (recettes M6).
  Les paramètres fins sont repliables, jamais imposés au premier écran.
- **SF-UX-03 (P1) — Jamais d’écran vide intimidant.** Tout nouvel utilisateur démarre
  sur un assistant « Première broderie » (photo ou dessin → aperçu → export), annulable
  à chaque étape. Un objet sélectionné affiche ses réglages en langage clair, avec la
  valeur **et** le pourquoi (« Sous-couche : oui — ce tissu est élastique »).
- **SF-UX-04 (P1) — Aperçu réaliste permanent.** Dès qu’un réglage change, la vue
  réaliste sur le tissu choisi se met à jour. La simulation de broderie (M10) est
  accessible en un clic depuis n’importe quel écran.
- **SF-UX-05 (P1) — Prévention douce, jamais de mur.** L’assistant qualité (M9)
  explique chaque problème en une phrase simple (« Ce point fait 7 mm : trop long pour
  ta Pfaff ») et propose la correction en un clic. L’export n’est bloqué que pour un
  danger machine réel (dépassement de cadre). Annulation (Ctrl+Z) et historique
  d’actions partout.
- **SF-UX-06 (P1) — Aide au point d’usage.** Infobulles « pourquoi », tutoriels de
  2-5 minutes par tâche (M14), glossaire intégré. Aucun terme technique sans définition
  au premier usage.
- **SF-UX-07 (P2) — Une intention, un geste principal.** Chaque écran a un bouton
  primaire unique et évident (« Broder », « Exporter pour ma machine »…) ; le reste est
  secondaire. Support tactile et zoom d’interface requis (leçon Embird).
- **SF-UX-08 (P1) — Souveraineté.** Fonctionne hors-ligne, sans compte, fichiers locaux
  lisibles (format natif du projet + SVG source conservé). Le cloud/bibliothèque en
  ligne est un plus optionnel (M13), jamais un passage obligé.
- **SF-UX-09 (P2) — Langue claire.** Interface en français d’abord ; messages
  d’erreur actionnables (« allonge le stabilisateur » plutôt que « paramètre invalide »).

---

## 4. Parcours clés (scénarios de référence)

### 4.1 « Une photo devient une broderie » — débutante (persona A)
1. Glisser la photo → 2. Choisir tissu + cadre (presets) → 3. Le logiciel propose
le nombre de couleurs et les zones (aperçu avant/après, curseur « simplifier ») →
4. Aperçu réaliste + assistant qualité vert → 5. Export pour sa machine en un clic.
Cible : première réussite en **moins de 15 minutes** de parcours guidé.

### 4.2 « Un logo sur jersey tendu » — artisan costumier (persona B)
1. Import SVG du logo (calques et transparences conservés) → 2. Preset « jersey +
cut-away » règle densité/sous-couche/compensation → 3. Ajustements par zone (satin sur
le contour, fill au centre) → 4. Déclinaison en 3 tailles pour le vêtement →
5. Simulation, puis export du format de sa machine. Cible : **prise en main < 1 h**
(brief V2).

### 4.3 « Reprendre un DST et le passer d’une machine à l’autre » — atelier (persona C)
1. Import du DST → 2. Le logiciel signale cadre max et limites de la machine cible →
3. Réordonnancement + recoloration par équivalence de fils → 4. Export vérifié
(+ envoyé en WiFi/USB si la machine l’accepte).

### 4.4 « Lettrage dans le dos, en série » — costumier/atelier (personas B/C)
1. Texte sur chemin, police choisie dans la bibliothèque → 2. Aperçu sur la pièce →
3. Duplication par tailles avec re-numérisation automatique (pas un simple zoom des
points) → 4. Fiche production (ordre de couleurs, temps, fil).

---

## 5. Exigences fonctionnelles par module

### M1 — Projets, fichiers et bibliothèques (P1)
- SF-01.1 Projets locaux avec arborescence claire, aperçus vignettes des designs et
  formats reconnus (gestionnaire type Embird/Iconizer).
- SF-01.2 Bibliothèques livrées : designs d’exemple, polices de broderie, fils
  (nuanciers), tissus (M6). Ambition de référence : l’abondance Brother (1 300+).
- SF-01.3 Sauvegarde automatique du projet + historique annulable ; format natif
  éditable du projet conservant objets, calques et réglages (équivalent `.EMB`/`.PXF`
  chez les concurrents, mais ouvert).
- SF-01.4 Import de designs existants (.DST/.PES/.JEF/.VP3…) avec conversion interne
  signalée quand le format est « points seuls » (non ré-éditable comme objet).

### M2 — Import et création de l’artwork (P1)
- SF-02.1 Import SVG (source conservée et ré-éditable), PNG/JPG (photo), PDF vectoriel.
- SF-02.2 **Calques** avec transparences et ordre d’empilement (besoin costumier
  prioritaire du brief V2) ; chaque calque peut porter ses propres réglages de points.
- SF-02.3 Outils de dessin vectoriel simples (formes, nœuds, courbes) ou branchement
  propre vers un éditeur externe (SVG), sans ré-import destructif.

### M3 — Auto-numérisation assistée (P1)
- SF-03.1 Photo → broderie (type PhotoStitch Brother/Hatch) : réduction de couleurs
  réglable, aperçu avant/après, génération des zones.
- SF-03.2 Vectoriel → points : affectation automatique du type de point par zone
  (satin sur les colonnes étroites, fill sur les surfaces, run sur les lignes fines),
  selon les règles de la spec technique §2.
- SF-03.3 Contrôle utilisateur : curseur de simplification, verrouillage/déverrouillage
  de zones en manuel, nombre de points estimé affiché avant génération.

### M4 — Numérisation manuelle experte (P1)
- SF-04.1 Types de point : **satin** (rails + échelles, angle de zigzag, largeur),
  **fill tatami** (angle, densité 0,35-0,60 mm, longueur, décalage en brique),
  **run**, **zigzag**, **chaîne**, **appliqué**, **point bouton** (brief V2 §5.3).
- SF-04.2 Sous-couches par objet : center run, edge walk, zigzag, tatami à 90°,
  cross-hatch — choix semi-automatique selon largeur et tissu, modifiable à la main.
- SF-04.3 Compensation traction poussée en mm ou %, par objet ou globale.
- SF-04.4 Édition fine : déplacer/supprimer des nœuds, remodeler une colonne,
  découper/recoller des zones, sans régénérer tout le motif à chaque geste.

### M5 — Lettrage et monogrammes (P1/P2)
- SF-05.1 Bibliothèque de polices broderie (référence Hatch : 130 au niveau expert ;
  cible minimale 60 au lancement) + monogrammes avec cadres.
- SF-05.2 Texte sur chemin/courbe, espacement adapté à la broderie.
- SF-05.3 Redimensionnement par **re-numérisation** automatique (les points restent
  corrects à toute taille), jamais par simple homothétie des points existants.

### M6 — Tissus, recettes et stabilisation (P1) — le « fabric selector »
- SF-06.1 **Recettes tissus** (leçon Tajima/Floriani) : coton, denim, jersey, piqué,
  élastique, maille fine… Chaque recette pré-règle densité, sous-couche et
  compensation, de façon commentée et modifiable (« pourquoi ces valeurs » visible).
- SF-06.2 Assistant stabilisateur : selon tissu et motif, proposition tear-away /
  cut-away / hydrosoluble + type de cadre, avec justification en une phrase.
- SF-06.3 Mode test guidé : broder un échantillon de 10×10 cm, comparer à l’aperçu
  réaliste, ajuster la recette (boucle d’apprentissage intégrée).

### M7 — Fils et couleurs (P1/P2)
- SF-07.1 Nuanciers multi-marques livrés + équivalences entre marques.
- SF-07.2 **Tri intelligent des couleurs** (leçon Brother) : regroupement des
  changements de couleur proches, proposition d’ordre minimisant les changements.
- SF-07.3 Estimation de consommation de fil par couleur (formules spec technique §7)
  affichée avant broderie.

### M8 — Ordonnancement et multi-cadre (P1)
- SF-08.1 Ordonnancement automatique : sous-couches d’abord, même couleur regroupée,
  plus-proche-voisin + 2-opt borné (spec technique §5.3), sauts < 2 mm traînés,
  au-delà en JUMP.
- SF-08.2 **Multi-hooping assisté en 1 clic** (leçon Hatch/Wilcom) : motif plus grand
  que le cadre découpé en zones avec repères d’alignement et ordre de passage.

### M9 — Assistant qualité intégré (P1) — différenciateur
- SF-09.1 Les règles du validateur du projet (T1-T11) deviennent un assistant temps
  réel : longueur de point, largeur satin, densité, sous-couche ≥ 5 mm, sauts de fil,
  compensation, compteur de points, ordonnancement, **taille max du cadre (T9)**,
  **longueur anormale par machine (T10)**, **coupes Trim excessives (T11)**.
- SF-09.2 Chaque alerte : message simple, localisation visuelle sur le motif,
  correction proposée en un clic quand elle est automatique.
- SF-09.3 Score de brodabilité par motif, expliqué (pas un chiffre magique).

### M10 — Aperçu et simulation (P1)
- SF-10.1 Vue réaliste sur le tissu choisi (rendu du fil, de la densité et du
  stabilisateur), mise à jour à chaque changement.
- SF-10.2 Lecture de broderie point à point, vitesse réglable, sauts et changements
  de couleur visualisés (simulation « pré-alerte » type Wilcom).
- SF-10.3 Indicateurs : nombre de points, temps estimé, fil par couleur, nombre de
  sauts/coupes (cibles spec technique §9 : sauts < 5 %, calcul < 30 s pour 100 mm²).

### M11 — Export et machines (P1)
- SF-11.1 Formats machine en export, sans verrou : **DST** (référence industrielle),
  **PES** (Brother/Baby Lock), **JEF** (Janome/Elna), **VP3** (Pfaff/Husqvarna),
  **EXP**, **XXX** ; lecture large (HUS, PCS, SEW, CSD… convertis si besoin)
  — table de correspondance : `documentation/logiciels/REFERENCES_formats.md`.
- SF-11.2 **Profils machines** livrés (cadre max, formats acceptés, limites) ;
  à titre d’exemple intégré : Pfaff creative expression 750, cadre 360×350 mm
  (variante 360×200), point max 6 mm. Export refusé seulement si le motif dépasse
  le cadre — avec proposition de multi-hooping (SF-08.2).
- SF-11.3 Envoi direct USB/WiFi quand la machine l’accepte (leçon Brother/mySewnet),
  sans compte obligatoire.
- SF-11.4 Fiche de production exportable : ordre des couleurs, temps, fil, cadre —
  version simple du « color film » Wilcom, pensée atelier.

### M12 — Séries et production (P2/P3)
- SF-12.1 Déclinaison par tailles (besoin costumier) : un motif, plusieurs tailles de
  vêtement, re-numérisation automatique par taille.
- SF-12.2 Matrices de répétition (badge, écusson, série) avec espacement et repères.
- SF-12.3 File de production multi-machines et rapports (phase 3, persona D).

### M13 — Partage et communauté (P2/P3, optionnel)
- SF-13.1 Partage local d’abord : export/import de projets complets (artwork + réglages).
- SF-13.2 Bibliothèque communautaire optionnelle (designs, recettes, tutoriels),
  inspirée des communautés Discord/Hatchers du brief V2 ; tout design importé passe
  par l’assistant qualité (M9) avant usage.
- SF-13.3 Aucune fonction cœur ne dépend d’un compte ou d’un abonnement.

### M14 — Aide et apprentissage (P1/P2)
- SF-14.1 Tutoriels par tâche de 2-5 minutes, déclenchables au point d’usage
  (leçon Embroidery Legacy) : première broderie, appliqué, lettrage, jersey…
- SF-14.2 Recettes tissus commentées (le « pourquoi » de M6) et glossaire français
  intégré, accessible depuis chaque paramètre.

---

## 6. Exigences transverses

- **SF-T01 (P1) Multiplateforme :** Windows, Mac (arm64 inclus), Linux — sans
  émulation obligatoire (leçons Ink/Stitch, Embrilliance). Mobile : visualisation et
  envoi seulement, pas de numérisation (phase 3).
- **SF-T02 (P1) Performance :** cas standard < 10 000 points ; génération d’un motif
  de 100 mm² < 30 s ; interface fluide sur machine modeste.
- **SF-T03 (P1) Fiabilité :** sauvegarde automatique, annulation partout, aucun
  export sans vérification de cadre/format (M9/M11).
- **SF-T04 (P2) Tactile et accessibilité :** usage tactile possible (Embird),
  zoom d’interface, contrastes, raccourcis clavier complets.
- **SF-T05 (P1) Souveraineté des données :** fichiers locaux transparents, format
  natif documenté, artwork SVG conservé ; pas de télémétrie cachée.
- **Modèle (rappel brief V2, hors fonctionnel strict) :** open-source + services
  (formation/support/personnalisation) + dons ; gratuit pour commencer.

---

## 7. Critères d’acceptation du produit

1. **Prise en main :** une débutante (persona A) réussit une première broderie guidée
   en moins de 15 minutes ; un artisan (persona B) est autonome en moins d’une heure.
2. **Qualité :** sur les cas standards des parcours §4, assistant qualité à zéro alerte
   bloquante et aucun dépassement de cadre à l’export.
3. **Compatibilité :** exports DST/PES/JEF/VP3 vérifiés sur machines ou outils tiers
   représentatifs de chaque marque (profils SF-11.2).
4. **Complétude moteur :** suite de tests du projet verte (lot 1 : 28 tests, 05/12/2026)
   et règles T1-T11 toutes actives dans l’assistant qualité.
5. **Non-verrouillage :** un projet créé dans le logiciel reste ouvrable et exportable
   sans compte, sans abonnement et sans connexion.

---

## 8. Phasage (aligné brief V2 §7 et lot 1 livré)

| Phase | Contenu | État |
|---|---|---|
| 0 — Moteur validateur | Modèle de points + règles T1-T8 (POC) | Fait |
| 1 — Alpha moteur | Génération satin/fill, sous-couche, compensation, ordonnancement 2-opt, export DST, règles Pfaff T9-T11 | **Fait le 05/12/2026 (OpenCode, 28 tests OK)** |
| 2 — Alpha produit | Édition manuelle complète, lettrage, presets tissus M6, aperçu réaliste v1, exports PES/JEF/VP3, profils machines, assistant qualité v1, mode Assister | À faire |
| 3 — Early adopters | Artisans costumiers tests grandeur nature, tutoriels M14, multi-hooping, bibliothèque de designs livrée | À faire |
| 4 — Publique/Pro | Production multi-machines, polices étendues, bibliothèque communautaire optionnelle, mobile consultation | À faire |

---

## 9. Hors périmètre et décisions ouvertes

- **3D sur le corps** (brief V2 §3.2) : hors périmètre v1 ; option long terme =
  lien vers des outils 3D externes, l’aperçu 2D sur pièce restant la référence.
- **Stack technique (redémarrage acté le 05/12/2026 par Raph) :** backend **Rust** + frontend **web** — voir `documentation/techniques/DECISION_ARCHITECTURE_RUST_WEB.md` (remplace la décision Lazarus, abandonnée : outillage agent trop faible sur cet écosystème).
- **Nom du produit et du format natif :** à décider (le format doit rester ouvert
  et documenté, dans l’esprit Ink/Stitch).
- **Cloud obligatoire :** explicitement refusé (SF-UX-08) ; cloud optionnel seulement.
- **Cuir et matériaux industriels lourds :** limites machines usuelles (ex. Pfaff 750 :
  une aiguille, pas de cuir) — le profil machine doit les afficher honnêtement.

---

## 10. Sources (veille du projet)

- `documentation/logiciels/README.md` — index des 13 logiciels + synthèse marché.
- `documentation/logiciels/SELECTION_tableau.md` — choix par profil, prix indicatifs.
- Fiches individuelles : Wilcom, Hatch, Brother PE-Design 11, Embird, BERNINA V9,
  Tajima DG17, Floriani, Janome, Embrilliance, Stitch Era, Ink/Stitch,
  Embroidery Legacy, mySewnet (`documentation/logiciels/`).
- `documentation/logiciels/REFERENCES_formats.md` — formats ↔ machines.
- `documentation/fonctionnelles/PRODUCTION_BRIF_Nouveau_logiciel_V2.md` — vision,
  cible costumier, priorités ★, phasage.
- `documentation/techniques/TECHNICAL_SPEC_DIGITIZATION_ENGINE.md` — règles de points,
  ordonnancement, DST, indicateurs (§5, §6, §9).
- `documentation/specs/PFAFF_Expression_750_technique.md` — profil machine de référence.

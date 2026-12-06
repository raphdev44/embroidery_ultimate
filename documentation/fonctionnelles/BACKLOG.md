# Priorisation et backlog — « meilleur logiciel de broderie »

> Écrit le 05/12/2026, à partir de `SPECIFICATIONS_FONCTIONNELLES.md` (même dossier)
> et de l’état réel du code au 05/12/2026 (moteur lot 1 livré, 28 tests verts).
> Méthode : priorité = valeur pour les personas A (débutante) et B (artisan
> costumier, cible du brief V2) × dépendances techniques × testabilité.
> Tailles S/M/L = ordres de grandeur de développement (S ≈ 1-2 j, M ≈ 3-5 j,
> L ≈ 1 semaine), **à re-estimer avec le développeur avant chaque sprint** —
> ce sont des hypothèses de planification, pas des engagements.

---

## 1. Le MVP (identifié)

**Objectif MVP — prouver la promesse en une boucle complète :**
un artisan ou une débutante prend un dessin simple (logo SVG), choisit sa machine
et son tissu dans des presets, obtient un motif généré correctement, voit
l’assistant qualité lui expliquer les problèmes en français, prévisualise,
et exporte un fichier que **sa machine brode du premier coup**.

### Dans le MVP
- Import d’un artwork SVG ou PNG simple (affichage + calques de base).
- Génération complète à partir du moteur du lot 1 : satin, fill, run,
  sous-couche, compensation, ordonnancement — étendue aux **polygones simples**
  (le lot 1 ne fait que des rectangles en fill).
- **Presets d’abord** : profils machines (Pfaff creative expression 750 de
  référence + profil générique DST) et 3 recettes tissus (coton, jersey, denim)
  qui règlent densité/sous-couche/compensation (SF-06.1, version réduite).
- Assistant qualité T1-T11 **présenté en langage clair** avec localisation des
  problèmes sur le motif (SF-09.x, affichage seulement — le moteur de règles existe).
- Aperçu réaliste v1 (points rendus sur fond du tissu choisi) + lecture simulée
  et indicateurs (points, temps estimé, fil, sauts).
- Export **DST vérifié** (la Pfaff 750 accepte le DST ; voir
  `documentation/specs/PFAFF_Expression_750_technique.md`), blocage si
  dépassement du cadre, fiche de production simple.

### Hors MVP (arbitrages assumés)
- **Photo → broderie automatique** (SF-03.1) : signature du produit, mais complexe
  (réduction de couleurs). Reportée juste après le MVP ; le MVP prouve d’abord la
  boucle vectoriel → machine.
- Édition manuelle experte complète (SF-04.4), lettrage/polices (M5),
  multi-hooping (SF-08.2), envoi WiFi, cloud/communauté (M13), production
  multi-machines (M12) : post-MVP, dans cet ordre (§4).
- Exports PES/VP3/JEF : post-MVP immédiat (Sprint 5). Le DST suffit pour la
  machine de référence du projet.

### Critères de sortie du MVP (testables)
1. Parcours §4.2 de la spec exécuté de bout en bout sur un logo SVG d’exemple :
   import → presets → génération → qualité sans alerte bloquante → aperçu →
   export DST, en **moins d’une heure** pour un utilisateur non formé (persona B).
2. Le DST exporté est relu par un décodeur indépendant (test automatisé
   aller-retour) et, si la machine est disponible, **brodé sur la Pfaff 750**
   sans point cassé ni dépassement (test humain consigné au journal).
3. Suite complète verte : les 28 tests du lot 1 + tests E2E ajoutés, zéro
   régression.
4. Aucun export possible hors cadre machine (T9 bloquant vérifié par test).

---

## 2. Socle déjà livré — Sprint 0 (fait)

| Item | Contenu | État (05/12/2026) |
|---|---|---|
| Moteur lot 1 | Satin, fill rectangle, sous-couche, compensation, ordonnancement NN+2-opt, export DST (`sources/engine/`) | Fait — OpenCode/deepseek-v4.1-flash-free |
| Validateur | Règles T1-T8 (POC) + T9-T11 Pfaff (`tests/moteur/`) | Fait |
| Tests | `python -m unittest discover` → 28 tests OK, relancés et vérifiés par Michel | Fait |

---

## 3. Sprints du MVP

> **⚠️ Redémarrage architecture (05/12/2026)** : les Sprints 1 à 4 ci-dessous décrivent l’ancien plan Lazarus, **superseded** par la décision Rust + web (`techniques/DECISION_ARCHITECTURE_RUST_WEB.md`) — ne pas exécuter les prompts Lazarus Sprint 2/3. Conservés comme historique et référence fonctionnelle ; le plan sur la nouvelle stack redémarre au Sprint R1 (socle Rust/API/web, ADR §Reprise).

Chaque sprint se termine par une **démo exécutable** et des critères vérifiables
sans ouvrir le code. Definition of Done commune : tests verts (dont les 28 du
lot 1), journal `PROJET_BRODERIE.md` mis à jour, démo rejouable, aucun fichier
de `documentation/logiciels/` modifié.

### Sprint 1 — « Ouvrir le projet dans Lazarus »
**Démo de fin :** l’application se lance (Windows au minimum), on y glisse un logo
SVG, il s’affiche ; un motif fixture existant s’affiche en points avec son nombre
de points. Stack actée par Raph le 05/12/2026 : **Lazarus (Free Pascal/LCL)**, installé en `C:\lazarus` —
portage du moteur en Free Pascal dès ce lot (décision PO du 05/12/2026) : voir `documentation/techniques/DECISION_STACK_LAZARUS.md` et les stories détaillées `fonctionnelles/USER_STORIES_LOT1.md`.

| ID | Item | Réf. spec | Taille |
|---|---|---|---|
| BL-101 | Projet Lazarus squelette multiplateforme (build Windows vérifié via IDE/lazbuild) + **portage Free Pascal du moteur** (modèle, géométrie, satin, fill, sous-couche, compensation, sequencing, DST) avec parité vérifiée contre l’oracle Python — stories détaillées : `fonctionnelles/USER_STORIES_LOT1.md` | SF-T01, SF-04.1 | L |
| BL-102 | Squelette d’application dans la stack retenue : fenêtre, menus FR, langue claire de base | SF-UX-09 | M |
| BL-103 | Ouverture/import artwork SVG/PNG, affichage calques plats, zoom/pan | SF-02.1 | M |
| BL-104 | Rendu visualisation d’un `Motif` existant (fixture du lot 1) en points, compteur affiché | SF-10.1 (v0) | S |

**Sortie :** application Lazarus (moteur Pascal inclus) qui build et se lance sur Windows ; démo d’ouverture rejouable ; parité moteur Pascal/Python démontrée par tests.

### Sprint 2 — « Presets d’abord : générer juste, expliqué simplement »
**Démo de fin :** sur le logo SVG témoin, génération complète après choix
« Pfaff 750 + jersey » ; l’assistant qualité liste ses alertes en français avec
localisation sur le motif ; plus aucune alerte bloquante après corrections.

| ID | Item | Réf. spec | Taille |
|---|---|---|---|
| BL-201 | Profils machines v1 : Pfaff 750 (360×350, variante 360×200, point max 6 mm) + générique DST | SF-11.2 | S |
| BL-202 | Recettes tissus v1 : coton, jersey, denim → densité/sous-couche/compensation + stabilisateur proposé expliqué | SF-06.1, SF-06.2 | M |
| BL-203 | Génération run + **fill polygonal** (scanline sur polygones simples, angle + décalage en brique) | SF-04.1 | L |
| BL-204 | SVG → motif : affectation automatique par zone (satin/fill/run selon largeur), couleurs du SVG conservées comme fils | SF-03.2 | M |
| BL-205 | Assistant qualité v1 : T1-T11 affichées en langage clair, localisation visuelle, une correction 1-clic (ex. sous-couche manquante) | SF-09.1-09.3 | M |

**Sortie :** parcours §4.2 exécutable jusqu’à l’aperçu qualité ; tests unitaires
nouveaux verts sur fill polygonal et recettes.

### Sprint 3 — « L’interface définitive prend forme » (redéfini le 05/12/2026 à la demande du PO)
**Démo de fin :** les deux premiers parcours utilisateurs tournent de bout en bout dans la nouvelle interface, sur le logo témoin : (1) **Assister** « Première broderie » en 5 étapes (artwork → machine & tissu → génération → contrôle qualité → aperçu & export), sans quitter le parcours ; (2) **Créer** (artisan) : ouvrir un SVG, presets, générer, corriger une alerte, exporter — dans l’espace de travail direct. L’aperçu réaliste v1, la lecture simulée et les indicateurs deviennent l’étape « Aperçu » des parcours (ex-BL-301/302/303), pas un sprint séparé ; le tri intelligent des couleurs (ex-BL-304) passe au post-MVP (BL-510). Le layout (shell + tokens) est gelé après validation par le PO d’une maquette/capture, avant de câbler les parcours.

| ID | Item | Réf. spec | Taille |
|---|---|---|---|
| BL-301 | Architecture UI définitive v1 : shell (menu, barre d’outils contextuelle, zone centrale artwork/motif, panneau latéral presets/propriétés, panneau qualité, barre d’état), design tokens LCL (couleurs, typographies, espacements, bouton primaire unique par écran, états désactivés, tenue au redimensionnement/DPI), modes Assister/Créer/Expert avec bascule sans perte d’état (artwork, presets, motif) | SF-UX-01, SF-UX-07, SF-T04 | L |
| BL-302 | Parcours Assister « Première broderie » (déplacé de l’ancien BL-403) : stepper 5 étapes annulable, une action primaire par étape, aucun paramètre Expert en mode Assister, interruption/reprise sans perte des choix | SF-UX-03, spec §4.1 | M |
| BL-303 | Parcours Créer (artisan) dans l’espace de travail direct : ouvrir un SVG, presets au panneau latéral, générer, corriger une alerte qualité, exporter (Ctrl+E) ; fichiers artwork récents (MRU local persistant) | spec §4.2, SF-UX-02, SF-UX-05 | M |
| BL-304 | Étape Aperçu intégrée aux parcours : rendu des points sur fond du tissu du preset, lecture simulée à vitesse réglable (lecture/pause/avance), indicateurs points / temps estimé / fil par couleur / sauts et coupes cohérents avec les formules spec technique §7/§9 | SF-10.1, SF-10.2, SF-07.3, SF-10.3 | M |
| BL-305 | Tests de navigation/parcours : logique d’état du stepper, activation des actions et bascule de modes testées hors GUI dans le harnais Pascal ; checklist manuelle des deux parcours consignée au README UI ; non-régression J1-J3 (import, démo 739 points, export DST octet-pour-octet inchangé) | SF-T03 | M |

**Sortie :** une personne non entraînée termine le parcours Assister sur le logo témoin sans aide externe ; le parcours Créer aboutit au même export DST vérifié ; les estimations de l’étape Aperçu sont vérifiées par tests sur cas connus (ex. exemple chiffré spec technique §7).

### Sprint 4 — « Exporter et broder » = **sortie MVP**
**Démo de fin :** parcours complet du §1 exécuté et chronométré ; DST exporté,
relu par décodeur, brodé sur la Pfaff 750 si disponible (sinon consigné comme
test restant explicite, pas maquillé).

| ID | Item | Réf. spec | Taille |
|---|---|---|---|
| BL-401 | Export DST durci : garde-fou cadre du profil (T9 bloquant), test aller-retour décodeur indépendant | SF-11.1, SF-11.2 | M |
| BL-402 | Fiche de production simple (ordre des couleurs, temps, fil, cadre) en HTML/PDF | SF-11.4 | S |
| BL-403 | ~~Parcours guidé « Première broderie »~~ — déplacé au Sprint 3 (BL-302) le 05/12/2026 | SF-UX-03 | — |
| BL-404 | Packaging Windows + tests E2E du parcours MVP automatisés | SF-T01, SF-T03 | M |
| BL-405 | Test machine réelle (Pfaff 750) : broderie du logo témoin, résultat consigné au journal | §7.2 spec | S |

**Sortie MVP :** les 4 critères du §1 ci-dessus sont cochés ou l’écart restant est
écrit noir sur blanc au journal — pas de « presque » silencieux.

---

## 4. Backlog post-MVP (priorisé, à découper en sprints au fur et à mesure)

| ID | Epic / items | Valeur | Réf. spec | Taille ≈ |
|---|---|---|---|---|
| BL-501 | Exports **PES puis VP3**, profils Brother/Janome (envois fichiers d’abord, WiFi ensuite) | Débloque les machines des personas A/C hors DST seul | SF-11.1-11.3 | L |
| BL-502 | **Photo → broderie** v1 : réduction de couleurs guidée, aperçu avant/après, simplification réglable | Parcours signature débutante (§4.1) | SF-03.1, SF-03.3 | L |
| BL-503 | **Lettrage/monogrammes** : bibliothèque v1 (~60 polices), texte sur chemin, re-numérisation au redimensionnement | Besoin costumier fréquent (dos, accessoires) | SF-05.x | L |
| BL-504 | Édition manuelle experte : reshape de nœuds, appliqué, découpage de colonnes > 7 mm, sous-couches avancées (cross-hatch, German) | Contrôle pro complet (persona C/D) | SF-04.2-04.4 | L |
| BL-505 | **Multi-hooping 1 clic** + déclinaison par tailles de vêtement (re-numérisation par taille) | Motifs plus grands que le cadre ; séries costumier | SF-08.2, SF-12.1 | M-L |
| BL-506 | Aperçu réaliste v2 (matière du fil/tissu, ombres) + bibliothèque de designs livrée | Confiance avant broderie, plaisir d’usage | SF-10.1, SF-01.2 | M |
| BL-507 | Production petit atelier : matrices de répétition, rapports, envoi WiFi/USB direct | Persona C/D, fin des allers-retours USB | SF-12.2-12.3, SF-11.3 | M |
| BL-508 | Communauté/partage local + catalogue en ligne **optionnel** (designs, recettes) ; tactile et zoom interface | Effet réseau brief V2 sans verrouillage | SF-13.x, SF-T04 | M |
| BL-509 | Polices étendues (~130), création de police depuis TrueType, cloud optionnel, mobile consultation | Complétude « meilleur de tous les temps » | SF-05.1, SF-13.3, SF-T01 | L |
| BL-510 | Tri intelligent des couleurs (regroupement + ordre minimisant les changements), déplacé de l’ancien Sprint 3 | SF-07.2 | S |

Ordre de sortie post-MVP à réévaluer après les retours des premiers utilisateurs
(early adopters du brief V2, phase 3) : BL-501 et BL-502 sont les candidats
naturels des deux sprints suivants.

---

## 5. Risques et points de vigilance

- **Stack UI tranchée : Lazarus** (décision Raph du 05/12/2026, remplace la recommandation Qt du brief V2 §8) → le risque devient la **parité du portage Pascal** avec le moteur Python de référence (tests oracles dans les stories du lot 1) ;
  le validateur T1-T11 reste en Python jusqu’au Sprint 2 (BL-205), sauf décision contraire du PO en relecture des stories du lot 1.
- **Fill polygonal** : le lot 1 ne fait que des rectangles ; BL-203 est le plus gros
  risque technique du MVP — d’où son placement tôt (Sprint 2), avec tests sur
  polygones simples (convexes d’abord, concaves ensuite si le temps le permet).
- **Formats PES/VP3** plus complexes que DST → volontairement hors MVP ; DST seul
  couvre la machine de référence, ce qui borne le risque de calendrier.
- **Test machine réelle** : dépend de la disponibilité de la Pfaff 750 ; prévu en
  BL-405 avec consignation honnête si impossible à la date du sprint.
- **Interface définitive (Sprint 3)** : geler le layout (shell + tokens) après validation PO d’une maquette/capture, avant de câbler les parcours — sinon le sprint se disperse en retouches visuelles.
- **Ne pas dériver** : toute demande nouvelle en cours de sprint va au backlog
  post-MVP (§4) sauf si elle casse un critère de sortie du sprint en cours.

---

## 6. Traçabilité

- Chaque item BL-xxx renvoie aux exigences SF de `SPECIFICATIONS_FONCTIONNELLES.md`.
- Le phasage §8 de la spec est remplacé, pour l’exécution, par le présent
  découpage Sprint 0 → Sprint 4 (MVP) → backlog post-MVP.
- État au 05/12/2026 : **redémarrage architecture acté par le PO — Rust (back) + front web** (voir `techniques/DECISION_ARCHITECTURE_RUST_WEB.md`) ; Sprints 1-4 Lazarus superseded (historique, prompts à ne pas exécuter) ; reprise à replanifier dès le Sprint R1 (socle) ; actifs conservés : spec, backlog affiné, oracle Python (70 tests pytest), code Lazarus supprimé sur demande du PO.

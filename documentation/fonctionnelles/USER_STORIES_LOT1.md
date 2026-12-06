# User stories détaillées — Lot 1 (application Lazarus + moteur Pascal)

> Raffinage du 05/12/2026, mené avec Raph en PO.
> **Décisions PO actées au raffinage (formulaire du 05/12/2026) :**
> - **Portage Pascal du moteur dès ce lot** (pas de CLI Python, pas de réécriture
>   reportée après le MVP) — remplace la conséquence « CLI Python » de
>   `documentation/techniques/DECISION_STACK_LAZARUS.md`, corrigée en conséquence ;
> - **Windows d’abord** pour la démo (Mac/Linux au packaging, Sprint 4) ;
> - Import artwork : **SVG + PNG en affichage seul**, aucune édition ce lot.
> **Périmètre du lot 1 confirmé par le PO le 05/12/2026 (« oui »)** : le « lot 1 »
> = Sprint 1 du backlog (`BACKLOG.md`), application Lazarus sur la base du moteur
> livré, découpé en jalons J1-J3 (§3).
>
> Sources : `SPECIFICATIONS_FONCTIONNELLES.md`, `BACKLOG.md` (Sprint 1, BL-101 à
> BL-104), spec technique moteur §2/§4/§5/§6/§7, moteur Python du lot 1
> (`sources/engine/`, 28 tests verts) qui sert d’**oracle de parité**.
> Estimation : points relatifs (1 ≈ demi-journée, 2 ≈ 1 j, 3 ≈ 2 j, 5 ≈ 3-4 j),
> hypothèses à re-estimer avec le développeur.

---

## 1. Objectif du lot et démo de fin

**Objectif :** une application Lazarus (Windows) qui se lance, ouvre le projet,
affiche un artwork SVG/PNG, et affiche un motif **généré par le moteur porté en
Free Pascal** — satin, fill, sous-couche, compensation, ordonnancement, export
DST — avec une parité démontrée contre le moteur Python de référence.

**Démo de fin de lot (testable telle quelle) :**
1. Build en ligne de commande (`lazbuild`) sans IDE, sur un poste propre.
2. Lancement : fenêtre en français, glisser-déposer d’un logo SVG et d’un PNG,
   affichés correctement (zoom/pan).
3. Bouton démo « Motif de démonstration » : le moteur Pascal génère un motif
   (colonne satin + zone fill avec sous-couche), affiché en points avec compteur.
4. Export DST du motif de démo, relu par le test de décodage : écart zéro sur
   les coordonnées des points de fixture.
5. Suite de parité verte (tests Pascal + les 28 tests Python oracle toujours verts).

**Hors périmètre du lot (rappel explicite) :** génération depuis le SVG importé
(Sprint 2, BL-204), presets tissus/machines (Sprint 2), assistant qualité dans
l’UI (Sprint 2, BL-205 — le validateur T1-T11 reste en Python jusque-là),
aperçu réaliste sur tissu (Sprint 3), édition de l’artwork, builds Mac/Linux.

---

## 2. Stories

### US-L1-01 — Squelette Lazarus qui build en ligne de commande
*En tant que développeur, je veux un projet Lazarus versionné qui se compile
avec `lazbuild` sans l’IDE, afin de travailler en reproductible (et de pouvoir
déléguer à un agent CLI plus tard). Réf. : BL-101/102, SF-T01. Estimation : 2.*

Critères d’acceptation :
- Étant donné le dépôt, quand on exécute le build documenté
  (`lazbuild` sur le `.lpi`, commande exacte écrite dans le README du projet),
  alors il réussit sous Windows et produit l’exécutable.
- La fenêtre principale s’ouvre, titre « Projet broderie » (nom de travail),
  menus en français, redimensionnable, aucune dépendance non documentée.
- Les artefacts de build (exe, unités `.ppu`/`.o`, répertoires de sortie) sont
  ignorés par git ; le dépôt ne contient que sources et fichiers projet.
- Le README du projet documente : prérequis (`C:\lazarus`, FPC 3.2.2 vérifié),
  commande de build, commande de lancement, commande de test.

### US-L1-02 — Modèle de données et géométrie portés en Pascal
*En tant que développeur, je veux les types `Motif`/`Stitch` et les utilitaires
de géométrie portés en Free Pascal à l’identique du Python, afin que tout le
reste du portage s’appuie sur des types stables. Réf. : moteur Python
`model.py`/`geometry.py`. Estimation : 3. Dépend de US-L1-01.*

Critères :
- Les types Pascal couvrent les mêmes champs que `Stitch`/`Motif` (x, y, length,
  width, spacing, type, underlayer, density, jump, color_index,
  pull_compensation_mm ; name, width/height/area).
- Tests FPCUnit : création d’un motif fixture identique à celui des tests
  Python (mêmes valeurs), distances/angles calculés identiques à ±1e-9 près.
- Aucune logique métier dans cette story (types + géométrie seulement).

### US-L1-03 — Générateur satin et compensation de traction
*En tant qu’artisan costumier (persona B), je veux que le moteur Pascal génère
une colonne satin correcte, afin de voir dans l’application la matière de base
de toute broderie de contour/lettre. Réf. : spec technique §2.1/§4. Estimation : 3.
Dépend de US-L1-02.*

Critères :
- Étant donné une colonne définie par deux rails parallèles de même taille et
  une largeur w, quand on génère, alors les points alternent rail-gauche/rail-droit
  avec un espacement de 0,40 mm (parité de nombre de points avec l’oracle Python,
  écart toléré : 0 sur les fixtures du lot 1).
- La fonction de compensation rend : 2 mm → +0,15 mm ; 5-6 mm → +0,25 à +0,30 mm ;
  gras/élastique → +0,40 mm (tableau §4), testée unitairement à ces trois valeurs.
- Les points générés portent `width` et `pull_compensation_mm` renseignés
  (exploitables par le futur assistant qualité).

### US-L1-04 — Fill tatami (rectangle) et sous-couche
*En tant qu’artisan costumier, je veux une zone de remplissage tatami générée
correctement avec sa sous-couche, afin de remplir les surfaces du motif de
démonstration. Réf. : spec technique §2.2/§3/§7. Estimation : 5.
Dépend de US-L1-02.*

Critères :
- Rectangle w×h, angle 0° : longueur de point 3 mm, espacement 0,40 mm,
  décalage en brique d’un demi-point entre rangées ; nombre de points égal à
  l’estimation `surface/(3,0 × 0,40)` à ±2 points près sur les fixtures.
- Sous-couche présente (edge run dans les cas simples du lot 1) dès que la
  taille dépasse 5 mm ; absente en dessous ; angle du remplissage de
  sous-couche tatami à 90° du motif de couverture quand elle est en tatami.
- Parité avec l’oracle Python sur les fixtures rectangle du lot 1
  (nombre de points et présence de sous-couche identiques).

### US-L1-05 — Ordonnancement plus-proche-voisin + 2-opt
*En tant qu’artisan, je veux que le moteur range les objets intelligemment,
afin de perdre moins de temps en sauts et changements de couleur. Réf. : spec
technique §5. Estimation : 3. Dépend de US-L1-03 et US-L1-04.*

Critères :
- Les objets sont groupés par couleur avant ordonnancement.
- Sur un cas de 4 objets de même couleur en ordre aléatoire, la distance
  totale des connecteurs après 2-opt borné est ≤ celle de l’oracle Python
  (même algorithme, même borne d’arrêt §5.3 : 50 pas sans amélioration).
- Un connecteur entre objets de même couleur à plus de 2 mm produit un point
  `JUMP` explicite ; à 2 mm ou moins, pas de jump.

### US-L1-06 — Export DST en Pascal
*En tant qu’utilisateur, je veux exporter le motif de démonstration en DST,
afin de vérifier que le moteur Pascal parle déjà à une machine (ou à un
décodeur). Réf. : spec technique §6.1. Estimation : 3. Dépend de US-L1-05.*

Critères :
- Fichier : en-tête ASCII de 512 octets avec `LA:`, `ST:`, `CO:`, `AX/AY`,
  `MX/MY` ; enregistrements de 3 octets ; coordonnées en 0,1 mm décomposées
  en ternaire pondéré 1/3/9/27/81 ; tout déplacement > 12,1 mm découpé en
  enregistrements multiples de portée ≤ 12,1 mm.
- Codes jump / changement de couleur / fin conformes à §6.1, dernier
  enregistrement = fin.
- Test de décodage (dans la suite Pascal) : relire le DST produit et retrouver
  les coordonnées des points de fixture à ±0,1 mm près ; `ST:` cohérent avec
  le nombre d’enregistrements relus.
- Parité oracle : sur la fixture du lot 1, même nombre d’enregistrements que
  le DST produit par le moteur Python (en-tête `LA:` normalisé dans le test).

### US-L1-07 — Ouvrir l’application et importer un artwork
*En tant qu’artisan costumier, je veux glisser un logo SVG ou un PNG dans
l’application et le voir s’afficher, afin de commencer mon travail sans
conversion préalable. Réf. : BL-103, SF-02.1. Estimation : 3. Dépend de US-L1-01.*

Critères :
- Étant donné un fichier `.svg` valide, quand je le glisse (ou l’ouvre via le
  menu), alors il s’affiche à l’écran, mis à l’échelle pour tenir dans la zone
  de travail, titre de la fenêtre = nom du fichier.
- Même comportement pour un `.png` (JPEG accepté si le composant LCL le permet
  sans dépendance externe ; sinon message clair listant les formats acceptés).
- Zoom molette centré curseur + déplacement par glisser, fluides sur un logo
  A4 à 300 dpi.
- Fichier corrompu ou format refusé : message en français nommant le fichier et
  la cause probable, application toujours utilisable, aucun crash.

### US-L1-08 — Voir le motif généré en points
*En tant qu’artisan, je veux voir le motif produit par le moteur Pascal
s’afficher en points avec son compteur, afin de juger le résultat avant de
parler d’export. Réf. : BL-104, SF-10.1 v0. Estimation : 3.
Dépend de US-L1-03, US-L1-04, US-L1-07.*

Critères :
- Un bouton « Motif de démonstration » (libellé provisoire du lot 1) génère via
  le moteur Pascal un motif satin + fill avec sous-couche et l’affiche en
  points dans la zone de travail ; le compteur affiché égale le nombre réel
  de points du motif (vérifié par test, pas recalculé côté UI).
- Zoom/pan fonctionnent aussi sur la vue points ; retour à l’artwork importé
  sans perte (les deux vues coexistent dans le lot).
- Aucune donnée de démonstration codée en dur dans l’UI : le motif vient du
  moteur (test : changer la fixture change l’affichage).

### US-L1-09 — Langage clair et erreurs actionnables dès la coquille
*En tant que débutante (persona A), je veux des menus et messages en français
simple, afin de ne jamais être bloquée par du jargon. Réf. : SF-UX-09.
Estimation : 2. Dépend de US-L1-01.*

Critères :
- Tous les menus, boutons et messages du lot 1 sont en français ; tout terme
  technique affiché (DST, motif, point…) a une infobulle d’explication simple.
- Chaque message d’erreur du lot (import, build moteur, export) dit quoi
  s’est passé, sur quel fichier, et quoi faire ensuite.
- Aucune chaîne de l’interface n’est codée en dur dans les unités métier :
  les textes d’UI vivent côté application (préparation i18n future, sans
  en faire une story séparée ce lot).

### US-L1-10 — Parité moteur Pascal / oracle Python et non-régression
*En tant que développeur (et PO qui doit pouvoir valider), je veux une preuve
automatisée que le moteur Pascal fait la même chose que le moteur Python,
afin de pouvoir abandonner le Python en confiance. Estimation : 3.
Dépend de US-L1-03 à US-L1-06.*

Critères :
- Les 28 tests Python du lot 1 continuent de passer tels quels pendant tout
  le lot (le Python devient oracle figé, plus aucune évolution fonctionnelle).
- La suite Pascal (FPCUnit, lançable en ligne de commande) couvre les mêmes
  cas que `tests/unit/` du Python sur les périmètres portés (satin, fill,
  sequencing, DST) et passe au vert en une commande documentée.
- Un tableau de parité est consigné au journal du projet : par fonction
  (génération, ordonnancement, DST) → nombre de points / enregistrements
  Python vs Pascal sur fixtures partagées, écarts et tolérances assumées.

---

## 3. Découpage en jalons testables à l’intérieur du lot

| Jalon | Stories | Démo vérifiable |
|---|---|---|
| J1 — « La fenêtre » | US-L1-01, US-L1-07*, US-L1-09 (*affichage artwork seul) | Build CLI propre ; logo SVG/PNG glissé-déposé et affiché, zoom/pan, erreur propre sur fichier invalide |
| J2 — « Le moteur dedans » | US-L1-02, US-L1-03, US-L1-04, US-L1-08 | Motif de démonstration généré par le Pascal et affiché en points avec compteur exact |
| J3 — « Il exporte, il prouve pareil » | US-L1-05, US-L1-06, US-L1-10 | DST relu par décodeur de test ; tableau de parité Python/Pascal au journal |

Chaque jalon laisse le dépôt dans un état lançable et testé (les 28 tests
Python verts + tests Pascal du périmètre livré).

---

## 4. Hors périmètre du lot 1 (déjà planifié, ne pas glisser)

- Génération depuis l’artwork importé, presets machines/tissus — Sprint 2.
- Assistant qualité dans l’UI et portage Pascal du validateur T1-T11 — Sprint 2
  (BL-205), sauf décision contraire du PO (voir §8).
- Aperçu réaliste sur tissu, simulation — Sprint 3.
- Exports PES/VP3/JEF, fills polygonaux — post-MVP / Sprint 2 (BL-203).
- Builds macOS/Linux, envoi WiFi/USB, édition de l’artwork.

---

## 5. Definition of Done du lot

- Build `lazbuild` documenté et rejoué depuis un shell propre (Windows).
- Tests : 28 Python verts (oracle figé) + suite Pascal verte en une commande.
- Démo de fin du §1 rejouable par le PO sans aide.
- Journal `PROJET_BRODERIE.md` à jour (jalons, tableau de parité, écarts).
- `documentation/logiciels/` inchangée ; aucun commit sans demande du PO.

---

## 6. Décisions PO consignées (formulaire du 05/12/2026)

| Question | Réponse du PO | Effet sur le lot |
|---|---|---|
| Interface app↔moteur | **« Non — portage Pascal du moteur dès ce lot »** | Suppression de la CLI Python ; US-L1-02 à 06 et 10 ajoutées au lot ; `DECISION_STACK_LAZARUS.md` et `BACKLOG.md` corrigés en conséquence |
| OS de la démo | **Windows d’abord** | Builds Mac/Linux restent au packaging Sprint 4 |
| Import artwork | **SVG + PNG en affichage seul** | US-L1-07 bornée à l’affichage ; aucune édition ce lot |
| Périmètre du « lot 1 » | **« oui » (PO, 05/12/2026)** | Sprint 1 du backlog confirmé, jalons J1-J3 (§3) |

---

## 7. Traçabilité

| Story | Backlog | Spec |
|---|---|---|
| US-L1-01, 09 | BL-101, BL-102 | SF-T01, SF-UX-09 |
| US-L1-07 | BL-103 | SF-02.1 |
| US-L1-08 | BL-104 | SF-10.1 (v0) |
| US-L1-02 à 06, 10 | BL-101 (étendu par décision PO : portage moteur) | SF-04.1 (périmètre lot 1), spec technique §2/§4/§5/§6/§7 |

---

## 8. Questions ouvertes pour le PO (relecture)

1. **Périmètre du lot 1** — ✅ résolu le 05/12/2026 : le PO a confirmé (« oui »)
   que ce lot = Sprint 1 du backlog, tel que découpé ci-dessus (J1-J3).
2. **Validateur Pascal** : on laisse T1-T11 en Python jusqu’au Sprint 2
   (BL-205), ou tu veux le portage des règles dès ce lot (US supplémentaire) ?
3. **Fixtures partagées Python→Pascal** : le tableau de parité (US-L1-10) peut-il
   s’appuyer sur des fixtures JSON générées par le Python (pont de dev
   temporaire, jamais livré à l’utilisateur) ?

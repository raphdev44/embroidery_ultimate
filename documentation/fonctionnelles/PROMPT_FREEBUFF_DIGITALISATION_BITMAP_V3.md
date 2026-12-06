Tu travailles dans C:\DEV\projet_broderie. Le backend Rust et le frontend web sont en place, la digitalisation bitmap v1/v2 existe mais produit des résultats jugés médiocres par le PO sur images réelles (voir diagnostic). Cette tranche est la digitalisation bitmap v3 — elle remplace intégralement l’approche v2 précédente.

Lis d’abord :
- documentation/techniques/DIAGNOSTIC_DIGITALISATION_BITMAP.md — diagnostic complet (causes D1 à D8, plan correctif §3, décision PO §4) : c’est la source de vérité de cette tranche
- documentation/techniques/DECISION_ARCHITECTURE_RUST_WEB.md
- documentation/fonctionnelles/SPECIFICATIONS_FONCTIONNELLES.md : M2 (SF-02.1), M3 (SF-03.1, SF-03.3), M6 (recettes tissus)
- documentation/fonctionnelles/BACKLOG.md : BL-502
- Les fiches de veille : documentation/logiciels/brother-pe-design11.md (PhotoStitch), hatch-embroidery.md (PhotoStitch), embird.md (Sfumato Stitch)
- documentation/techniques/TECHNICAL_SPEC_DIGITIZATION_ENGINE.md : pipeline §1, types de point §2, sous-couche §3, compensation §4
- Le code actuel concerné : crates/engine/src/bitmap.rs (parse_bitmap v2 : décodage, median-cut CIELAB, retrait de fond actuel, contours), assign_bitmap.rs (classification actuelle par composante), polygon.rs (fill_polygon_with_holes actuel), run.rs, satin.rs, fill.rs, underlay.rs, compose.rs (assemble), sequencing.rs, dst.rs, quality.rs, presets.rs ; crates/api/src/routes.rs (generate_handler, branche raster v2) ; apps/web/src/sections/GenerateSection.tsx, state.ts (+ state.test.ts)

INTERDICTIONS :
- Ne consulte pas, ne copie pas et ne t’inspire pas du code img2stitch (Hermes Workspace\Projets\img2stitch, dev/img2stitch, décompilations Wilcom/Hatch). Aucun code, aucune structure, aucun algorithme recopié, aucune dépendance issue de cet ancien labo.
- Les seuls fondements autorisés : le diagnostic §2 (règles produit documentées du wizard Express, à réécrire en Rust depuis ces règles), la veille du projet et le code Rust actuel.
- Pas de génération point-par-pixel sur grille raster. Pas de classification par boîte englobante pour le bitmap. Pas d’affectation du bitmap par assign_artwork (réservé au SVG, inchangé).

DÉCISIONS PO (06/12/2026) :
1. Image de référence complète par défaut : cerceau + aiguille + fil + fleur conservés, fond intérieur retiré. « Fleur seule » uniquement via fond/exclusions explicites.
2. **Suppression du fond activée par défaut** (comme l’assistant concurrent de référence) : case « Retirer la couleur de fond » cochée par défaut dans l’UI ; décochée = mode none. Le fond retiré est toujours indiqué dans la réponse (couleur détectée, portée, part de pixels retirés).
3. Le défaut de portée dépend du mode résolu : zones pleines → connectée aux bords ; trait/ligne → toutes les zones de la couleur de fond.

Objectif :
un PNG/JPEG produit un motif brodable par segmentation en zones colorées, contours vectoriels propres, classification par épaisseur locale le long des formes, génération satin/fill/run qui suit les formes réelles, sous-couche et compensation des presets, sequencing par passes, qualité T1-T11, export DST/PES existant — avec une garantie dure : la génération ne renvoie jamais un motif dont un segment hors jump dépasse la limite de point du profil machine choisi.

1. Moteur — crates/engine/src/bitmap.rs et assign_bitmap.rs
Conserver de v2 : décodage borné, quantification CIELAB déterministe, nettoyage des micro-zones, simplification Douglas-Peucker, API publique parse_bitmap existante (étendue ci-dessous).

a) Mode de digitalisation — nouveau paramètre digitize_mode : auto | zones | lines (défaut auto)
- Résolution auto déterministe après quantification : passer en mode lines si l’image est quasi monochrome (au moins 90 % des pixels opaques avec écart max-min de canaux ≤ 24/255) OU si les 2 premiers clusters CIELAB couvrent ≥ 95 % des pixels opaques. Sinon zones. Documenter le seuil exact dans le code.
- Le mode résolu est exposé dans le résultat (voir API).

b) Retrait du fond — comportement par défaut et options
- BitmapOptions gagne : digitize_mode, et conserve background_mode / background_color / background_tolerance / background_scope / exclude_colors existants.
- Défauts engine : background_mode = auto_borders ; background_scope = connected en mode zones, all en mode lines (résolu) ; tolérance par défaut 18 (inchangée).
- remove_background : en scope all, retirer tous les labels de la couleur de fond (référence auto = couleur moyenne du cluster dominant des pixels opaques de bord ; couleur explicite si fournie), pas seulement ceux reliés aux bords. En scope connected, comportement v2 inchangé.
- Résultat : BitmapArtwork enrichi d’un résumé de retrait (mode résolu, couleur hex retirée ou null, portée, part des pixels opaques retirés) ; avertissement si le retrait actif n’a rien retiré ; erreur en français si après retrait il ne reste aucune zone exploitable (comportement actuel à conserver).
- Garde-fou : si le fond retiré dépasse 95 % des pixels opaques, avertissement explicite « presque tout a été retiré : vérifiez la tolérance » dans les warnings (pas d’échec sec).

c) Classification locale (remplace la classification par composante entière)
- Pour chaque composante de label restant : distance transform (chamfer 2 passes documenté), épaisseur locale le long de la forme, allongement/angle par PCA.
- Mode lines : la composante est un réseau de traits — ne jamais la classer fill pour son emprise globale. Générer par squelette :
  - squelette par amincissement (Zhang-Suen ou équivalent documenté) de la composante, branches élaguées < 0,8 mm ;
  - le long du squelette, épaisseur locale = 2 × distance transform échantillonnée ;
  - tronçons ≤ 0,9 mm → run sur le squelette ;
  - tronçons > 0,9 mm → satin dont les rails sont les décalages du squelette de ±épaisseur_locale/2 (épaisseur lissée le long du chemin, bornée [0,8 ; satin_limit_mm]) passés à generate_satin comme rails appariés ;
  - si une zone pleine locale dépasse durablement satin_limit_mm (ex. patch plein d’oreille), la traiter en fill limité à cette sous-zone érodée de satin_limit_mm/2, avec le contour d’origine en outline si elle est en bordure — à défaut d’implémentation propre en v3, émettre un avertissement explicite et retomber sur le satin borné plutôt que sur un fill de toute la composante. Le comportement choisi est documenté et testé sur fixture.
- Mode zones : classification par tronçons plutôt que par composante entière quand la forme est mixte (bande fine + masse) : découper la composante le long du squelette en tronçons d’épaisseur homogène (fenêtres glissantes documentées) et appliquer les mêmes règles que le mode lines par tronçon ; les masses épaisses homogènes partent en fill avec trous soustraits et angle principal (existant v2 à conserver).
- Satin (tous modes) : rails issus de la forme réelle (décalage de squelette ou moitiés de contour appariées par arc avec contrôle de phase) — jamais les bords de la boîte englobante. Chaque segment satin généré doit rester ≤ largeur locale + 1,5 mm (invariant testé).

d) Fill — correction des transitions (Cause D6 du diagnostic)
- fill_polygon_with_holes : générer les intervalles par rangée en serpentin ; entre deux intervalles disjoints d’une même rangée, et entre rangées quand la transition dépasse 2 mm, insérer un point JUMP explicite (type jump, champ jump = distance) au lieu d’enchaîner les points fill. Aucun segment fill consécutif ne doit dépasser la longueur de point prescrite (+ tolérance d’arrondi 0,5 mm).
- Angle de remplissage = angle principal de la zone (existant v2 à conserver).

e) Ordre de piquage
- Par couleur, dans l’ordre d’apparition des passes : satin, puis fill, puis outline (run sur contour externe, 1 passe, zones remplies uniquement). Le sequencing NN+2-opt s’applique à l’intérieur de chaque passe-couleur, jamais entre passes ni entre couleurs (changement de couleur = arrêt, comportement actuel).
- Injection de jumps entre objets d’une même passe selon la règle existante (> 2 mm).

f) Invariant dur de génération (nouveau)
- Après assemblage du motif bitmap (avant retour API), vérifier : tout segment consécutif hors jump/trim a une longueur ≤ max_stitch_mm du profil machine choisi + 0,5 mm ; tout segment satin ≤ satin_limit_mm + compensation + 1,0 mm.
- Si l’invariant est violé : tentative de réparation par insertion de jumps/découpage uniquement aux endroits prévus ci-dessus ; si la violation persiste, la génération échoue en erreur française explicite (règle, nombre de segments fautifs, maximum mesuré) plutôt que de renvoyer un motif KO. Ne jamais tronquer silencieusement les règles qualité pour faire passer l’invariant.

2. API — crates/api/src/routes.rs, generate_handler
- Paramètres multipart raster supplémentaires : digitize_mode (auto|zones|lines, défaut auto), satin_limit_mm (3..12, défaut 5) — en plus des paramètres v2 existants (max_colors, target_width_mm, simplify_mm, background_*, exclude_colors), validés en 422 français.
- Réponse : ajouter un champ `background` optionnel au payload (mode résolu, couleur hex retirée ou null, portée, part retirée %) et `digitize_mode` résolu ; les champs existants (motif, quality, indicators, warnings, assignment, machine, fabric) sont inchangés. SVG : ces champs restent absents/null.
- Erreur d’invariant (1f) → 422 en français avec le détail ci-dessus, pas de motif partiel renvoyé.

3. Frontend — apps/web
- Case « Retirer la couleur de fond » **cochée par défaut** au-dessus des contrôles de fond existants : décochée → envoi background_mode=none et les contrôles fond sont désactivés (pas masqués) avec l’explication « le fond de l’image sera brodé comme des zones ».
- Type d’image : select Auto / Zones pleines / Trait (line art), défaut Auto ; en Auto, le mode résolu renvoyé par l’API s’affiche (« détecté : trait ») une fois la génération faite.
- Les contrôles raster existants (couleurs, largeur, simplification, tolérance, portée, exclusions) restent ; la portée par défaut suit le mode résolu côté API — l’UI ne force pas « all » en zones pleines.
- État typé dans state.ts : digitizeMode + backgroundEnabled (défaut true), bornes et parsing testés comme les réglages existants ; le champ couleurs exclues ne doit plus présenter d’exemple trompeur comme valeur (placeholder uniquement, vide = aucune exclusion).
- Après génération : pastille d’information reprenant le résumé de fond renvoyé par l’API (ex. « Fond retiré : #ffffff, toutes zones (38 % des pixels) ») à côté des alertes.

4. Tests (obligatoires)
Moteur, sur fixtures synthétiques construites en code :
- Trait épais courbé (barre en L épaisse de ~2,5 mm) : en mode lines comme en auto, aucun objet fill issu du réseau de trait hors patches pleins identifiés ; segments satin ≤ largeur locale + 1,5 mm à 95 % mesurés ; run uniquement sur squelette.
- Anneau fin : satin entre contour externe et trou, aucun point satin hors du contour dilaté de 0,5 mm ; pas de rails en boîte englobante (vérifier qu’aucun segment satin ne coupe les coins vides de la boîte).
- Donut épais : fill avec trou soustrait — aucun point fill dans le disque intérieur ; transitions entre intervalles de rangée en jumps explicites, aucun segment fill > longueur prescrite + 0,5 mm (mesurer tous les segments consécutifs non-jump).
- Fond : image fond uni + motif central → auto_borders + scope all retire le fond partout, y compris une zone « fond » entièrement entourée (pas seulement bordure-connectée) ; en scope connected, la zone entourée subsiste (comportement documenté et testé) ; exclude_colors retire le cluster visé dans les deux portées.
- Détection de mode : image quasi monochrome → lines résolu ; image colorée multi-zones → zones résolu ; digitize_mode explicite override la détection dans les deux sens.
- Entrées hostiles : corrompu/tronqué → Err français sans panic ; dimensions déraisonnables → refus par la validation testée sans allouer l’image géante.
- Non-régression : suites engine/API existantes vertes ; assign_artwork SVG strictement inchangé (ses tests actuels sans modification d’attentes) ; parité DST de la démo (739 points) inchangée.

Acceptation sur l’image du PO (renard trait noir/blanc fourni en session) :
- réglages par défaut (fond activé, auto, tolérance 18) : aucun objet blanc issu du fond (les blancs intérieurs sont du tissu, pas du fil) hors zones blanches que l’utilisateur aurait explicitement gardées ;
- les traits noirs sont rendus en satin/run suivant les coups de pinceau, aucun remplissage de la silhouette complète, aucun segment hors jump > 6 mm, sauts longs comptés et rapportés ;
- si le fichier de l’image n’est pas accessible dans ta session, construis la fixture synthétique équivalente la plus proche, joins les chiffres, et signale l’acceptation visuelle restante au PO au lieu d’inventer un résultat.

API :
- POST PNG/JPEG fixtures → 200, qualité = 11 règles, champ background présent et cohérent (couleur/portée/part) ;
- POST avec background_mode=none explicite → motif sans retrait de fond (les zones de fond présentes deviennent des objets, c’est le comportement demandé quand l’option est décochée) ;
- digitize_mode invalide / background_mode=color sans couleur → 422 français ;
- invariant violé sur une fixture volontairement cassée (si tu en construis une) → 422 explicite, pas de motif renvoyé.

Front et suites complètes :
- npm test + npm run build verts (nouveaux tests d’état : défaut fond activé, clamps digitize_mode, parsing exclusions, activation selon type).
- cargo test --workspace vert avec les nouveaux totaux.
- python -m pytest toujours vert (70 tests) : l’oracle Python n’est pas modifié.

Ne modifie pas sources/engine/ (Python), tests/ (Python), documentation/logiciels/, ni la documentation fonctionnelle/technique du projet. Mises à jour documentaires autorisées : README racine (section digitalisation bitmap v3 : case fond par défaut, mode trait/zones, limites), apps/web/README.md si les parcours changent, .gitignore seulement si un nouvel artefact l’exige. Aucun commit.

Hors périmètre — ne pas commencer :
- Mode photo mélangé type Sfumato, GIF/WebP/AVIF, PDF rasterisé, segmentation par IA, édition manuelle des contours segmentés, tout code/réutilisation issu d’img2stitch ou de décompilations Wilcom/Hatch, River de l’affectation SVG (assign_artwork inchangé).

Format de réponse finale, en français :
1. Fichiers créés ou modifiés.
2. Commandes exécutées et résultats chiffrés (cargo test avec nouveaux totaux, tests API, build front, pytest).
3. Tableau bitmap par fixture (traits, anneau, fond, donut, corrompu) : mode résolu, épaisseurs mesurées, types choisis, segments max hors jump, sauts, avertissements.
4. Résultat sur l’image du renard si testée : zones conservées/retirées, disposition des types de points, écart aux attendus d’acceptation ci-dessus.
5. Ce qui a été vérifié manuellement dans le navigateur, et ce qui reste à faire par le PO (je ne pilote pas sa souris) : cocher/décocher le fond, changer de portée, comparer avant/après sur le renard et sur l’icône fleur.
6. Limites connues et questions éventuelles pour le PO.

Arrête-toi après cette tranche et attends la validation du PO avant tout sprint suivant.

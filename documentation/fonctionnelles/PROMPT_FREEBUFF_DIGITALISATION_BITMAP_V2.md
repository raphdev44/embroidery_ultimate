> ⚠️ SUPERSEDED le 06/12/2026 par `PROMPT_FREEBUFF_DIGITALISATION_BITMAP_V3.md` (v3 : mode ligne dédié, invariants durs de génération, suppression du fond activée par défaut). Ne pas exécuter ce prompt.

Tu travailles dans C:\DEV\projet_broderie. Le backend Rust et le frontend web sont en place (MVP livré et vérifié). Cette tranche est la digitalisation bitmap v2 (backlog BL-502, exigence SF-03.1), qui remplace complètement l’approche v1 jugée médiocre par le PO (voir diagnostic).

Lis d’abord :
- documentation/techniques/DIAGNOSTIC_DIGITALISATION_BITMAP.md — diagnostic complet des défauts v1 et plan correctif v2, c’est la source de vérité de cette tranche
- documentation/techniques/DECISION_ARCHITECTURE_RUST_WEB.md
- documentation/fonctionnelles/SPECIFICATIONS_FONCTIONNELLES.md : M2 (SF-02.1), M3 (SF-03.1, SF-03.3), M6 (recettes tissus)
- documentation/fonctionnelles/BACKLOG.md : BL-502
- documentation/techniques/TECHNICAL_SPEC_DIGITIZATION_ENGINE.md : pipeline §1, types de point §2, sous-couche §3, compensation §4
- Le code actuel à réutiliser : crates/engine/src/bitmap.rs (segmentation v1 à faire évoluer), assign.rs (assign_artwork SVG — NE PAS le modifier), svg.rs (Shape/Subpath), polygon.rs, run.rs, satin.rs, fill.rs, underlay.rs, compose.rs (assemble), sequencing.rs, dst.rs, quality.rs, presets.rs ; crates/api/src/routes.rs (generate_handler, branche raster v1) ; apps/web/src/sections/GenerateSection.tsx, state.ts et ses tests.

INTERDICTIONS :
- Ne consulte pas, ne copie pas et ne t’inspire pas du code img2stitch (Hermes Workspace\Projets\img2stitch, dev/img2stitch, décompilations Wilcom/Hatch). Aucun code, aucune structure, aucun algorithme recopié de cet ancien labo.
- Les seules références produit autorisées sont la veille du projet (fiches Brother/Hatch/Embird) et les règles comportementales consignées dans le diagnostic §2 (wizard documenté : retrait de fond par couleur de bord, épaisseur par disque inscrit, ordre satin→fill→contours, sensibilité de surface), à réécrire proprement en Rust.
- Pas de génération point-par-pixel sur grille raster. Pas de classification par boîte englobante pour le bitmap (ni pour le satin, ni pour le run, ni pour le fill). Pas de nouveau pipeline parallèle : la sortie bitmap doit rejoindre l’existant (sequencing, qualité, exports).

DÉCISION PO (06/12/2026) sur l’image de référence (icône fleur dans un cerceau, aiguille et fil à droite, fond intérieur marbré) :
le rendu par défaut attendu est l’**icône complète propre** — cerceau, aiguille, fil et fleur conservés, fond intérieur retiré. La « fleur seule » reste possible via les exclusions de couleurs/fond, mais ce n’est pas le défaut.

Objectif :
un PNG ou un JPEG produit un motif brodable par segmentation en zones colorées, contours propres, classification par épaisseur locale, génération satin/fill/run le long des formes réelles, sous-couche et compensation des presets, sequencing par passes, qualité T1-T11, export DST/PES existant. L’utilisateur règle : nombre de couleurs, largeur cible, simplification, fond (mode + tolérance + portée), couleurs exclues, limite satin.

1. Moteur — évolution de crates/engine/src/bitmap.rs + nouveau module d’affectation bitmap
- Lissage avant quantification : filtre médian/majorité 3×3 sur l’image d’analyse réduite (plus grand côté ≤ 1200 px comme aujourd’hui), 1 passe documentée, pixels transparents préservés dans le masque.
- Quantification déterministe en CIELAB (conversion RGB→Lab D65 maison, median-cut dans l’espace Lab, étiquetage au plus proche voisin Lab) ; palette triée par population, couleur moyenne reconvertie en #rrggbb pour l’affichage.
- Retrait du fond, options explicites dans BitmapOptions :
  background_mode: none | auto_borders | color
  background_color: Option<[u8;3]> (requis si mode color)
  background_tolerance: f64 (distance Lab, défaut 18, bornes 0..60)
  background_scope: connected | all
  exclude_colors: Vec<[u8;3]> (labels retirés quelle que soit la portée)
  Comportement : auto_borders = couleur moyenne du cluster dominant des pixels opaques de bord ; sélection des labels dont la couleur est à distance Lab ≤ tolérance de la référence ; portée connected = seuls ces labels adjacents au bord de l’image via flood-fill 4-connectés sur la grille de labels ; portée all = tous les labels correspondants. Les labels retirés ne produisent aucun contour. Avertissement si le mode demandé ne retire rien.
- Composantes : pour chaque label restant, extraire les composantes connexes (4-connectivité documentée). Pour chaque composante, calculer sur la grille d’analyse :
  - distance transform approchée (chamfer 2 passes documenté) → épaisseur_mm = 2 × max(distance) × mm_par_pixel ;
  - aire en mm² ;
  - allongement et angle principal par moments/PCA de second ordre ;
  - contours : externes et trous (marching squares ou boundary tracing existant, à faire évoluer pour conserver les contre-contours associés à leur composante).
- Filtre de bruit par sensibilité : seuil d’aire en mm² passé en option (défaut documenté, ex. 1,0) ; les micro-composantes sous le seuil sont fusionnées dans le label voisin majoritaire quand c’est possible, sinon écartées avec comptage dans les warnings. Pas d’abandon silencieux.
- Simplification Douglas-Peucker dans l’unité mm comme aujourd’hui (tolérance simplify_mm).
- Sortie de parse_bitmap : inchangée dans son contrat (BitmapArtwork avec Shape/Subpath par contour externe, warnings), sauf que les contours produits sont ceux des composantes filtrées/fusionnées ci-dessus. Les trous ne sont plus seulement comptés : ils sont transmis à l’affectation (étape 2) via la structure de résultat — adapte BitmapArtwork en conséquence sans casser le SVG.

2. Affectation bitmap dédiée — nouveau module crates/engine/src/assign_bitmap.rs
N’appelle pas assign_artwork (classification par boîte réservée au vectoriel SVG, inchangée). Implémente, en réutilisant generate_satin / fill_polygon(_with_holes) / generate_run / underlay existants :
- Par composante, décider le type :
  - trait fin (épaisseur ≤ 0,9 mm) → run sur l’axe médian : calculer un squelette par amincissement (Zhang-Suen ou équivalent documenté) de la composante, élaguer les branches < 0,8 mm, générer le run le long du squelette (jamais le long du périmètre) ;
  - bande (épaisseur ≤ satin_limit_mm ET (allongement ≥ 1,2 OU épaisseur ≤ 2,2 mm)) → satin le long de la forme :
    - forme pleine allongée : rails = les deux moitiés du contour externe appariées par longueur d’arc, passées à generate_satin ;
    - anneau/bande à trou : rails = contour externe et plus grand contre-contour appariés par paramètre d’arc (orientation à valider par test anneau) ;
  - surface (sinon) → fill polygonal avec angle = angle principal de la composante, trous soustraits : étends polygon.rs avec une fonction fill_polygon_with_holes (scanline pair-impair, intervalles des trous soustraits), sans modifier le comportement de fill_polygon actuel utilisé par le SVG.
- satin_limit_mm est une option (défaut 5,0, bornes 3..12) exposée par l’API ; la classification complète et ses seuils sont documentés dans le code et le rapport.
- Ordre final par couleur : satin d’abord, puis fill, puis outline (run sur le contour externe simplifié, 1 passe, uniquement pour les composantes remplies). Le sequencing (NN + 2-opt existant) s’applique à l’intérieur de chaque passe-couleur, jamais entre passes : adapte ou enveloppe sequencing.rs en conséquence, sans changer son comportement pour le vectoriel/démo.
- Sous-couche et compensation : inchangées (celles des générateurs et du preset tissu). Ne pas ajouter de contours run systématiques sur les zones remplies hors la passe outline ci-dessus.
- Résultat : même forme que GeneratedArtwork (objects, assignment avec raisons en français mentionnant épaisseur/allongement mesurés, warnings, area_mm2 = somme des aires réelles des composantes remplies, pas des boîtes).

3. API — crates/api/src/routes.rs, generate_handler
- Branche raster : parse_bitmap (v2) → assign_bitmap (nouveau) → assemble en respectant l’ordre par passes ci-dessus → payload existant inchangé.
- Paramètres multipart optionnels pour les rasters : max_colors (2..16, défaut 8), target_width_mm (20..360, défaut 100), simplify_mm (0,1..1,5, défaut 0,4), satin_limit_mm (3..12, défaut 5), background_mode (none|auto_borders|color), background_color (#rrggbb, requis si color), background_tolerance (0..60, défaut 18), background_scope (connected|all, défaut connected), exclude_colors (plusieurs champs ou liste séparée par virgules de #rrggbb). Hors bornes ou couleur malformée → 422 en français.
- Garde upload existante/incorporée : artwork > 10 Mio → 422 avant décodage. PNG/JPEG corrompu ou tronqué → 422 en français, jamais de panic.
- SVG : chemin existant strictement inchangé (assign_artwork), ses tests doivent passer sans modification d’attentes.

4. Frontend — apps/web
- Génération activée pour PNG/JPEG comme pour SVG.
- Contrôles raster visibles seulement pour une image raster :
  - nombre de couleurs (2..16, défaut 8) ;
  - largeur cible mm (20..360, défaut 100) ;
  - simplification Faible/Moyenne/Forte → 0,2 / 0,4 / 0,8 mm ;
  - fond : select Aucun / Automatique (bords) / Couleur choisie ; si Couleur : sélecteur de couleur + tolérance (0..60, défaut 18) ;
  - portée du fond : Connectées aux bords / Toutes les zones ;
  - couleurs exclues : champ texte liste #rrggbb séparées par des virgules.
- État typé dans state.ts avec clamps testés (défauts, bornes, parsing de la liste d’exclusions, activation Générer selon type d’artwork).
- Supprime tout message « génération photo plus tard » devenu faux. Aucun pipeline côté front : tout passe par /api/generate.

5. Tests (obligatoires)
Moteur, sur fixtures synthétiques construites en code :
- Deux rectangles de couleurs différentes + zone transparente : 2 clusters, contours fermés, aires à ±20 %, objets fill non vides par couleur, aucun point hors emprise (+ tolérance de simplification).
- Anneau (donut) : le trou est soustrait — aucun point de fill dans le disque intérieur ; l’anneau fin est en satin suivant le contour (points satin à l’intérieur du contour dilaté de 0,5 mm, et pas de rails en boîte englobante : vérifier qu’aucun segment satin ne coupe les coins vides de la boîte).
- Pétale diagonal allongé : satin orienté sur l’axe principal (points dans le contour dilaté), fill d’une forme épaisse inclinée à l’angle principal ±10° (mesurer par covariance des points générés).
- Trait fin courbé : run sur squelette/axe, espacements ≤ 2 mm, et aucun point de run sur le périmètre extérieur de la forme.
- Fond : image avec fond uni en bordure + motif central → en auto_borders/connected, le fond ne produit aucun objet ; image avec fond intérieur d’une couleur distincte encerclée par un anneau → avec background_color explicite + scope all, le fond disparaît et l’anneau/le motif central subsistent ; exclude_colors retire bien le cluster visé.
- Dégradé 3 bandes avec max_colors=2 : au plus 2 couleurs. Corrompu/tronqué : Err en français, aucun panic. Dimensions déraisonnables : refus par la fonction de validation testée séparément.
- Non-régression : suites engine/API existantes vertes, parité DST de la démo (739 points) inchangée, assign_artwork SVG inchangé (ses tests actuels sans modification).

API :
- POST petit PNG fixture → 200, motif non vide, quality.results = 11 ;
- POST petit JPEG fixture → 200 ;
- PNG corrompu → 422 français ; max_colors=99 → 422 ; background_mode=color sans couleur → 422 ;
- target_width_mm hors cadre Pfaff → génération 200 avec T9 bloquante, puis export DST 422 (comportement existant verrouillé par test) ;
- SVG existant inchangé.

Front et suites complètes :
- npm test + npm run build verts dans apps/web (nouveaux tests d’état bitmap inclus).
- cargo test --workspace vert avec les nouveaux totaux.
- python -m pytest toujours vert (70 tests) : l’oracle Python n’est pas modifié.

Acceptation manuelle sur l’icône de référence du PO (fleur dans cerceau, fond intérieur marbré — si le fichier est accessible dans ta session, copie-le en fixture d’acceptation locale non commitée ou décris le test séparément) :
- avec fond auto (bords) : le fond extérieur transparent disparaît déjà ; le fond intérieur marbré peut subsister — c’est attendu et documenté, pas un échec caché ;
- avec background_color = couleur dominante du fond intérieur + portée all : aucun objet ne couvre le fond intérieur ; cerceau, aiguille, fil, pétales, centre et feuilles restent présents comme zones distinctes ; les pétales sont en satin suivant leur contour (pas de pavés rectangulaires), le centre jaune est distinct ; les sauts sont comptés et rapportés.
Signale dans ton rapport tout écart à ces attendus avec les chiffres, au lieu d’ajuster les seuils silencieusement.

Ne modifie pas sources/engine/ (Python), tests/ (Python), documentation/logiciels/, ni la documentation fonctionnelle/technique du projet. Mises à jour documentaires autorisées : README racine (section digitalisation bitmap v2 : paramètres fond/exclusions, limites trous traités mais mode photo mélangé Sfumato toujours hors périmètre), apps/web/README.md si les parcours changent, .gitignore seulement si un nouvel artefact l’exige. Aucun commit.

Hors périmètre — ne pas commencer :
- Mode photo mélangé type Sfumato, GIF/WebP/AVIF, PDF rasterisé, segmentation par IA, édition manuelle des contours, tout code/réutilisation issu d’img2stitch ou de décompilations Wilcom/Hatch.

Format de réponse finale, en français :
1. Fichiers créés ou modifiés.
2. Commandes exécutées et résultats chiffrés (cargo test avec nouveaux totaux, tests API, build front, pytest).
3. Tableau bitmap par fixture (rectangles, anneau, pétale diagonal, trait courbé, fond, corrompu) : épaisseurs/allongements mesurés, types choisis, points, sauts, avertissements.
4. Résultat sur l’icône de référence si testée : zones conservées/retirées, disposition des types de points, écart aux attendus du §Acceptation.
5. Ce qui a été vérifié manuellement dans le navigateur, et ce qui reste à faire par le PO (je ne pilote pas sa souris).
6. Limites connues et questions éventuelles pour le PO.

Arrête-toi après cette tranche et attends la validation du PO avant tout sprint suivant.

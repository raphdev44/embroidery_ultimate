> ⚠️ SUPERSEDED le 06/12/2026 par `PROMPT_FREEBUFF_DIGITALISATION_BITMAP_V2.md` (diagnostic bitmap : l’affectation par boîte englobante réutilisée ici est le maillon fautif pour le raster). Ne pas exécuter ce prompt.

Tu travailles dans C:\DEV\projet_broderie. Le backend Rust et le frontend web sont en place (MVP livré et vérifié). Cette tranche ajoute la digitalisation d’images bitmap (PNG, JPG) — backlog BL-502, exigence SF-03.1 de la spec fonctionnelle.

Lis d’abord :
- documentation/techniques/DECISION_ARCHITECTURE_RUST_WEB.md
- documentation/fonctionnelles/SPECIFICATIONS_FONCTIONNELLES.md : M2 (SF-02.1), M3 (SF-03.1, SF-03.3), M6 (recettes tissus)
- documentation/fonctionnelles/BACKLOG.md : BL-502 en §4
- Les fiches de veille concernées : documentation/logiciels/brother-pe-design11.md (PhotoStitch), hatch-embroidery.md (PhotoStitch), embird.md (Sfumato Stitch) — ce sont les références produit à suivre
- documentation/techniques/TECHNICAL_SPEC_DIGITIZATION_ENGINE.md : pipeline général §1, types de point §2
- Le code actuel à réutiliser tel quel : crates/engine/src/svg.rs (types Shape/Subpath), assign.rs (assign_artwork, Assignment), polygon.rs, run.rs, satin.rs, fill.rs, underlay.rs, compose.rs (assemble), sequencing.rs, dst.rs, quality.rs, presets.rs ; crates/api/src/routes.rs (generate_handler actuel qui refuse PNG/JPEG en 422)

INTERDICTION ABSOLUE :
- Ne consulte pas, ne copie pas et ne t’inspire pas du projet img2stitch (ni C:\Users\rapht\Documents\Hermes Workspace\Projets\img2stitch, ni tout dossier dev/img2stitch, ni aucune décompilation Wilcom/Hatch associée).
- Le nouveau moteur ne doit pas reproduire ses erreurs : pas de génération point-par-pixel sur grille raster, pas de contours en escalier d’écran comme géométrie finale, pas de pipeline parallèle contourner assign_artwork/sequencing/quality/export existants.
- Sources légitimes uniquement : la veille ci-dessus, la spec du projet et le code Rust actuel (l’oracle Python sources/engine/ reste la référence des algorithmes de points déjà portés).

Objectif :
un PNG ou un JPEG importé produit un motif brodable par segmentation en zones colorées transformées en contours vectoriels, puis par le pipeline existant du projet (affectation satin/fill/run selon l’épaisseur, sous-couche et compensation des presets, sequencing, qualité T1-T11, export DST/PES). L’utilisateur choisit : nombre maximal de couleurs, largeur cible en mm, et niveau de simplification.

1. Moteur — nouveau module crates/engine/src/bitmap.rs (+ export dans lib.rs)
- Décodage mémoire PNG et JPEG uniquement (crate image maintenue, features limitées à png/jpeg ; pas de GIF/WebP en v1).
- Gardes avant décodage complet quand c’est possible : dimensions sources bornées (ex. 8000 px par côté, 40 Mpx au total) → erreur en français, jamais de panic.
- Image d’analyse : conserver le ratio, limiter le plus grand côté à ~1200 px pour la segmentation ; correspondance pixels→mm déduite de target_width_mm (hauteur proportionnelle).
- Transparence : alpha < 128 = fond ignoré ; semi-transparent composé sur blanc, comportement documenté.
- Quantification déterministe par median-cut : palette de max_colors clusters (défaut 8, bornes 2..16), couleur représentative = moyenne du cluster, clusters triés par population décroissante, couleur rendue au format #rrggbb pour Assignment.color. Les pixels transparents n’entrent pas dans la palette.
- Segmentation : pour chaque cluster, masque binaire → contours extérieurs par marching squares ou boundary tracing (algorithme documenté dans le code) → simplification Douglas-Peucker avec tolérance simplify_mm (défaut 0,4 mm, bornes 0,1..1,5 mm).
- Bruit : contours d’aire inférieure à min_area_mm2 (paramètre documenté, défaut raisonnable) écartés et comptés dans les avertissements.
- Trous : v1 = contours externes seulement ; si des contre-contours existent, avertissement en français explicite « trous non soustraits en v1 » — jamais d’omission silencieuse.
- Sortie : Vec<Shape> du même type que svg.rs (tag « bitmap », subpaths fermés en mm, fill = Some(couleur du cluster), stroke = None), réutilisable sans adaptation par assign_artwork.
- API publique du module, dans le style de svg.rs (Result<_, String>, messages d’erreur en français, aucune panique sur entrée hostile) :
  pub struct BitmapOptions { max_colors: u32, target_width_mm: f64, simplify_mm: f64, min_area_mm2: f64 } avec valeurs par défaut et validation des bornes ;
  pub struct BitmapArtwork { shapes, warnings, width_mm, height_mm, source_kind }
  pub fn parse_bitmap(bytes: &[u8], options: &BitmapOptions) -> Result<BitmapArtwork, String>
- Ajoute la dépendance image à crates/engine/Cargo.toml (features png/jpeg seulement).

2. API — crates/api/src/routes.rs, generate_handler
- Remplacer le rejet actuel des PNG/JPEG : sniff PNG/JPEG → nouveau pipeline bitmap ; texte SVG → pipeline existant inchangé ; ni l’un ni l’autre → 422 en français existant.
- Accepter en multipart les paramètres optionnels max_colors, target_width_mm, simplify_mm (défauts 8 / 100 / 0,4), validés contre les bornes → 422 en français hors bornes.
- Garde upload dans le handler : artwork > 10 Mio → 422 en français avant décodage.
- Enchaîner exactement comme le SVG : parse_bitmap → assign_artwork(shapes, fabric) → assemble → payload existant (motif, qualité, indicateurs, warnings fusionnées). Aucun nouveau format de réponse.
- PNG/JPEG corrompu ou tronqué → 422 en français, jamais de panic ni de 500 sur entrée utilisateur.

3. Frontend — apps/web
- La génération devient active aussi pour PNG/JPEG (elle utilise déjà l’aperçu).
- Contrôles visibles seulement pour une image raster : nombre de couleurs (2..16, défaut 8), largeur cible mm (20..360, défaut 100), simplification Faible/Moyenne/Forte mappée sur 0,2 / 0,4 / 0,8 mm et documentée comme telle dans l’UI.
- Ces réglages vivent dans l’état typé existant (state.ts) avec bornes appliquées là aussi ; les tests front existants sont étendus (défauts, clamps, activation de Générer selon le type d’artwork).
- Supprime le message « la génération photo arrive plus tard » devenu faux ; les erreurs API restent affichées en français sans perdre l’artwork.
- Aucune édition de l’image source, aucun nouveau pipeline côté front : tout passe par /api/generate.

4. Tests (obligatoires)
Moteur (cargo test) :
- Image synthétique construite en code (deux rectangles de couleurs différentes + zone transparente) : 2 clusters attendus, contours fermés, aires à ±20 %, puis assign_artwork produit des objets fill non vides pour chaque couleur, points dans l’emprise attendue.
- Dégradé 3 bandes avec max_colors=2 : au plus 2 couleurs dans l’affectation.
- Donut/proprement dit forme avec un trou : avertissement « trous » présent.
- Entrées hostiles : bytes corrompus, PNG tronqué, dimensions déraisonnables → Err en français, aucun panic (tester la fonction de validation des dimensions séparément si le design le permet, sans allouer une image géante).
- Non-régression : les suites engine/API existantes restent vertes, y compris la parité DST octet-pour-octet de la démo (739 points).

API :
- POST d’un petit PNG fixture (généré par le test ou fixture binaire minuscule sous crates/api/tests/) → 200, motif non vide, quality.results = 11 règles.
- POST d’un petit JPEG fixture → 200.
- PNG corrompu → 422 avec message français non vide.
- max_colors=99 → 422 ; target_width_mm hors cadre de la Pfaff choisie → génération OK mais T9 bloquante présente, puis export DST refusé en 422 (comportement existant à verrouiller).
- SVG existant : les tests actuels de generate restent verts sans modification de leurs attentes.

Front et suites complètes :
- npm test + npm run build verts dans apps/web.
- cargo test --workspace vert.
- python -m pytest toujours vert (70 tests) : l’oracle Python n’est pas modifié.

Ne modifie pas sources/engine/ (Python), tests/ (Python), documentation/logiciels/, ni la documentation fonctionnelle/technique du projet. Mises à jour documentaires autorisées : README racine (section digitalisation bitmap : formats, paramètres, limites trous/pas de mode photo mélangé Sfumato en v1), apps/web/README.md si les parcours changent, .gitignore seulement si un nouvel artefact l’exige. Aucun commit.

Hors périmètre — ne pas commencer :
- Mode photo mélangé type Sfumato (rendu continu par longueurs de point), GIF/WebP/AVIF, PDF rasterisé, extraction de formes depuis une photo par IA, édition manuelle des contours segmentés, tout code/réutilisation issu d’img2stitch.

Format de réponse finale, en français :
1. Fichiers créés ou modifiés.
2. Commandes exécutées et résultats chiffrés (cargo test avec nouveaux totaux, tests API, build front, pytest).
3. Tableau bitmap : pour chaque fixture (rectangles, dégradé, donut, corrompu) → couleurs demandées/obtenues, contours, points générés, avertissements.
4. Ce qui a été vérifié manuellement dans le navigateur, et ce qui reste à faire par le PO (je ne pilote pas sa souris) : importer un PNG et un JPG, changer nombre de couleurs/largeur, générer, corriger, exporter.
5. Limites connues (trous non soustraits v1, simplified contours, palette median-cut, formats refusés) et questions éventuelles pour le PO.

Arrête-toi après cette tranche et attends la validation du PO avant tout sprint suivant.

# projet_broderie

Atelier de broderie local pour Pfaff Creative Expression 750 : digitalisation SVG,
édition, composition, contrôle qualité, simulation et export DST (PES expérimental).

## Arborescence

```text
projet_broderie/
├── crates/
│   ├── engine/       moteur Rust pur (géométrie, remplissage, évaluation, exports)
│   └── api/          service Axum (API JSON + front compilé)
├── apps/web/         interface React/Vite, canvas first
├── src-tauri/        enveloppe desktop Tauri (API embarquée)
├── documentation/    specs fonctionnelles, techniques, croisées, logiciels
├── sources/engine/   oracle Python de parité (figé, ne pas modifier)
├── tests/            oracle Python T1–T11 (figé, ne pas modifier)
├── scripts/          lancement desktop et utilitaires
└── README.md
```

## Démarrage rapide

```bash
# Tests du workspace Rust (moteur + API)
cargo test --workspace

# Frontend
npm --prefix apps/web install
npm --prefix apps/web test
npm --prefix apps/web run build

# API locale + front en développement (deux terminaux)
cargo run -p broderie-api
npm --prefix apps/web run dev

# Application desktop
npm install
npm run desktop:dev
```

Pour lancer directement le build desktop, voir « Lancer en local » plus bas. Le
raccourci `Atelier de broderie.lnk` à la racine ouvre l'exécutable release.

## Oracle Python de parité

Le moteur historique Python (`sources/engine/`) et son testeur (`tests/`) restent
la référence de parité du moteur Rust. Ils sont **figés** : ne pas les modifier
pour faire passer un test Rust.

```powershell
# Oracle Python
python -m pytest

# Rapport console d'un motif
python -m tests.moteur --motif motif.json

# Dashboard HTML autonome + JSON + SVG pour la CI
python -m tests.moteur --motif motif.json --format all --output rapports/ --fail-under 85
```

Le rapport contient les métriques du motif (points, couleurs, sauts, coupes, temps,
fil, densités), un **aperçu visuel du motif**, quatre scores expliqués (conformité,
fiabilité, qualité, efficacité), un verdict machine et un dashboard visuel. Voir
`documentation/PROJET_BRODERIE.md` (section 8) pour le détail des scores, des seuils
Pfaff et de l'usage en intégration continue.

## Démarrage MVP

Atelier de broderie local : **digitaliser** un artwork SVG → choisir machine et
tissu → générer un motif → **éditer** le motif (translation, rotation, miroir,
échelle, suppression de couleur) → **composer** plusieurs éléments (formes,
lettrage vectoriel intégré, motifs déjà brodés) → **contrôler** les onze règles
qualité en français → **simuler** et **exporter** un DST vérifié (ou un PES
expérimental avec table de couleurs, non validé machine) avec sa fiche de
production.

Architecture : workspace Cargo (`crates/engine` moteur pur, `crates/api` service
Axum) + frontend React/Vite (`apps/web`). Aucune donnée métier n'est codée en
dur côté front : presets, indicateurs, alertes et points viennent de l'API.

### Prérequis

- **Rust stable** (cible MSVC) : `rustup default stable-x86_64-pc-windows-msvc`
  avec les Visual Studio Build Tools (charge de travail C++).
- **Node.js 20+** avec npm (le lockfile `apps/web/package-lock.json` épingle les
  versions).
- **WebView2** (fourni avec Windows 11 et Edge à jour) et les Visual Studio
  Build Tools pour l'application desktop Tauri.
- **Python 3.11+** uniquement pour l'oracle de parité (`sources/engine/`, `tests/`),
  qui ne doit pas être modifié.

### Build

```bash
# depuis la racine du dépôt
cargo build --release -p broderie-api        # binaire : target/release/broderie-api.exe
npm --prefix apps/web install                # dépendances front (lockfile)
npm --prefix apps/web run build              # front compilé dans apps/web/dist

# application desktop Tauri (front + API embarqués)
npm install                                  # CLI Tauri (lockfile racine)
npm run desktop:build:exe                    # exe seul : src-tauri/target/release/broderie-desktop.exe
npm run desktop:build                        # exe + installateurs MSI/NSIS dans src-tauri/target/release/bundle/
```

Sorties du build desktop :

- exécutable autonome : `src-tauri/target/release/broderie-desktop.exe` ;
- installateurs (après `npm run desktop:build`) : `src-tauri/target/release/bundle/nsis/` et `src-tauri/target/release/bundle/msi/` ;
- version de développement : `src-tauri/target/debug/broderie-desktop.exe`.

Le raccourci **`Atelier de broderie.lnk`** à la racine du dépôt lance
l'exécutable release. Windows refuse un lien symbolique sans élévation ; ce
raccourci `.lnk` pointe vers le même binaire et se comporte comme un double-clic
sur celui-ci.

Tauri démarre l'API Axum dans le processus desktop sur un port loopback
éphémère et sert le front compilé embarqué sur ce même port : l'interface et
`/api` restent de même origine, sans serveur séparé ni port fixe à réserver.
La configuration est dans `src-tauri/tauri.conf.json` ; la CSP Tauri reste
volontairement permissive (`null`) pour cette v0.1 locale et devra être durcie
avant une distribution publique. `npm run desktop:dev`
compile et ouvre la fenêtre pendant le développement. Pour modifier l'UI avec
le rechargement à chaud de Vite, continuez à utiliser `cargo run -p
broderie-api` + `npm --prefix apps/web run dev`.

### Tests

```bash
cargo test --workspace                       # parité, DST octet-pour-octet, PES, studio, API (92 tests)
npm --prefix apps/web test                   # état du front (vitest)
python -m pytest                             # oracle Python : 70 tests attendus, verts
```

### Lancer en local

```bash
# fenêtre desktop autonome (ou double-clic sur « Atelier de broderie.lnk »)
./src-tauri/target/release/broderie-desktop.exe

# ou serveur web local
./target/release/broderie-api.exe             # http://127.0.0.1:8080

# autre port (Git Bash / macOS / Linux)
PORT=8081 ./target/release/broderie-api.exe
# autre port (PowerShell)
# $env:PORT=8081; .\target\release\broderie-api.exe
```

Le binaire sert l'API (`/api/health`, `/api/presets`, `/api/demo-motif`,
`/api/generate`, `/api/correct`, `/api/optimize`, `/api/compose`, `/api/edit`,
`/api/export/dst`, `/api/export/pes`) **et** le frontend compilé. Les corps de
requête JSON ou multipart sont plafonnés à **64 Mio** ; au-delà, l'API répond
`413` avec un message français.
`POST /api/compose` assemble des formes (rectangle, ellipse, étoile, cadre,
ligne), du lettrage vectoriel et des motifs déjà brodés, chacun avec son
placement (centre, échelle, rotation, miroirs) et sa couleur ; les objets sont
regroupés par couleur et ordonnancés par le moteur commun. `POST /api/edit`
applique une opération à un motif existant (`translate`, `rotate`, `scale`,
`mirror`, `delete_color`) et renvoie le motif réévalué. `POST /api/optimize` applique une passe d'optimisation du
parcours machine (fusion des points colinéaires dans la limite de longueur de
point et du seuil T5 de 2 mm, sauts nuls et coupes inutiles supprimés, objets
d'une même couleur réordonnés par plus proche voisin) et renvoie le motif optimisé avec ses
chiffres avant/après. Le PES produit est un PES **minimal** (bloc PEC directement
après l'en-tête) : il est validé par le décodeur PES du projet, pas encore sur
une Brother réelle. Chaque profil machine expose `export_formats` (formats
réellement proposés) en plus de `formats` (formats lus par la machine).
Si le front n'est pas compilé, le serveur démarre quand même et affiche un
message ; `WEB_DIR` permet d'indiquer un autre répertoire.

Documentation du front (parcours, API, limites) : `apps/web/README.md`.

> Documentation classée le 05/12/2026 dans `documentation/` (logiciels, briefs, spec moteur, Pfaff).

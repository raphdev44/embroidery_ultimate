# Décision — Architecture Rust + web (redémarrage)

> **Date :** 05/12/2026 · **Décideur :** Raph (PO) · **Statut :** actée.
> Remplace `DECISION_STACK_LAZARUS.md` (conservée comme historique).

## Constat

Les jalons Lazarus J1-J3 ont été **vérifiés techniquement** (builds OK,
harnais Pascal 95/95, DST octet-pour-octet avec l’oracle Python), mais les
sprints ne sont **pas concluants** au ressenti du PO : les outils de vibe
coding utilisés (Freebuff, OpenCode) maîtrisent mal l’écosystème Lazarus /
Free Pascal (rareté des exemples, build GUI et composants peu outillés pour
un agent), ce qui rend chaque itération UI coûteuse et fragile.

## Décision

**Redémarrage de l’architecture : backend en Rust, frontend web.**
On ne poursuit ni l’application Lazarus, ni le portage Pascal du moteur ;
les prompts Sprint 2 / Sprint 3 « Lazarus » déjà émis sont **superseded**
et ne doivent pas être exécutés.

## Ce qui est conservé (le capital du restart)

- `documentation/fonctionnelles/SPECIFICATIONS_FONCTIONNELLES.md` — inchangée
  dans son fond fonctionnel (la stack n’y est qu’un rappel §9, mis à jour).
- `documentation/fonctionnelles/BACKLOG.md` et `USER_STORIES_LOT1.md` —
  priorisation et stories conservées comme référence fonctionnelle ; le
  découpage en sprints sera replanifié sur la nouvelle stack.
- **L’oracle Python** (`sources/engine/`, `tests/moteur/`, `tests/unit/`) —
  référence de parité pour le moteur Rust (comptes de points, DST octet
  pour octet), suite actuelle : 70 tests pytest verts.
- Le code Lazarus/Pascal (`sources/engine_pascal/`, `sources/ui/`) a été
  **supprimé sur demande du PO le 05/12/2026** (« supprime tout le code
  lazarus »), alors qu’il n’avait jamais été commité : il n’est donc plus
  récupérable depuis le dépôt. Restent comme références de parité : l’oracle
  Python (70 tests) et les comptes consignés au journal/stories (démo 739
  points, DST octet-pour-octet).

## Architecture cible

- **`crates/engine` (Rust pur, sans UI)** : modèle, géométrie, compensation,
  satin, fill (rectangle puis polygonal), run, sous-couche, sequencing,
  export DST, règles qualité T1-T11, presets machines/tissus.
  Tests de parité « golden » contre l’oracle Python (comptes, puis DST
  octet pour octet sur les fixtures).
- **`crates/api` (service HTTP, Axum par défaut)** : API JSON + upload
  d’artwork, sert aussi le frontend statique en **mode local** — un seul
  binaire Rust embarquant les assets web, l’utilisateur ouvre le navigateur
  sur localhost. Pas de compte, pas de cloud obligatoire (inchangé).
- **`apps/web` (frontend web)** : SPA TypeScript. Recommandation par défaut :
  React + Vite (outillage que les agents de code maîtrisent le mieux,
  rendu SVG/canvas, appels API typés). Alternative full-Rust (Leptos/Yew)
  écartée sauf demande contraire du PO — ce serait retomber dans le travers
  constaté avec Lazarus (outillage agent rare sur la couche UI).
- **Shell desktop (Tauri) :** non décidé à ce stade ; réévalué après le
  premier parcours web fonctionnel. Le mode local HTTP ci-dessus suffit au MVP.

Esquisse du contrat API v1 :

- `GET /api/health`
- `GET /api/presets` (machines, tissus)
- `GET /api/demo-motif` (le motif de démonstration, 739 points attendus)
- `POST /api/generate` (artwork SVG/PNG + presets → motif sérialisé + alertes qualité)
- `POST /api/export/dst` (motif → fichier DST en téléchargement)

## Reprise planifiée

- **Sprint R1 (socle)** : workspace Rust qui build ; `engine` avec modèle,
  géométrie, compensation, satin, fill rectangle, sous-couche, sequencing,
  DST — parité chiffrée et DST octet-pour-octet contre l’oracle sur les
  fixtures existantes ; API health + demo-motif + export DST ;
  frontend qui affiche un artwork importé et le motif de démo (739 points)
  avec export téléchargeable. Démo testable de bout en bout navigateur.
- Ensuite : replanifier l’existant sur la nouvelle stack — presets +
  génération SVG + assistant qualité (ex-Sprint 2), puis interface
  définitive et parcours utilisateurs (ex-Sprint 3), puis packaging MVP.

## Risques suivis

- **Double écosystème TypeScript/Rust** : mitigé par un contrat API unique
  (JSON) et des types alignés dès le Sprint R1.
- **Serveur local** : port libre, messages d’erreur en français si le port
  est pris ; l’utilisateur ne doit jamais avoir à configurer quoi que ce soit.
- **Coût du re-portage** : borné par l’oracle Python existant (70 tests) et
  les cas dorés consignés au journal (comptes Pascal J2/J3 : démo 739 points,
  DST octet-pour-octet) — le code Pascal lui-même a été supprimé.

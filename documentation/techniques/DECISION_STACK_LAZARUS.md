# Décision — Stack technique : Lazarus

> **⚠️ Superseded le 05/12/2026** par `DECISION_ARCHITECTURE_RUST_WEB.md` (redémarrage Rust + front web, décision PO). Ce document reste l’historique de la tentative Lazarus (J1-J3 vérifiés techniquement, abandonnée pour l’ergonomie d’outillage).

> **Date :** 05/12/2026 · **Décideur :** Raph · **Statut :** actée, remplace la
> recommandation provisoire Qt/Tauri du brief V2 (§8, non confirmée).

## Contexte vérifié (05/12/2026)

- Installation présente sur le poste de Raph : `C:\lazarus` (`lazarus.exe` présent).
- Compilateur Free Pascal vérifié en ligne de commande : `fpc -iV` → **3.2.2**
  (`C:\lazarus\fpc\3.2.2\bin\x86_64-win64\fpc.exe`).
- Objectif : application desktop multiplateforme (Windows, macOS, Linux) via
  la bibliothèque LCL de Lazarus, recompilée par OS.

## Décision

**L’application est développée en Lazarus (Free Pascal / LCL).**
Le projet Lazarus (`.lpi`/sources) sera versionné dans ce dépôt, dans
`sources/ui/` conformément à l’arborescence du `README.md` racine.

## Conséquences pour le MVP

1. **Interface entièrement en Lazarus** : fenêtres, import/affichage de
   l’artwork, rendu des points, presets machine/tissu, affichage de
   l’assistant qualité, simulation v1, dialogue d’export.
2. **Le moteur est porté en Free Pascal dès le lot 1** (décision PO du
   05/12/2026, lors du raffinage — elle remplace la CLI Python envisagée le
   même jour). Le moteur Python du lot 1, déjà écrit et couvert par 28 tests
   verts, sert d’**oracle de parité** pendant le portage (modèle, géométrie,
   satin, fill, sous-couche, compensation, ordonnancement, export DST),
   puis est figé comme référence. L’application et le moteur forment un
   seul binaire Lazarus : plus d’interpréteur Python à distribuer.
3. **Build** : via l’IDE Lazarus et, pour le développement délégué,
   `lazbuild` en ligne de commande (présence et version à confirmer au Sprint 1).

## Réévaluation post-MVP

Le portage Pascal étant acté dès le lot 1 (décision PO du 05/12/2026), il n’y a
plus de réévaluation de principe à faire après le MVP : seule la parité
Pascal/Python sera revue (tableau de parité des stories du lot 1, US-L1-10).
Le moteur Python reste dans le dépôt comme oracle figé jusqu’à parité
démontrée, puis comme référence historique.

## Risques suivis

- Rendu LCL natif différent selon l’OS : Windows d’abord, builds macOS/Linux
  vérifiés ensuite (Sprint 4 : packaging).
- Parité Pascal/Python : les 28 tests Python servent d’oracle pendant le
  portage ; tout écart doit être expliqué et consigné (tolérances dans
  US-L1-10), jamais maquillé en « équivalent » sans preuve.

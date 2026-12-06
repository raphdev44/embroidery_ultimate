# Production brief — Nouveau logiciel de broderie (V2)

> Document de travail — Raph & Michel (Michmich)
>
> **Version 2 — Choix stratégiques validés:**
> - Cible : artisans costumiers et créateurs d'accessoires
> - Modèle économique : open source
> - Plateforme : multiplateforme (Windows, Mac, Linux, éventuellement mobile)
>
> État : phase de collecte d'information (pas encore de code).

---

## 1. Vision et positionnement

| Domaine | Définition |
|---|---|
| **Produit** | Logiciel de broderie (numérisation, création, personnalisation, export) — **open-source**, multiplateforme |
| **Public cible** | **Artisans costumiers** (cosplay, théâtre, LARP, mode) et **créateurs d'accessoires** (ceintures, chapeaux, bijoux, accessoires personnalisés) |
| **Positionnement** | Outil de création pour l'œuvre couture, pas une machine à drooler |
| **Invraisemblance à viser** | Donner aux artisans le même contrôle de qualité qu'un atelier industriel, à prix proche du coût de la formation. |

### Pourquoi ce segment ?
- Les costumiers travaillent **en couches**, avec **des transparences**, **des ajustements de forme** (notions, tailles multiples), et des **umatismes** (personnages, props, traditions).
- C'est un segment **à dominante communautaire** (Discord, forums, partage de designs), idéal pour un produit open-source.
- Les artisans costumiers ont souvent un **budget limité** : l'open-source est un atout marketing réel.
- Ce n'est pas un gros du marché : c'est une **population de pionniers** — c'est là qu'on commence.

### Contraintes du segment (à designer)
| Contrainte | Conséquence sur le produit |
|---|---|
| Ressources limitées | Prise en main < 1h, pas besoin de formation |
| Tissus de couture (stretch, moiré, fines) | Gestion de la tension, de la densité, des tours de fil |
| Forme du corps / découpe | Possibilité de prévisualiser la pièce en 3D (éventuel avec une intégration externe) |
| Accessoires (chapeaux, ceintures, bijoux) | Modèles différents : perle sympa, pièces ménagères, formes libres |
| Communauté Discord | Partage de designs, tutos vidéos, modèles en commun, événements |

---

## 2. Tableau de bord des concurrents (adjusté)

| Logiciel | Force | Faiblesse pour ce segment | Levier du nôtre |
|---|---|---|---|
| **Wilcom / Hatch** | Contrôle point, qualité | Prix, verrou, courbe d'apprentissage | Qualité + prix, plus autonome |
| **Brother PE-Design** | Écosystème, PhotoStitch | Vérouillé, maison uniquement | Multi-machines (indépendant) |
| **Embird** | Modules, 70+ formats | Interface datée | Modernité, interface adaptée au costumier |
| **Ink/Stitch** | Gratuit, open-source | Court, communauté faible | Communauté, tutoriels, modèles |
| **mySewnet** | Cloud, abonnement | Portabilité | Selon le modèle (cf. §4) |
| **Tajima / Floriani** | Industriel | Prix, public industriel | Nirvana |

> **Attention** : dans ce segment, on ne va pas se battre avec Wilcom en terme de "production". On va monter avec une **expérience de création claire, avec une communauté forte**, et faire de la qualité une marque.

---

## 3. Cahier des charges fonctionnel — version "costumier"

### 3.1 Fonctionnalités prioritaires (★ = très important)

| Fonctionnalité | Priorité | Commentaire |
|---|---|---|
| **Création manuelle** (satin, fill, run, zigzag) | ★★★★★ | Le noyau |
| **Numérisation automatique** (bitmap → broderie) | ★★★★★ | Idéal pour l'usage photoréel |
| **Gestion des couches** | ★★★★ | Costumiers travaillent en couches (personnage, étoffe, accessoire) |
| **Support des transparences** | ★★★★ | Vêtements, accessoires, lights, etc. |
| **Lettre et monogrammes** | ★★★★ | Souvent sur le dos, pour les accessoires |
| **Mise en page des pièces** | ★★★★ | Passepartout, quadrille, couverture de la pièce |
| **Export multi-machines** | ★★★★ | PES, DST, JEF, EXP — sans lockin |
| **Import d'images** | ★★★★ | Le point de départ de la numérisation |
| **Bibliothèque** (polices, designs) | ★★★ | Communauté |
| **Simulation** | ★★★★ | Voir l'exécution avant de coudre |
| **Gestion des couleurs** | ★★★ | Compléter |
| **Stabilisation / réglages tissus** | ★★★ | Pour les tissus de couture spécifiques |
| **Connectivité USB/Wi-Fi** | ★★★ | Échanges |
| **Tutoriels / Learning Center** | ★★★ | Troisième ce qui gratuit |
| **Export pour petits geste** | ★★ | Baudrier, identité, badges — gagner du temps sur les répétitions |

### 3.2 Spécificités du coût en design
- **Cartographie de la peau / prise en charge 3D** : avec quel outil (Blender, Sassypose) et quand ?
  - Option A : pas de 3D, juste des previsualisations sous forme de placements.
  - Option B : lien de compatibilité avec des outils 3D existants (dynéo, locale)
- **Mise à l'échelle** : pour les vêtements, les motifs doivent avoir des **valeurs** adaptées à la taille du vêtement.
- **Exposition au soleil** : la couleur qu'il faut pour le vêtement, pas la broderie du tissu.
- **Gérer les épaisseurs** : la différence entre la cara et la back de la pièce.

---

## 4. Modèle économique — open source

> ⚠️ **Le défi** : un logiciel ouvert, c'est gratuitement sous la forme des bénéfices. Il faut un vrai plan similaire à la communauté.

### 4.1 Options (du moins intuitif au plus riche)
| Choix | Description | Avantage | Inconvénient |
|---|---|---|---|
| **Open core** | Base gratuite, options payantes séparées | Fiabilise, pérennise | Peut challenger l'open source |
| **Services / entretien** | Support, formation, personnalisation, intégration | Revenu durable, participatif | Nécessite un marketing du service |
| **Templates / bibliothèque** | Designs, polices, motifs payants (événementiel) | Revenu à fort potentiel | Nécessite une communauté active |
| **Dons** (Ko-fi, GitHub Sponsor) | Contribution volontaire | Simple, direct | Indéterminé |
| **Fonds de subvention** | Gouvernements, associations | Reconnaissance, mais aléatoire | Rapport d'investissement incertain |

### 4.2 Recommandation
**Open source + template gratuit + services (formation/support/personnalisation) + dons.** C'est l'angle le plus viable avec un public de costumiers : gratuit pour commencer, évolutif, et les artisans sont généralement volontaires pour une autre chose s'ils estiment que la communauté leur fait un grand bien.

> Ce n'est pas un modèle "commercial" au sens économique classique. C'est un modèle **communautaire** — et c'est cohérent avec le public cible (Costumiers, artisans, LARP, GN).

---

## 5. Spécifications techniques multiplateforme

### 5.1 Architecture suggérée (compatibilité)
| Composant | Technologie recommandée | Pourquoi |
|---|---|---|
| **Moteur graphique** | C++ ou Rust (node.js ou C++) | Rapide, cross-plat, gère les mathématiques de points |
| **Interface** | Qt (C++) ou Tauri (Web) | Qt très stable cross-plateforme ; Tauri léger sur web |
| **Traitement image** | OpenCV, stb, ou librairies natives | Pixel manipulation, color management |
| **Formats** | Exporter et importer naturellement (PNG, SVG, JPEG, BMP, plus graphique) | Multi-machines, multi-machines |
| **Déploiement** | Installateur natif (NSIS, pkg, snap/plain) | Expérience utilisateur |
| **Stockage des fichiers** | Fichiers locaux (.exp, .dst, .pes, etc.) + dépôt | Transparence, éviter le cloud obligatoire |

### 5.2 Multiplateforme (Windows, Mac, Linux)
- **Windows** : support natif
- **Mac** : x64 + arm64 (Apple Silicon)
- **Linux** : Debian/Ubuntu, snap, arch (réunion facile)
- **Tests** : une machine réelle par OS lors du développement (pas de sim)

### 5.3 Moteur de broderie (core features)
| Composant | Description |
|---|---|
| **Génération de points** | Satin, fill, run, zigzag, chaine, appliqué, bouton |
| **Paramètres** | Densité, sous-couches, compensation de tirage, angle, direction de points |
| **Vérification des défaillances** | Détection de risques courants |
| **Simulation** | Prévisualisation de l'exécution |
| **Gestion des fichiers** | Import/export multi-machines |

---

## 6. Données à collecter

| Donnée | Pourquoi | Comment |
|---|---|---|
| Standards d'entrée/sortie | Compatibilité | Documentation manufacturière, communautés |
| Conditions de tissu | Réglages | Essais, rapports d'expérience |
| Prix du marché | Facturation | Comparaison, devis |
| Comment utilisent-ils ? | UX | Observateurs, entretiens |
| Besoins spécifiques du costumier | Segment | Enquête ciblée (10-20 profils) |
| Évolutions dans le domaine | Concurrence | Veille, conférences |

---

## 7. Itinéraire d'essai

| Phase | Objectif | Livrable |
|---|---|---|
| **0 — Recherche** (mois 1-2) | Collecter les spécifications | Doc ci-dessus |
| **1 — Prototype** (mois 3-6) | Version alpha : numérisation manuelle + export multi-machines | Prototype fonctionnel, documenté |
| **2 — Early adopter** (mois 6-12) | Essai auprès de artisans costumiers | Feedback, amélioration, tests firmés |
| **3 — Version publique** (mois 12-18) | Sortie avec support communautaire | Logiciel open-source, communauté |

---

## 8. Décisions d'architecture à confirmer

| Choix | Avantage | Inconvénient |
|---|---|---|
| **C++/Rust** (moteur) | Performance, cross-plat | Apprentissage, potentiel |
| **JavaScript/TypeScript** | Plus de facilite, arsenal web | Vitesse, dépendance |
| **Qt** (interface) | Stable, multi-plat | Allemagne |
| **Tauri** (interface web) | Léger, web-tooling | Dépendance au navigateur |
| **Cloud** | Facilité | Dépendance, confidentialité |

> **Recommandation provisoire** : moteur en **C++/Rust** pour la performance, interface **Qt** pour la robustesse, et un dépôt de fichiers ouverts (git) pour la transparence.

---

## 9. Prochaines étapes (à confirmer)

1. **Public cible** : artisan costumier de losange, type théâtre/LARP, mode, accessoires — reste comme décidé, mais confirme la profil.
2. **Budget / autonomie** : survie pour l'artistique, température pour le code.
3. **Modèle économique** : opensource + services/dons/templates.
4. **Échéance** : quand veut-on une version alpha ?
5. **Outils** : Windows/Mac/Linux cible (la majorité ?), éventuellement mobile ?

> Raph, veux-tu que je transforme ces questions en un **formulaire court** (5 réponses) pour ton prochain tour de table, ou tu préfères t'orienter sur d'autres projets ? Les 5 à trancher pour poursuivre la collecte.

---

*Document mis à jour le 2026-01-02, Paris, UTC+01:00.*

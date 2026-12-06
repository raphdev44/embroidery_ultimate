# Production brief — Nouveau logiciel de broderie

> Document de travail — Raph & Michel (Michmich)
> Contexte : l'objectif est de créer un nouveau logiciel de broderie qui poussera les gros du marché à long terme.
> Deuxième volet de la mission : rassembler les informations techniques et fonctionnelles pour bâtir le cahier des charges.
> État : phase de collecte d'information (pas encore de code).

---

## 1. Vision et positionnement du produit

| Domaine | Définition |
|---|---|
| **Produit** | Logiciel de broderie (numérisation, création, personnalisation, export) |
| **Public cible** | - Domicile (bugs, vêtements, hobbies)<br>- Micro-entreprises / ateliers de 1-3 personnes<br>- Boutiques de personnalisation (badges, élections, accessoires) |
| **Différence annoncée** | "Détroner les gros du marché" — c'est ambitieux. Pour commencer, il faut d'abord un **meilleur rapport** sur un pico du marché. |
| **Invraisemblance à viser** | - Prix / capacité dans les bas de gamme, mais avec la qualité de production |
| **Domaine de compétence** | Monnaie numérique, personnalisation, embossage |

### Positions de marché disponibles (où monter)
- **Ink/Stitch** (gratuit) — pionnier du libre, mais technique et peu de support.
- **Hatch / Wilcom** — qualité, prix élevé.
- **Brother PE-Design / Pfaff** — verrouillé sur la marque.
- **Tajima / Floriani** — industrial, prix accessibles.

⚠️ *Proposition :* ne pas viser "détroner" tout d'un coup. Commencer par un **segment** (domicile actif / boutique de personnalisation) où le rapport qualité/prix est le cauchemar, et faire de la référence dans ce segment.

---

## 2. Tableau de bord des concurrents (pour l'angle "détourner")

| Logiciel | Force | Faiblesse | Ce qu'il faut appuyer avec le nôtre |
|---|---|---|---|
| **Wilcom** (Studio/Hatch) | Moteur pro, contrôle point fin | Prix élevé, courbe d'apprentissage, verrouillard | Enclose partout, mais au prix abordable |
| **Hatch** | Interface douce, montée en charge, mode auto | Qualité manuelle < Wilcom, production grosse série limitée | Plus de qualité manuelle + mode "auto" assisté |
| **Brother PE-Design** | Écosystème Brother, PhotoStitch | Vérouillé, qualité manuelle limitée | Format multi-machine (pas que Brother) |
| **Embird** | Modules, 70+ formats | Interface datée, documentation faible | Moteur léger et efficace |
| **Pfaff / BERNINA** | Écosystème, WiFi, caméra (Pfaff 750) | Verrou, matos cible, expressivité | Le logiciel doit fonctionner **en dehors** de l'écosystème |
| **Tajima / Floriani** | Production industrielle | Prix sur devis, objectif industrielle | Vente de gros (1-500 pièces) |
| **Ink/Stitch** | 100% gratuit, open-source | Court d'apprentissage, communauté faible | Donnée faite, aucun support |
| **mySewnet** | Cloud, abonnement, app | Livraison via cloud, numérisation manuelle limitée | Il faut du logiciel émancipateur, pas un abonnement |

### Le vrai combat (ce qu'il faut surmonter)
1. **Précision de numérisation** (satin, fil, contrôle de la densité, types de point)
2. **Portabilité** (toutes les machines, pas une seule marque)
3. **Facilité d'utilisation** (pas de formation longue)
4. **Prix** (démarrage, tarification forfaitaire, abonnement)
5. **Community** (polices, designs, tutoriels — l'effet de réseau)
6. **Performance** (simulation en temps réel, traitement rapide)

---

## 3. Cahier des charges fonctionnel — ce qu'il faut cibler

### 3.1 Liste de vérification des fonctionnalités clés

| Fonction | Priorité | Commentaire |
|---|---|---|
| **Création manuelle** (satin, fill, run, zigzag) | ★★★★★ | Le moteur cœur. Précision et contrôle des points |
| **Numérisation automatique** (bitmap → broderie) | ★★★★★ | Photo → broderie, instructions |
| **Lettrage et monogrammes** | ★★★★ | Polices intégrées, édition |
| **Application et plaques** | ★★★★ | Appliqués, structures, garnitures |
| **Personnalisation** (redimensionner, retoucher, détourner) | ★★★★ | Édition en direct, prévisualisation |
| **Bibliothèque** (polices, designs, motifs) | ★★★★ | Trouver et utiliser |
| **Export vers machines** (PES, DST, JEF, EXP…) | ★★★★★ | Formats multi-machines, sans lockin |
| **Simulation** (déroulement d'une exécution) | ★★★★ | Voir l'exécution avant de coudre |
| **Gestion des couleurs** (couleurs, coutures, liens) | ★★★★ | Couleurs, changements de couleur, motifs |
| **Stabilisation** (prendre en charge différents tissus) | ★★★★ | Guide, densité, sous-couches |
| **Gestion des projets** (multi-projets, sauvegarde) | ★★★ | Fichiers, versions, étiquettes |
| **Bibliothèque de designs** (intégrée) | ★★★ | Modèles de motifs |
| **Connectivité (USB / Wi-Fi)** | ★★★ | Échange avec la machine, mises à jour |
| **Learning Center** (tutoriels, modèles, aide) | ★★★ | Réduire le temps de formation |
| **Export en artisans** (rapports, étiquettes) | ★★ | Pour le commercialisation / petit geste |

### 3.2 Facteurs d'adoption (ce qui fait que les gens switcheront)
- **Délai de prise en main** : moins d'1h pour faire son premier motif.
- **Précision perçue** : la broderie doit "marcher" du premier essai.
- **Coût** : gratuit ou "payant après 30 jours" ; pas de prix de lancement douteux.
- **Support** : aide en ligne, forum, retour d'expérience.
- **Actualisation** : mises à jour périodiques, passage à engager.

---

## 4. Spécifications techniques à retrouver (source de donnée)

### 4.1 Moteur de numérisation
- [ ] Types de points supportés : satin, fill (végétal), run, zigzag, chaine, appliqué, mèche, bouton, nœud, etc.
- [ ] Paramètres avancés : densité, sous-couches, compensation de tirage, angle, direction de points.
- [ ] Résolution du moteur : nombre maximal de points, complexité de motif.
- [ ] Mémoire : gabarit, taille du design, encodage des points.

### 4.2 Import / Export
- [ ] Formats machine (liste complète des fichiers fournis par les fabricants : PES, DST, JEF, EXP, etc.)
- [ ] Formats art (SVG, BMP, JPG, PNG, PDF, etc.)
- [ ] Orientation des fichiers : données de couleur, entrelacs.
- [ ] Vérification de la compatibilité machine (disponibilité des paramètres, pas de "trucs" ignorés).

### 4.3 Ingénierie et contrôle de la qualité
- [ ] Algorithmes de test de la qualité du point.
- [ ] Simulation (déroulement, esthétique, vitesse de points).
- [ ] Détection d'erreurs courantes (remorques, filures, perte de fil).
- [ ] Estimation du temps d'exécution et du nombre de coutures.

### 4.4 Interface
- [ ] Interface homme/machine : gestes, menus, navigation.
- [ ] Mode "pas à pas" pour le débutant.
- [ ] Mode "expert" pour la haute précision.
- [ ] Retour visuel : aperçu en temps réel, survols.
- [ ] Documentation et tutoriels en ligne.

### 4.5 Intégration matérielle
- [ ] Câble USB / Wi-Fi pour la transmission.
- [ ] Gestion des appareils (sécurisation, mises à jour).
- [ ] Fichiers machines "natifs" (format) — droit d'analyse, pas de clonage.
- [ ] État de la boutique : prix, support, compatibilité.

---

## 5. Décisions d'architecture (à valider)
| Choix | Avantages | Inconvénients |
|---|---|---|
| **Développement 100% maison (moteur)** | Contrôle total, exclusivité | Coût élevé, ralentit le développement |
| **Licence / emprunter un moteur** | Réduit le temps, qualité certifiée | Coût + perte de la différenciation |
| **Open-source + modèle mixte** | Communauté, gratuit, intégration propre | Contrôle, financer |
| **Mode abonnement** | Revenus récurrents | Pénalise le marché petit amateur |

> **Recommandation provisoire** : débuter avec un **moteur maison** mais pensé pour "générer des points", c'est-à-dire que l'ingénierie de la broderie reste le problème n°1. Une solution hybride évolue plus vite.

---

## 6. Données à collecter avant de bâtir
| Donnée | Pourquoi | Comment la collecter |
|---|---|---|
| Aperçu des fabricants de machines (PES, DST, etc.) | Compatibilité | Contacter des revendeurs, des communautés |
| Précisions de qualité de points par fabricant | Réglages | Essais sur équipement, documentation |
| Prix du marché | Facturation | Comparaison, demande de devis |
| Prix de l'espace de broderie | Facturation | Sondages, entretiens |
| Comportement d'utilisation | UX | Observateurs (n=5-10), entretiens |
| Besoins de la micro-entreprise | Segment | Enquête ciblée (10-20 ateliers) |

---

## 7. Itinéraire d'essai

| Phase | Objectif | Livrable |
|---|---|---|
| **0 — Recherche** (mois 1-2) | Collecter les spécifications | Doc ci-dessus |
| **1 — Prototype** (mois 3-6) | Version alpha : numérisation manuelle + export PES | Prototype fonctionnel |
| **2 — Early adopter** (mois 6-12) | Essai auprès de micro-entreprises | Rapport de test, améliorations |
| **3 — Version publique** (mois 12-18) | Sortie avec support | Logiciel, tutoriels, communauté |

---

## 8. Sources et références
- Pages officielles : Pfaff, Wilcom, Hatch, Embird, BERNINA, Tajima, Janome, Embrilliance, Stitch Era, Ink/Stitch, Embroidery Legacy, mySewnet.
- Fichiers techniques : `C:/DEV/projet_broderie/documentation/logiciels/` (fiches, sélection, formats) et `C:/DEV/projet_broderie/documentation/techniques/` (spec moteur)
- Spécifications Pfaff Expression 750 : `PFAFF_Expression_750_technique.md`
- Transcription intellectuelle : les modèles de logiciels et leurs accolades sont documentés ; le chiffre des prix est indicatif.

---

## 9. Prochaines étapes à confirmer (Michel / Raph)

1. **Public cible** : domicile, boutique, industrie, ou tous les trois ?
2. **Budget** : développement, hébergement, graphics, support.
3. **Modèle économique** : licences, abonnement, gratuit + accessories ?
4. **Échéance** : de combien de temps ?
5. **Outils** : Windows/Mac/Linux, mobile, cloud ?

> Raph, les questions fermées ci-dessus sont les 5 à trancher le plus vite pour avancer la collecte. Tu veux que je t'en remette une version sous forme de formulaire à répondre séparément ?

---

*Document mis à jour le 2026-01-02, Paris, UTC+01:00.*

"""dispositif de test de motifs — paquet principal.

Le dispositif est une « machine de référence virtuelle » : il prend un motif,
simule son exécution, vérifie les règles clés (T1–T11), calcule des scores
explicables et produit un rapport console / JSON / HTML / SVG.

C'est la couche de test du projet `projet_broderie`. Elle est écrite en
Python pour être opérationnelle dès maintenant (phase POC) et reste
indépendante du moteur de broderie lui-même.
"""

__version__ = "0.3.0"
__author__ = "Raph & Michel (Michmich)"

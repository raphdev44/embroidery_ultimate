"""Point d'entrée CLI du dispositif de test de motifs.

Usage:
    python -m tests.moteur --motif chemin/vers/motif.json
    python -m tests.moteur --fixture t1_point_trop_court
"""

from __future__ import annotations

import argparse
import sys

from . import fixtures
from .io import motif_from_dict, motif_load
from .model import Motif
from .report import render
from .runner import run


def _build_motif(arg: str) -> Motif:
    if arg.startswith("{") or arg.endswith(".json"):
        return motif_load(arg)
    fixture_name = arg
    try:
        return getattr(fixtures, fixture_name)()
    except AttributeError as exc:
        candidates = sorted(
            name
            for name in dir(fixtures)
            if name.startswith("t") and callable(getattr(fixtures, name))
        )
        raise SystemExit(f"Fixture inconnue : {fixture_name}. Choix : {', '.join(candidates)}") from exc


def _build_parser() -> argparse.ArgumentParser:
    p = argparse.ArgumentParser(description="Dispositif de test de motifs (POC)")
    p.add_argument("--motif", help="chemin vers un fichier JSON de motif")
    p.add_argument("--fixture", help="nom d'une fixture générée (voir tests/moteur/fixtures.py)")
    return p


def main(argv: list[str] | None = None) -> int:
    args = _build_parser().parse_args(argv)
    try:
        motif = _build_motif(args.motif or args.fixture or "motif_valide")
    except SystemExit:
        raise
    except Exception as exc:
        raise SystemExit(f"Impossible de charger le motif : {exc}") from exc
    report = run(motif)
    print(render(report))
    return 0


if __name__ == "__main__":
    sys.exit(main())

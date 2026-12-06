"""Point d'entrée CLI du dispositif de test de motifs.

Usage :
    python -m tests.moteur --motif chemin/vers/motif.json
    python -m tests.moteur --motif chemin/vers/motif.pes
    python -m tests.moteur --fixture t1_point_trop_court
    python -m tests.moteur --motif motif.json --format json --output rapport.json
    python -m tests.moteur --motif motif.json --format html --output dashboard.html
    python -m tests.moteur --motif motif.json --format svg --output apercu.svg
    python -m tests.moteur --motif motif.json --format all --output rapports/ --fail-under 85
"""

from __future__ import annotations

import argparse
import re
import sys
import unicodedata
from pathlib import Path

from . import fixtures
from .io import motif_load
from .model import Motif
from .dashboard import render_console, render_html, render_json, write_report
from .pes import motif_from_pes
from .preview import build_motif_svg
from .scoring import evaluate


def _build_motif(arg: str) -> Motif:
    if arg.startswith("{") or arg.lower().endswith(".json"):
        return motif_load(arg)
    if arg.lower().endswith(".pes"):
        return motif_from_pes(arg)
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


def _score_arg(value: str) -> float:
    try:
        score = float(value)
    except ValueError as exc:
        raise argparse.ArgumentTypeError("le score doit être un nombre entre 0 et 100") from exc
    if not 0.0 <= score <= 100.0:
        raise argparse.ArgumentTypeError("le score doit être compris entre 0 et 100")
    return score


def _build_parser() -> argparse.ArgumentParser:
    p = argparse.ArgumentParser(
        description="Dispositif de test de motifs (POC) — rapport console / JSON / dashboard HTML."
    )
    p.add_argument("--motif", help="chemin vers un fichier motif JSON ou PES")
    p.add_argument("--fixture", help="nom d'une fixture générée (voir tests/moteur/fixtures.py)")
    p.add_argument(
        "--format",
        choices=("console", "json", "html", "svg", "all"),
        default="console",
        help=(
            "console (défaut), json (CI), html (dashboard), svg (aperçu seul) "
            "ou all (console + html + json + svg)"
        ),
    )
    p.add_argument(
        "--output",
        help="fichier ou dossier de sortie (html/json/svg). Sans sortie, le JSON va sur stdout.",
    )
    p.add_argument(
        "--fail-under",
        type=_score_arg,
        default=0.0,
        metavar="SCORE",
        help="code retour 1 si le score global est inférieur à SCORE (0–100)",
    )
    p.add_argument("--no-color", action="store_true", help="désactive les couleurs ANSI")
    p.add_argument("--quiet", action="store_true", help="n'affiche pas le rapport console")
    return p


def _slug(name: str) -> str:
    normalized = unicodedata.normalize("NFKD", name)
    ascii_name = normalized.encode("ascii", "ignore").decode("ascii")
    slug = re.sub(r"[^a-zA-Z0-9]+", "_", ascii_name).strip("_").lower()
    return slug or "motif"


def _single_path(output: str | None, suffix: str, default_name: str) -> Path:
    if not output:
        return Path(default_name)
    path = Path(output)
    if path.is_dir() or output.endswith(("/", "\\")):
        return path / default_name
    if path.suffix.lower() == suffix:
        return path
    if not path.suffix:
        return path.with_suffix(suffix)
    return path


def _all_paths(output: str | None, base_name: str) -> tuple[Path, Path, Path]:
    if not output:
        return (
            Path(f"{base_name}.html"),
            Path(f"{base_name}.json"),
            Path(f"{base_name}.svg"),
        )
    path = Path(output)
    if path.is_dir() or output.endswith(("/", "\\")):
        return (
            path / f"{base_name}.html",
            path / f"{base_name}.json",
            path / f"{base_name}.svg",
        )
    suffix = path.suffix.lower()
    if suffix == ".json":
        return path.with_suffix(".html"), path, path.with_suffix(".svg")
    if suffix == ".html":
        return path, path.with_suffix(".json"), path.with_suffix(".svg")
    if suffix == ".svg":
        return path.with_suffix(".html"), path.with_suffix(".json"), path
    html = path.with_suffix(".html")
    return html, html.with_suffix(".json"), html.with_suffix(".svg")


def _notice(message: str) -> None:
    print(message, file=sys.stderr)


def main(argv: list[str] | None = None) -> int:
    args = _build_parser().parse_args(argv)
    try:
        motif = _build_motif(args.motif or args.fixture or "motif_valide")
    except SystemExit:
        raise
    except Exception as exc:
        raise SystemExit(f"Impossible de charger le motif : {exc}") from exc

    evaluation = evaluate(motif)
    base_name = f"rapport_{_slug(motif.name)}"

    if args.format in ("console", "all") and not args.quiet:
        text = render_console(evaluation, color=False if args.no_color else None)
        if args.format == "console" and args.output:
            _notice(f"Rapport console : {write_report(args.output, text + chr(10)).resolve()}")
        else:
            print(text)

    if args.format == "json":
        text = render_json(evaluation)
        if args.output:
            target = _single_path(args.output, ".json", f"{base_name}.json")
            _notice(f"Rapport JSON : {write_report(target, text + chr(10)).resolve()}")
        else:
            print(text)

    if args.format == "html":
        target = _single_path(args.output, ".html", f"{base_name}.html")
        _notice(f"Dashboard HTML : {write_report(target, render_html(evaluation)).resolve()}")

    if args.format == "svg":
        target = _single_path(args.output, ".svg", f"{base_name}.svg")
        _notice(f"Aperçu SVG : {write_report(target, build_motif_svg(motif)).resolve()}")

    if args.format == "all":
        html_path, json_path, svg_path = _all_paths(args.output, base_name)
        _notice(f"Dashboard HTML : {write_report(html_path, render_html(evaluation)).resolve()}")
        _notice(f"Rapport JSON : {write_report(json_path, render_json(evaluation) + chr(10)).resolve()}")
        _notice(f"Aperçu SVG : {write_report(svg_path, build_motif_svg(motif)).resolve()}")

    failed = not evaluation.ok or evaluation.global_score < args.fail_under
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())

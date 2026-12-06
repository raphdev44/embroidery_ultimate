"""Tests du CLI (console, JSON, HTML, code retour CI)."""

from __future__ import annotations

import contextlib
import io
import json
import tempfile
import unittest
from pathlib import Path

from sources.engine import StitchObject, assemble_motif, generate_fill, generate_satin
from tests.moteur import cli
from tests.moteur.io import motif_dump


def _motif_moteur():
    satin = generate_satin([(0.0, 0.0), (40.0, 0.0)], [(0.0, 3.0), (40.0, 3.0)], width_mm=3.0)
    fill = generate_fill(50.0, 40.0, underlay="fill", color_index=1)
    for stitch in fill:
        stitch.x += 60.0
    return assemble_motif(
        "satin_fill",
        [StitchObject(satin, color_index=0), StitchObject(fill, color_index=1)],
        area_mm2=2000.0,
    )


class TestCli(unittest.TestCase):
    def _run(self, argv: list[str]) -> tuple[int, str, str]:
        stdout, stderr = io.StringIO(), io.StringIO()
        with contextlib.redirect_stdout(stdout), contextlib.redirect_stderr(stderr):
            code = cli.main(argv)
        return code, stdout.getvalue(), stderr.getvalue()

    def test_console_ok_code_retour_zero(self) -> None:
        code, stdout, _ = self._run(["--fixture", "motif_valide", "--no-color"])

        self.assertEqual(code, 0)
        self.assertIn("RAPPORT DE TEST", stdout)
        self.assertIn("PRÊT À BRODER", stdout)

    def test_echec_critique_code_retour_un(self) -> None:
        code, stdout, _ = self._run(["--fixture", "t10_point_trop_long_pfaff", "--no-color"])

        self.assertEqual(code, 1)
        self.assertIn("NE PAS BRODER", stdout)

    def test_fail_under(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            motif_path = Path(tmp) / "motif.json"
            motif_dump(_motif_moteur(), str(motif_path))

            code, _, _ = self._run(
                ["--motif", str(motif_path), "--format", "json", "--quiet", "--fail-under", "99"]
            )

        self.assertEqual(code, 1)

    def test_json_sur_stdout(self) -> None:
        code, stdout, _ = self._run(["--fixture", "motif_valide", "--format", "json", "--quiet"])

        self.assertEqual(code, 0)
        data = json.loads(stdout)
        self.assertEqual(data["schema"], "projet_broderie/rapport-moteur/1")

    def test_ecriture_json_et_html(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            motif_path = Path(tmp) / "motif.json"
            motif_dump(_motif_moteur(), str(motif_path))
            json_path = Path(tmp) / "rapport.json"
            html_path = Path(tmp) / "dashboard.html"

            code_json, _, _ = self._run(
                ["--motif", str(motif_path), "--format", "json", "--output", str(json_path), "--quiet"]
            )
            code_html, _, _ = self._run(
                ["--motif", str(motif_path), "--format", "html", "--output", str(html_path), "--quiet"]
            )

            self.assertEqual(code_json, 0)
            self.assertEqual(code_html, 0)
            self.assertTrue(json_path.exists())
            self.assertTrue(html_path.exists())
            self.assertEqual(json.loads(json_path.read_text(encoding="utf-8"))["motif"]["name"], "satin_fill")
            self.assertIn("<!DOCTYPE html>", html_path.read_text(encoding="utf-8"))

    def test_format_all_dans_un_dossier(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            out_dir = Path(tmp) / "rapports"
            out_dir.mkdir()
            code, stdout, _ = self._run(
                ["--fixture", "motif_valide", "--format", "all", "--output", str(out_dir), "--quiet"]
            )

            self.assertEqual(code, 0)
            self.assertEqual(stdout, "")
            files = sorted(path.suffix for path in out_dir.iterdir())
            self.assertEqual(files, [".html", ".json", ".svg"])

    def test_format_svg(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            svg_path = Path(tmp) / "apercu.svg"
            code, _, _ = self._run(
                ["--fixture", "motif_valide", "--format", "svg", "--output", str(svg_path), "--quiet"]
            )

            self.assertEqual(code, 0)
            self.assertTrue(svg_path.exists())
            contenu = svg_path.read_text(encoding="utf-8")
            self.assertTrue(contenu.startswith("<svg"))
            self.assertIn("<path", contenu)

    def test_output_dossier_avec_slash_cree_le_dossier(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            out_dir = Path(tmp) / "rapports"
            code, _, _ = self._run(
                ["--fixture", "motif_valide", "--format", "json", "--output", str(out_dir) + "/", "--quiet"]
            )

            self.assertEqual(code, 0)
            self.assertTrue(out_dir.is_dir())
            self.assertEqual(len(list(out_dir.glob("*.json"))), 1)

    def test_fixture_inconnue(self) -> None:
        with self.assertRaises(SystemExit) as ctx:
            cli.main(["--fixture", "nexiste_pas"])

        self.assertIn("Fixture inconnue", str(ctx.exception))


if __name__ == "__main__":
    unittest.main()

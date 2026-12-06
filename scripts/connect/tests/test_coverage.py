"""Essais du tableau de bord du catalogue (scripts/connect/coverage.py, PR G3).

Lancement : python3 -I scripts/connect/tests/test_coverage.py
(CI : job « test » de .github/workflows/ci.yml et scripts/ci/ci_local.sh).
"""

import contextlib
import importlib.util
import io
import json
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CONNECT = ROOT / "crates" / "lyxal_connect"
SPEC = importlib.util.spec_from_file_location("lyxal_connect_coverage", HERE.parent / "coverage.py")
coverage = importlib.util.module_from_spec(SPEC)
sys.modules["lyxal_connect_coverage"] = coverage
SPEC.loader.exec_module(coverage)


def module_copy(target: Path, connectors: list[str]) -> Path:
    """Racine de module d'essai : paquets, rapports et cas enregistrés des connecteurs choisis."""
    for name in connectors:
        shutil.copytree(CONNECT / "connectors" / name, target / "connectors" / name)
        cases = CONNECT / "tests" / "fixtures" / "recorded" / name
        if cases.is_dir():
            shutil.copytree(cases, target / "tests" / "fixtures" / "recorded" / name)
    return target


def run(argv: list[str]) -> tuple[int, str]:
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        code = coverage.main(argv)
    return code, out.getvalue()


class ReportTest(unittest.TestCase):
    def test_report_of_a_generated_connector_is_read(self):
        report = coverage.read_report((CONNECT / "connectors" / "test_openapi" / "coverage.md").read_text(encoding="utf-8"))
        self.assertEqual(report["spec_title"], "Atelier d'essai")
        self.assertEqual(report["spec_version"], "2026.12.1")
        self.assertEqual(report["spec_kind"], "OpenAPI 3.1.0")
        self.assertRegex(report["spec_fingerprint"], r"^sha256:[0-9a-f]{64}$")
        self.assertEqual(report["connector_version"], "0.1.0")
        self.assertEqual((report["generated"], report["excluded"]), (13, 4))
        self.assertEqual(len(report["rows"]), 13)
        self.assertEqual(report["unchecked"], [])
        self.assertGreater(report["checked"], 0)
        self.assertTrue(report["changes"][0].startswith("Première génération"))

    def test_nested_parentheses_of_the_input_kind(self):
        report = coverage.read_report((CONNECT / "connectors" / "test_graphql" / "coverage.md").read_text(encoding="utf-8"))
        self.assertEqual(report["spec_kind"], "GraphQL (schéma SDL)")
        self.assertEqual(coverage.family(report["spec_kind"]), "GraphQL")
        self.assertEqual(coverage.family("Google Discovery agenda:v1"), "Google Discovery")
        self.assertEqual(coverage.family("Swagger 2.0 (converti)"), "Swagger 2.0")
        self.assertEqual(coverage.family(None), coverage.HAND_WRITTEN)

    def test_unreadable_report_is_refused(self):
        with self.assertRaises(coverage.CoverageError):
            coverage.read_report("# Couverture\n\nrien\n")

    def test_kept_and_unchecked_points_are_read(self):
        text = (CONNECT / "connectors" / "test_openapi" / "coverage.md").read_text(encoding="utf-8")
        text = text.replace("- [x] `license`", "- [ ] `license`")
        text = text.replace("\n## Opérations exclues", "\nÉcrites à la main et gardées : `a_get`, `b_list`.\n\n## Opérations exclues", 1)
        report = coverage.read_report(text)
        self.assertEqual(report["kept"], ["a_get", "b_list"])
        self.assertEqual(len(report["unchecked"]), 1)
        self.assertTrue(report["unchecked"][0].startswith("`license`"))


class CatalogueTest(unittest.TestCase):
    def test_repository_catalogue(self):
        data = coverage.catalogue(CONNECT)
        totals = data["totals"]
        names = [c["id"] for c in data["connectors"]]
        self.assertIn("test_openapi", names)
        self.assertIn("stripe", names)
        self.assertEqual(totals["anomalies"], 0, [c["anomalies"] for c in data["connectors"]])
        self.assertEqual(totals["unchecked"], 0)
        self.assertGreaterEqual(totals["generated_connectors"], 4)
        self.assertEqual(totals["operations"], sum(c["operations"] for c in data["connectors"]))
        for name in ("OpenAPI", "GraphQL", "Google Discovery", "Dropbox Stone", coverage.HAND_WRITTEN):
            self.assertIn(name, data["families"])
        openapi = next(c for c in data["connectors"] if c["id"] == "test_openapi")
        self.assertTrue(openapi["generated"])
        self.assertEqual(openapi["operations"], 13)
        self.assertEqual(openapi["operations_with_case"], 13)
        self.assertEqual(openapi["services"], {"account": 3, "billing": 5, "clients": 5})
        self.assertEqual(openapi["source"]["path"], "../../tests/fixtures/openapi/test_openapi.json")
        stripe = next(c for c in data["connectors"] if c["id"] == "stripe")
        self.assertFalse(stripe["generated"])
        self.assertIsNone(stripe["report"])

    def test_markdown_and_json_outputs(self):
        code, text = run(["--root", str(CONNECT)])
        self.assertEqual(code, 0)
        self.assertIn("# Tableau de bord du catalogue de lyxal_connect", text)
        self.assertIn("| `test_openapi` | `0.1.0` | Atelier d'essai (OpenAPI 3.1.0) | `2026.12.1` |", text)
        # Ligne de la famille OpenAPI : nombres du catalogue réel, qui grandit à chaque lot
        self.assertRegex(text, r"\| OpenAPI \| \d+ \| \d+ \| \d+ \| \d+ \|")
        self.assertIn("## Anomalies\n\nAucune.", text)
        code, text = run(["--root", str(CONNECT), "--json"])
        self.assertEqual(code, 0)
        self.assertEqual(json.loads(text)["totals"]["anomalies"], 0)

    def test_output_file(self):
        with tempfile.TemporaryDirectory() as temporary:
            target = Path(temporary) / "tableau.md"
            code, text = run(["--root", str(CONNECT), "--output", str(target)])
            self.assertEqual((code, text), (0, ""))
            self.assertTrue(target.read_text(encoding="utf-8").startswith("# Tableau de bord"))

    def test_anomalies(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = module_copy(Path(temporary), ["test_openapi", "test_stone", "test_graphql", "stripe"])
            # rapport sans empreinte (généré avant la PR G3)
            report = root / "connectors" / "test_openapi" / "coverage.md"
            lines = [l for l in report.read_text(encoding="utf-8").split("\n") if not l.startswith("* Empreinte")]
            report.write_text("\n".join(lines), encoding="utf-8")
            # rapport absent
            (root / "connectors" / "test_stone" / "coverage.md").unlink()
            # opération sans cas
            for case in (root / "tests" / "fixtures" / "recorded" / "test_graphql").glob("order_list*.json"):
                case.unlink()
            # connecteur écrit à la main : aucun contrôle des cas
            shutil.rmtree(root / "tests" / "fixtures" / "recorded" / "stripe")
            data = coverage.catalogue(root)
            found = {c["id"]: c["anomalies"] for c in data["connectors"]}
            self.assertEqual(found["test_openapi"], ["empreinte de la spécification non notée (régénérer par scripts/connect/generate.py)"])
            self.assertEqual(found["test_stone"], ["connecteur généré sans rapport coverage.md"])
            self.assertEqual(found["test_graphql"], ["opérations sans cas enregistré : order_list"])
            self.assertEqual(found["stripe"], [])
            code, text = run(["--root", str(root)])
            self.assertEqual(code, 1)
            self.assertIn("* `test_stone` : connecteur généré sans rapport coverage.md", text)
            self.assertIn("| `test_openapi` | `0.1.0` | Atelier d'essai (OpenAPI 3.1.0) | `2026.12.1` | `non notée` |", text)

    def test_version_and_count_mismatch(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = module_copy(Path(temporary), ["test_openapi"])
            header_file = root / "connectors" / "test_openapi" / "connector.json"
            header = json.loads(header_file.read_text(encoding="utf-8"))
            header["version"] = "0.1.1"
            header_file.write_text(json.dumps(header), encoding="utf-8")
            service = root / "connectors" / "test_openapi" / "services" / "account.json"
            content = json.loads(service.read_text(encoding="utf-8"))
            content["operations"] = content["operations"][1:]
            service.write_text(json.dumps(content), encoding="utf-8")
            anomalies = coverage.catalogue(root)["connectors"][0]["anomalies"]
            self.assertIn("version du rapport `0.1.0` différente du paquet `0.1.1`", anomalies)
            self.assertIn("rapport : 13 générées et 0 gardées, paquet : 12 opérations", anomalies)

    def test_unreadable_package(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = module_copy(Path(temporary), ["test_openapi"])
            (root / "connectors" / "test_openapi" / "connector.json").write_text("{", encoding="utf-8")
            err = io.StringIO()
            with contextlib.redirect_stderr(err):
                code, _ = run(["--root", str(root)])
            self.assertEqual(code, 2)
            self.assertIn("test_openapi : paquet illisible", err.getvalue())


if __name__ == "__main__":
    unittest.main()

"""Essais du suivi des spécifications (scripts/connect/spec_watch.py, PR G3).

Aucun appel réseau : les spécifications sont celles des connecteurs d'essai (copiées dans un
répertoire temporaire pour être modifiées) et le téléchargement est essayé avec un faux
« opener ».

Lancement : python3 -I scripts/connect/tests/test_spec_watch.py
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
import urllib.error
import urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
CONNECT = ROOT / "crates" / "lyxal_connect"
SPEC = importlib.util.spec_from_file_location("spec_watch", HERE.parent / "spec_watch.py")
spec_watch = importlib.util.module_from_spec(SPEC)
sys.modules["spec_watch"] = spec_watch
SPEC.loader.exec_module(spec_watch)
generate = spec_watch.generate

OPENAPI = Path("tests") / "fixtures" / "openapi" / "test_openapi.json"
STONE = Path("tests") / "fixtures" / "stone" / "test_stone"
URL = "https://specs.atelier.lyxal.test/v1/openapi.json"


def module_copy(target: Path, name: str, fixture: Path) -> Path:
    """Racine de module d'essai : paquet, rapport, cas enregistrés et spécification d'un connecteur."""
    shutil.copytree(CONNECT / "connectors" / name, target / "connectors" / name)
    shutil.copytree(CONNECT / "tests" / "fixtures" / "recorded" / name, target / "tests" / "fixtures" / "recorded" / name)
    source = CONNECT / fixture
    if source.is_dir():
        shutil.copytree(source, target / fixture)
    else:
        (target / fixture).parent.mkdir(parents=True, exist_ok=True)
        shutil.copy(source, target / fixture)
    return target / "connectors" / name


def edit_spec(root: Path, change) -> None:
    path = root / OPENAPI
    document = json.loads(path.read_text(encoding="utf-8"))
    change(document)
    path.write_text(json.dumps(document, ensure_ascii=False, indent=2), encoding="utf-8")


def add_tags(document: dict) -> None:
    document["info"]["version"] = "2026.12.2"
    document["paths"]["/v1/tags"] = {"get": {
        "tags": ["Compte"], "summary": "List tags",
        "responses": {"200": {"description": "Étiquettes", "content": {"application/json": {
            "schema": {"type": "object", "properties": {"tags": {"type": "array", "items": {"type": "string"}}}}}}}},
    }}


def watch(directory: Path, **options) -> dict:
    return spec_watch.watch_one(directory, options.pop("fetch_remote", False), options.pop("keep", None),
                                options.pop("timeout", 5.0), options.pop("max_bytes", 1 << 20), options.pop("opener", None))


class FakeResponse:
    def __init__(self, body: bytes, status: int = 200, headers: dict | None = None, url: str = URL):
        self.body, self.status, self.headers, self.url = io.BytesIO(body), status, headers or {}, url

    def read(self, size: int = -1) -> bytes:
        return self.body.read(size)

    def geturl(self) -> str:
        return self.url

    def __enter__(self):
        return self

    def __exit__(self, *exc):
        return False


class FakeOpener:
    def __init__(self, response=None, error: Exception | None = None):
        self.response, self.error, self.requests = response, error, []

    def open(self, request, timeout=None):
        self.requests.append((request.full_url, timeout, request.get_header("User-agent")))
        if self.error:
            raise self.error
        return self.response


class FingerprintTest(unittest.TestCase):
    def test_fingerprints_noted_by_the_generator(self):
        for name, fixture in (("test_openapi", OPENAPI), ("test_stone", STONE)):
            report = spec_watch.recorded(CONNECT / "connectors" / name)
            self.assertEqual(report["spec_fingerprint"], generate.spec_fingerprint(CONNECT / fixture), name)

    def test_line_endings_do_not_change_the_fingerprint(self):
        with tempfile.TemporaryDirectory() as temporary:
            unix, windows = Path(temporary) / "a.json", Path(temporary) / "b.json"
            unix.write_bytes(b'{\n  "openapi": "3.1.0"\n}\n')
            windows.write_bytes(b'{\r\n  "openapi": "3.1.0"\r\n}\r\n')
            self.assertEqual(generate.spec_fingerprint(unix), generate.spec_fingerprint(windows))
            windows.write_bytes(b'{\r\n  "openapi": "3.0.3"\r\n}\r\n')
            self.assertNotEqual(generate.spec_fingerprint(unix), generate.spec_fingerprint(windows))

    def test_stone_directory_fingerprint_follows_its_files(self):
        with tempfile.TemporaryDirectory() as temporary:
            directory = Path(temporary) / "stone"
            shutil.copytree(CONNECT / STONE, directory)
            before = generate.spec_fingerprint(directory)
            (directory / "notes.txt").write_text("ignoré", encoding="utf-8")
            self.assertEqual(generate.spec_fingerprint(directory), before)
            with (directory / "users.stone").open("a", encoding="utf-8") as file:
                file.write("\n")
            self.assertNotEqual(generate.spec_fingerprint(directory), before)


class LocalWatchTest(unittest.TestCase):
    def test_repository_specifications_are_up_to_date(self):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = spec_watch.main(["--root", str(CONNECT)])
        self.assertEqual(code, 0, out.getvalue())
        text = out.getvalue()
        for name in ("test_openapi", "test_graphql", "test_discovery", "test_stone"):
            self.assertIn(f"{name} : à jour", text)
        self.assertIn("changées : 0.", text)

    def test_added_operation_is_compatible(self):
        with tempfile.TemporaryDirectory() as temporary:
            directory = module_copy(Path(temporary), "test_openapi", OPENAPI)
            edit_spec(Path(temporary), add_tags)
            entry = watch(directory)
            self.assertEqual(entry["status"], "changée")
            self.assertEqual((entry["recorded_version"], entry["spec_version"]), ("2026.12.1", "2026.12.2"))
            self.assertNotEqual(entry["recorded_fingerprint"], entry["spec_fingerprint"])
            self.assertEqual(entry["added"], ["tag_list"])
            self.assertEqual(entry["removed"], [])
            self.assertFalse(entry["breaking"])
            self.assertEqual(entry["next_connector_version"], "0.1.3")
            lines = "\n".join(spec_watch.describe(entry))
            self.assertIn("version : `2026.12.1` → `2026.12.2`", lines)
            self.assertIn("opérations ajoutées : tag_list", lines)
            self.assertIn("version du connecteur : `0.1.2` → `0.1.3` (compatible)", lines)
            # rien n'est écrit : le paquet et le rapport restent ceux de la génération
            self.assertFalse(any("tag_list" in p.read_text(encoding="utf-8") for p in (directory / "services").glob("*.json")))
            self.assertEqual(spec_watch.exit_code([entry]), 1)

    def test_removed_operation_is_a_break(self):
        with tempfile.TemporaryDirectory() as temporary:
            directory = module_copy(Path(temporary), "test_openapi", OPENAPI)
            edit_spec(Path(temporary), lambda d: d["paths"].pop("/v1/events"))
            entry = watch(directory)
            self.assertEqual(entry["status"], "changée")
            self.assertEqual(entry["spec_version"], entry["recorded_version"])
            self.assertEqual(entry["removed"], ["event_list"])
            self.assertTrue(entry["breaking"])
            self.assertEqual(entry["next_connector_version"], "0.2.0")
            self.assertIn("(rupture)", "\n".join(spec_watch.describe(entry)))

    def test_description_only_change_keeps_the_package(self):
        with tempfile.TemporaryDirectory() as temporary:
            directory = module_copy(Path(temporary), "test_openapi", OPENAPI)
            edit_spec(Path(temporary), lambda d: d["info"].update(description="Autre description."))
            entry = watch(directory)
            self.assertEqual(entry["status"], "changée")
            self.assertEqual((entry["added"], entry["removed"], entry["modified"]), ([], [], []))
            self.assertEqual(entry["next_connector_version"], "0.1.2")
            self.assertIn("paquet inchangé", "\n".join(spec_watch.describe(entry)))

    def test_missing_fingerprint_is_signaled(self):
        with tempfile.TemporaryDirectory() as temporary:
            directory = module_copy(Path(temporary), "test_openapi", OPENAPI)
            report = directory / "coverage.md"
            report.write_text("\n".join(l for l in report.read_text(encoding="utf-8").split("\n")
                                        if not l.startswith("* Empreinte")), encoding="utf-8")
            entry = watch(directory)
            self.assertEqual(entry["status"], "empreinte non notée")
            self.assertEqual(spec_watch.exit_code([entry]), 1)

    def test_unavailable_and_errors(self):
        with tempfile.TemporaryDirectory() as temporary:
            directory = module_copy(Path(temporary), "test_openapi", OPENAPI)
            (Path(temporary) / OPENAPI).unlink()
            entry = watch(directory)
            self.assertEqual((entry["status"], entry["reason"]), ("indisponible", "spécification absente du poste"))
            self.assertEqual(spec_watch.exit_code([entry]), 0)
            (Path(temporary) / OPENAPI).write_text("{", encoding="utf-8")
            entry = watch(directory)
            self.assertEqual(entry["status"], "erreur")
            self.assertTrue(entry["reason"].startswith("spécification illisible"))
            self.assertEqual(spec_watch.exit_code([entry]), 2)
            (directory / "coverage.md").unlink()
            self.assertIn("coverage.md absent", watch(directory)["reason"])

    def test_stone_directory_change(self):
        with tempfile.TemporaryDirectory() as temporary:
            directory = module_copy(Path(temporary), "test_stone", STONE)
            self.assertEqual(watch(directory)["status"], "à jour")
            with (Path(temporary) / STONE / "users.stone").open("a", encoding="utf-8") as file:
                file.write("\n# commentaire ajouté\n")
            entry = watch(directory)
            self.assertEqual(entry["status"], "changée")
            self.assertEqual(entry["next_connector_version"], "0.1.0")

    def test_connector_without_settings(self):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = spec_watch.main([str(CONNECT / "connectors" / "http")])
        self.assertEqual(code, 2)
        self.assertIn("http : erreur (generate.toml absent", out.getvalue())


class FetchTest(unittest.TestCase):
    def test_only_https_without_credentials(self):
        for url in ("http://specs.atelier.lyxal.test/openapi.json", "https://moi:secret@specs.atelier.lyxal.test/a.json",
                    "file:///etc/passwd", "specs.atelier.lyxal.test/a.json"):
            with self.assertRaises(spec_watch.WatchError, msg=url):
                spec_watch.fetch(url, opener=FakeOpener(FakeResponse(b"{}")))

    def test_content_is_returned_with_timeout(self):
        opener = FakeOpener(FakeResponse(b'{"openapi": "3.1.0"}'))
        self.assertEqual(spec_watch.fetch(URL, timeout=7.0, opener=opener), b'{"openapi": "3.1.0"}')
        self.assertEqual(opener.requests, [(URL, 7.0, "lyxal-spec-watch")])

    def test_size_is_bounded(self):
        with self.assertRaisesRegex(spec_watch.WatchError, "plus de 10 permis"):
            spec_watch.fetch(URL, max_bytes=10, opener=FakeOpener(FakeResponse(b"x", headers={"Content-Length": "11"})))
        with self.assertRaisesRegex(spec_watch.WatchError, "plus de 100000 octets"):
            spec_watch.fetch(URL, max_bytes=100000, opener=FakeOpener(FakeResponse(b"x" * 200000)))
        self.assertEqual(len(spec_watch.fetch(URL, max_bytes=100000, opener=FakeOpener(FakeResponse(b"x" * 100000)))), 100000)

    def test_status_and_final_host(self):
        with self.assertRaisesRegex(spec_watch.WatchError, "réponse 204"):
            spec_watch.fetch(URL, opener=FakeOpener(FakeResponse(b"", status=204)))
        error = urllib.error.HTTPError(URL, 404, "Not Found", {}, io.BytesIO(b""))
        with self.assertRaisesRegex(spec_watch.WatchError, "réponse 404"):
            spec_watch.fetch(URL, opener=FakeOpener(error=error))
        with self.assertRaisesRegex(spec_watch.WatchError, "autre hôte"):
            spec_watch.fetch(URL, opener=FakeOpener(FakeResponse(b"{}", url="https://ailleurs.lyxal.test/a.json")))
        with self.assertRaisesRegex(spec_watch.WatchError, "téléchargement impossible"):
            spec_watch.fetch(URL, opener=FakeOpener(error=urllib.error.URLError(TimeoutError())))

    def test_redirects_stay_on_the_same_host(self):
        handler = spec_watch.SameHostRedirect("specs.atelier.lyxal.test")
        self.assertEqual(handler.max_redirections, 3)
        request = urllib.request.Request(URL)
        followed = handler.redirect_request(request, None, 302, "Found", {}, "https://specs.atelier.lyxal.test/v2/openapi.json")
        self.assertEqual(followed.full_url, "https://specs.atelier.lyxal.test/v2/openapi.json")
        for target in ("https://ailleurs.lyxal.test/openapi.json", "http://specs.atelier.lyxal.test/openapi.json"):
            with self.assertRaises(spec_watch.WatchError, msg=target):
                handler.redirect_request(request, None, 301, "Moved", {}, target)

    def test_download_name(self):
        self.assertEqual(spec_watch.download_name(URL, None), "openapi.json")
        self.assertEqual(spec_watch.download_name("https://h.lyxal.test/schema.graphql?x=1", None), "schema.graphql")
        self.assertEqual(spec_watch.download_name("https://h.lyxal.test/api/spec", "../a/spec.yaml"), "spec.yaml")
        self.assertEqual(spec_watch.download_name("https://h.lyxal.test/a%2F..%2Fb", None), "spec.json")
        # Adresse sans suffixe d'une description YAML ([source] suffix, lot C1 : INSEE Sirene)
        self.assertEqual(spec_watch.download_name("https://h.lyxal.test/pages/1/content", None, ".yaml"), "spec.yaml")
        self.assertEqual(spec_watch.download_name("https://h.lyxal.test/pages/1/content", None, ".exe"), "spec.json")

    def test_fetched_specification_is_compared(self):
        with tempfile.TemporaryDirectory() as temporary:
            directory = module_copy(Path(temporary), "test_openapi", OPENAPI)
            settings = directory / "generate.toml"
            settings.write_text(settings.read_text(encoding="utf-8").replace(
                "[source]\n", f'[source]\ndownload = "{URL}"\n', 1), encoding="utf-8")
            document = json.loads((Path(temporary) / OPENAPI).read_text(encoding="utf-8"))
            add_tags(document)
            body = json.dumps(document).encode("utf-8")
            keep = Path(temporary) / "telechargements"
            entry = watch(directory, fetch_remote=True, keep=keep, opener=FakeOpener(FakeResponse(body)))
            self.assertEqual(entry["status"], "changée")
            self.assertEqual(entry["added"], ["tag_list"])
            self.assertEqual(Path(entry["downloaded"]), keep / "test_openapi" / "openapi.json")
            self.assertIn(f"--spec {entry['downloaded']}", "\n".join(spec_watch.describe(entry)))
            # même contenu que la spécification de la génération : à jour, fichier temporaire
            same = (CONNECT / OPENAPI).read_bytes()
            self.assertEqual(watch(directory, fetch_remote=True, opener=FakeOpener(FakeResponse(same)))["status"], "à jour")

    def test_fetch_without_download_address(self):
        entry = watch(CONNECT / "connectors" / "test_openapi", fetch_remote=True, opener=FakeOpener(error=AssertionError("aucun appel")))
        self.assertEqual((entry["status"], entry["reason"]), ("indisponible", "[source] download absent"))


if __name__ == "__main__":
    unittest.main()

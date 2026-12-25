"""Essais de l'entrée Google Discovery du générateur de connecteurs (scripts/connect/generate.py,
PR G2).

Lancement : python3 -I scripts/connect/tests/test_discovery.py
(CI : job « test » de .github/workflows/ci.yml et scripts/ci/ci_local.sh).
"""

import copy
import importlib.util
import json
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
SPEC = importlib.util.spec_from_file_location("generate", HERE.parent / "generate.py")
generate = importlib.util.module_from_spec(SPEC)
sys.modules["generate"] = generate
SPEC.loader.exec_module(generate)

TEST_DISCOVERY = ROOT / "crates" / "lyxal_connect" / "connectors" / "test_discovery"

DOCUMENT = {
    "kind": "discovery#restDescription",
    "id": "notes:v2",
    "name": "notes",
    "version": "v2",
    "revision": "20261130",
    "title": "Notes",
    "rootUrl": "https://api.notes.lyxal.test/",
    "servicePath": "notes/v2/",
    "parameters": {"fields": {"type": "string", "location": "query"}},
    "auth": {"oauth2": {"scopes": {"https://auth.notes.lyxal.test/notes": {"description": "Notes"}}}},
    "schemas": {
        "Note": {"id": "Note", "type": "object", "properties": {
            "id": {"type": "string", "readOnly": True},
            "title": {"type": "string"},
            "size": {"type": "string", "format": "int64"},
            "edited": {"type": "string", "format": "google-datetime"},
            "rank": {"type": "integer", "format": "int32", "minimum": "0", "maximum": "10"},
        }},
        "NoteList": {"id": "NoteList", "type": "object", "properties": {
            "notes": {"type": "array", "items": {"$ref": "Note"}},
            "nextPageToken": {"type": "string"},
        }},
    },
    "resources": {
        "notes": {
            "methods": {
                "list": {"id": "notes.notes.list", "path": "notes", "httpMethod": "GET", "description": "Lists notes. Paged.",
                         "parameters": {"pageToken": {"type": "string", "location": "query"},
                                        "pageSize": {"type": "integer", "location": "query", "minimum": "1", "maximum": "100"},
                                        "labels": {"type": "string", "location": "query", "repeated": True}},
                         "response": {"$ref": "NoteList"}, "scopes": ["https://auth.notes.lyxal.test/notes"]},
                "create": {"id": "notes.notes.create", "path": "notes", "httpMethod": "POST", "description": "Creates a note.",
                           "request": {"$ref": "Note"}, "response": {"$ref": "Note"},
                           "scopes": ["https://auth.notes.lyxal.test/notes"]},
                "get": {"id": "notes.notes.get", "path": "v2/{+name}", "flatPath": "v2/notes/{notesId}", "httpMethod": "GET",
                        "description": "Gets a note.", "parameters": {"name": {"type": "string", "location": "path", "required": True}},
                        "response": {"$ref": "Note"}},
                "batchDelete": {"id": "notes.notes.batchDelete", "path": "{+parent}:batchDelete", "httpMethod": "POST",
                                "description": "Deletes notes.", "parameters": {"parent": {"type": "string", "location": "path", "required": True}}},
            },
            "resources": {"permissions": {"methods": {
                "delete": {"id": "notes.notes.permissions.delete", "path": "notes/{noteId}/permissions/{permissionId}",
                           "httpMethod": "DELETE", "description": "Removes a permission.",
                           "parameters": {"noteId": {"type": "string", "location": "path", "required": True},
                                          "permissionId": {"type": "string", "location": "path", "required": True}}},
            }}},
        },
    },
}

SETTINGS = """[connector]
id = "essai"
version = "0.1.0"
stability = "beta"
categories = ["test"]

[source]
path = "discovery.json"
license = "écrit pour les essais"

[services.map]
notes = "notes"

[services.labels.notes]
fr = "Notes"
en = "Notes"

[test]
operation = "note_list"
"""


class Workspace:
    def __init__(self, document: dict = DOCUMENT):
        self.temp = tempfile.TemporaryDirectory()
        self.root = Path(self.temp.name)
        self.directory = self.root / "connectors" / "essai"
        self.directory.mkdir(parents=True)
        self.cases = self.root / "tests" / "fixtures" / "recorded" / "essai"
        (self.directory / "generate.toml").write_text(SETTINGS, encoding="utf-8")
        (self.directory / "discovery.json").write_text(json.dumps(document), encoding="utf-8")

    def run(self, *extra: str) -> int:
        return generate.main([str(self.directory), *extra])

    def operations(self) -> dict:
        content = json.loads((self.directory / "services" / "notes.json").read_text(encoding="utf-8"))
        return {op["id"]: op for op in content["operations"]}

    def coverage(self) -> str:
        return (self.directory / "coverage.md").read_text(encoding="utf-8")

    def close(self) -> None:
        self.temp.cleanup()


class Schemas(unittest.TestCase):
    def test_discovery_schema(self):
        self.assertEqual(generate.discovery_schema({"$ref": "Note"}), {"$ref": "#/components/schemas/Note"})
        self.assertEqual(generate.discovery_schema({"type": "string", "format": "int64"}), {"type": "string", "pattern": "^-?[0-9]+$"})
        self.assertEqual(generate.discovery_schema({"type": "string", "format": "google-datetime"}), {"type": "string", "format": "date-time"})
        self.assertEqual(generate.discovery_schema({"type": "integer", "minimum": "1", "maximum": "250"}), {"type": "integer", "minimum": 1, "maximum": 250})
        self.assertEqual(generate.discovery_schema({"type": "any"}), {})
        self.assertEqual(generate.discovery_schema({"type": "object", "additionalProperties": {"type": "string"}}),
                         {"type": "object", "additionalProperties": {"type": "string"}})

    def test_kind_is_recognized(self):
        converted, kind = generate.read_spec(TEST_DISCOVERY.parent.parent / "tests" / "fixtures" / "discovery" / "test_discovery.json")
        self.assertEqual(kind, "Google Discovery agenda:v1")
        self.assertEqual(converted["servers"], [{"url": "https://api.agenda.lyxal.test/agenda/v1"}])

    def test_root_url_is_required(self):
        document = copy.deepcopy(DOCUMENT)
        del document["rootUrl"]
        with self.assertRaises(generate.GenerateError):
            generate.discovery_to_openapi(document)


class Generation(unittest.TestCase):
    def setUp(self):
        self.workspace = Workspace()
        self.assertEqual(self.workspace.run(), 0)
        self.operations = self.workspace.operations()

    def tearDown(self):
        self.workspace.close()

    def test_names_from_method_identifiers(self):
        self.assertEqual(sorted(self.operations), ["note_create", "note_get", "note_list", "note_permission_delete"])
        self.assertEqual(self.operations["note_list"]["labels"]["en"], "Lists notes")

    def test_inputs_pagination_errors_scopes(self):
        listing = self.operations["note_list"]
        self.assertEqual(listing["pagination"], {"style": "page_token", "param": "pageToken", "next": "/nextPageToken"})
        self.assertEqual(listing["output"], {"pointer": "/notes", "key": "notes", "empty": []})
        self.assertEqual(listing["errors"], {"style": "google"})
        self.assertEqual(listing["scopes"], ["https://auth.notes.lyxal.test/notes"])
        self.assertEqual(listing["input"]["fields"]["labels"]["pipeline"][0]["rule"], "array_of_strings")
        self.assertEqual(listing["input"]["fields"]["page_size"]["pipeline"], [{"rule": "integer", "options": {"min_value": 1, "max_value": 100}}])
        create = self.operations["note_create"]
        self.assertEqual(sorted(create["input"]["fields"]), ["edited", "rank", "size", "title"])
        self.assertEqual(create["input"]["fields"]["size"]["pipeline"][-1], {"rule": "regex", "options": {"pattern": "^-?[0-9]+$"}})
        self.assertEqual(create["input"]["fields"]["edited"]["pipeline"][0]["rule"], "iso8601")

    def test_reserved_expansion(self):
        get = self.operations["note_get"]
        self.assertEqual(get["http"]["path"], ["v2", "notes", "input.notes_id"])
        coverage = self.workspace.coverage()
        self.assertIn("remplacés par flatPath", coverage)
        self.assertIn("{+…} sans flatPath", coverage)
        self.assertIn("paramètres communs de Google (fields) non repris", coverage)
        self.assertIn("écritures sensibles (portées distinctes, désactivables, idempotence) : note_permission_delete", coverage)

    def test_cases_follow_google_errors(self):
        refused = next(self.workspace.cases.glob("*.404.json"))
        case = json.loads(refused.read_text(encoding="utf-8"))
        self.assertEqual(case["response"]["body"]["error"]["status"], "NOT_FOUND")
        listing = json.loads((self.workspace.cases / "note_list.json").read_text(encoding="utf-8"))
        self.assertEqual(listing["request"]["path"], "/notes/v2/notes")
        self.assertEqual(listing["next"], {"pageToken": listing["response"]["body"]["nextPageToken"]})

    def test_revision_change_is_reported(self):
        self.assertEqual(self.workspace.run("--check"), 0)
        document = copy.deepcopy(DOCUMENT)
        document["revision"] = "20261205"
        del document["resources"]["notes"]["resources"]
        (self.workspace.directory / "discovery.json").write_text(json.dumps(document), encoding="utf-8")
        self.assertEqual(self.workspace.run(), 0)
        coverage = self.workspace.coverage()
        self.assertIn("Version `0.2.0` (spécification `20261205`) : rupture", coverage)


FILES = {
    "kind": "discovery#restDescription",
    "id": "files:v1",
    "name": "files",
    "version": "v1",
    "revision": "20261210",
    "title": "Files",
    "rootUrl": "https://files.notes.lyxal.test/",
    "servicePath": "files/v1/",
    "parameters": {"fields": {"type": "string", "location": "query"}},
    "auth": {"oauth2": {"scopes": {
        "https://auth.notes.lyxal.test/files": {"description": "Fichiers"},
        "https://auth.notes.lyxal.test/files.readonly": {"description": "Lecture"},
        "https://auth.notes.lyxal.test/files.metadata.readonly": {"description": "Métadonnées"},
    }}},
    "schemas": {"File": {"id": "File", "type": "object", "properties": {"name": {"type": "string"}}}},
    "resources": {
        "projects": {"resources": {"files": {"methods": {
            "get": {"id": "files.projects.files.get", "path": "projects/{project}/files/{fileId}", "httpMethod": "GET",
                    "description": "Gets a file.", "supportsMediaDownload": True,
                    "parameters": {"project": {"type": "string", "location": "path", "required": True},
                                   "fileId": {"type": "string", "location": "path", "required": True}},
                    "response": {"$ref": "File"},
                    "scopes": ["https://auth.notes.lyxal.test/files", "https://auth.notes.lyxal.test/files.metadata.readonly",
                               "https://auth.notes.lyxal.test/files.readonly"]},
            "create": {"id": "files.projects.files.create", "path": "projects/{project}/files", "httpMethod": "POST",
                       "description": "Creates a file.", "supportsMediaUpload": True,
                       "mediaUpload": {"accept": ["*/*"], "protocols": {"simple": {"multipart": True, "path": "/upload/files/v1/projects/{project}/files"}}},
                       "parameters": {"project": {"type": "string", "location": "path", "required": True}},
                       "request": {"$ref": "File"}, "response": {"$ref": "File"},
                       "scopes": ["https://auth.notes.lyxal.test/files"]},
            "export": {"id": "files.projects.files.export", "path": "projects/{project}/files/{fileId}/export", "httpMethod": "GET",
                       "description": "Exports a file.", "supportsMediaDownload": True,
                       "parameters": {"project": {"type": "string", "location": "path", "required": True},
                                      "fileId": {"type": "string", "location": "path", "required": True}},
                       "scopes": ["https://auth.notes.lyxal.test/files.readonly"]},
        }}}},
    },
}

MULTI_SETTINGS = """[connector]
id = "essai"
version = "0.1.0"
stability = "beta"
categories = ["test"]
base_url = "https://api.notes.lyxal.test"

[source]
path = "discovery"
license = "écrit pour les essais"

[discovery]
common_parameters = ["fields"]
scopes = "one"
media = true
scope_order = ["files.metadata.readonly"]

[discovery.apis.files_v1]
name = "stockage"
name_skip = ["projects"]

[services.files]
notes_v2 = "notes"
files_v1 = "files"

[services.labels.notes]
fr = "Notes"
en = "Notes"

[services.labels.files]
fr = "Fichiers"
en = "Files"

[test]
operation = "notes_note_list"
"""


class MultiDocument(unittest.TestCase):
    """Plusieurs documents Discovery, chacun servi par son hôte (PR V1-3, connecteur google)."""

    def setUp(self):
        self.workspace = Workspace()
        directory = self.workspace.directory
        (directory / "discovery.json").unlink()
        (directory / "discovery").mkdir()
        (directory / "discovery" / "notes_v2.json").write_text(json.dumps(DOCUMENT), encoding="utf-8")
        (directory / "discovery" / "files_v1.json").write_text(json.dumps(FILES), encoding="utf-8")
        (directory / "generate.toml").write_text(MULTI_SETTINGS, encoding="utf-8")
        self.assertEqual(self.workspace.run(), 0)
        content = json.loads((directory / "services" / "files.json").read_text(encoding="utf-8"))
        self.files = {op["id"]: op for op in content["operations"]}
        self.header = json.loads((directory / "connector.json").read_text(encoding="utf-8"))

    def tearDown(self):
        self.workspace.close()

    def test_own_host_and_names(self):
        self.assertEqual(sorted(self.files), ["stockage_file_create", "stockage_file_create_upload", "stockage_file_export",
                                              "stockage_file_get", "stockage_file_get_download"])
        get = self.files["stockage_file_get"]
        self.assertEqual(get["http"]["base_url"], "https://files.notes.lyxal.test/files/v1")
        self.assertEqual(get["http"]["path"], ["projects", "input.project", "files", "input.file_id"])
        self.assertIn("files.notes.lyxal.test", self.header["hosts"]["exact"])
        notes = json.loads((self.workspace.directory / "services" / "notes.json").read_text(encoding="utf-8"))
        self.assertNotIn("base_url", notes["operations"][0]["http"])

    def test_scopes_are_alternatives(self):
        self.assertEqual(self.files["stockage_file_get"]["scopes"], ["https://auth.notes.lyxal.test/files.metadata.readonly"])
        # Contenu : une portée des seules métadonnées ne suffit pas
        self.assertEqual(self.files["stockage_file_get_download"]["scopes"], ["https://auth.notes.lyxal.test/files.readonly"])
        self.assertEqual(self.files["stockage_file_create"]["scopes"], ["https://auth.notes.lyxal.test/files"])

    def test_media_upload_and_download(self):
        upload = self.files["stockage_file_create_upload"]
        self.assertEqual(upload["http"]["base_url"], "https://files.notes.lyxal.test")
        self.assertEqual(upload["http"]["path"], ["upload", "files", "v1", "projects", "input.project", "files"])
        self.assertEqual(upload["http"]["query"]["uploadType"], "multipart")
        self.assertEqual(upload["http"]["body"]["encoder"], "multipart_related")
        self.assertEqual(sorted(upload["input"]["fields"]), ["content_base64", "content_type", "fields", "metadata", "project"])
        download = self.files["stockage_file_get_download"]
        self.assertEqual(download["http"]["query"]["alt"], "media")
        case = json.loads((self.workspace.cases / "stockage_file_get_download.json").read_text(encoding="utf-8"))
        self.assertEqual(case["request"]["host"], "files.notes.lyxal.test")
        self.assertIn("content_base64", case["output"])
        export = json.loads((self.workspace.cases / "stockage_file_export.json").read_text(encoding="utf-8"))
        self.assertIn("content_base64", export["output"])
        self.assertNotIn("alt", self.files["stockage_file_export"]["http"].get("query") or {})

    def test_reproduced_and_unknown_settings_refused(self):
        self.assertEqual(self.workspace.run("--check"), 0)
        settings = MULTI_SETTINGS.replace('name_skip = ["projects"]', 'inconnu = 1')
        (self.workspace.directory / "generate.toml").write_text(settings, encoding="utf-8")
        self.assertNotEqual(self.workspace.run(), 0)


class DiscoveryOrder(unittest.TestCase):
    """Le service Discovery rend ses propriétés dans un ordre tiré à chaque téléchargement."""

    def test_generation_input_and_fingerprint_do_not_depend_on_key_order(self):
        def reversed_keys(node):
            if isinstance(node, dict):
                return {k: reversed_keys(node[k]) for k in reversed(list(node))}
            return [reversed_keys(v) for v in node] if isinstance(node, list) else node

        with tempfile.TemporaryDirectory() as folder:
            one, other = Path(folder) / "a.json", Path(folder) / "b.json"
            one.write_text(json.dumps({**DOCUMENT, "etag": "1"}), encoding="utf-8")
            other.write_text(json.dumps(reversed_keys({**DOCUMENT, "etag": "2"})), encoding="utf-8")
            self.assertEqual(generate.spec_fingerprint(one), generate.spec_fingerprint(other))
            first, second = generate.load_document(one), generate.load_document(other)
            first.pop("etag"), second.pop("etag")
            self.assertEqual(json.dumps(first), json.dumps(second))


class TestDiscovery(unittest.TestCase):
    def test_test_discovery_is_reproduced(self):
        self.assertEqual(generate.main([str(TEST_DISCOVERY), "--check"]), 0)


if __name__ == "__main__":
    unittest.main()

"""Essais de l'entrée Dropbox Stone du générateur de connecteurs (scripts/connect/generate.py,
PR G2).

Lancement : python3 -I scripts/connect/tests/test_stone.py
(CI : job « test » de .github/workflows/ci.yml et scripts/ci/ci_local.sh).
"""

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

TEST_STONE = ROOT / "crates" / "lyxal_connect" / "connectors" / "test_stone"

STONE = '''namespace notes
    "Notes, written for the tests.
    Second line of the description."

alias Title = String(min_length=1, max_length=80)  # commentaire

struct Base
    id String
        "Identifier."

struct Note extends Base
    "A note."
    title Title
    pinned Boolean = false
    size UInt64
    at Timestamp("%Y-%m-%dT%H:%M:%SZ")?
    labels List(String, max_items=10)?
    extra Map(String, Int32)?

    example default
        id = "n1"
        title = "Courses"
        pinned = false

union Color
    red
    green

union Target
    note String
    other*

struct ListArg
    limit UInt32(min_value=1, max_value=100) = 20
    color Color?

struct ListResult
    notes List(Note)
    cursor String
    has_more Boolean

struct ContinueArg
    cursor String

struct CreateArg
    title Title
    target Target?

route list (ListArg, ListResult, Void)
    "Lists notes."
    attrs
        scope = "notes.read"

route list/continue (ContinueArg, ListResult, Void)
    "Continues a list."
    attrs
        scope = "notes.read"

route create:3 (CreateArg, Note, Void)
    "Creates a note with the :field:`title`."
    attrs
        scope = "notes.write"

route ping (Void, Void, Void)
    "Pings."
    attrs
        auth = "noauth"

route export (Void, Void, Void)
    attrs
        style = "download"
        host = "content"
'''

SETTINGS = """[connector]
id = "essai"
version = "0.1.0"
stability = "beta"
categories = ["test"]
base_url = "https://api.notes.lyxal.test/2"

[source]
path = "notes.stone"
license = "écrit pour les essais"

[services.labels.notes]
fr = "Notes"
en = "Notes"

[test]
operation = "notes_list"
"""


class Workspace:
    def __init__(self, stone: str = STONE):
        self.temp = tempfile.TemporaryDirectory()
        self.root = Path(self.temp.name)
        self.directory = self.root / "connectors" / "essai"
        self.directory.mkdir(parents=True)
        self.cases = self.root / "tests" / "fixtures" / "recorded" / "essai"
        (self.directory / "generate.toml").write_text(SETTINGS, encoding="utf-8")
        (self.directory / "notes.stone").write_text(stone, encoding="utf-8")

    def run(self, *extra: str) -> int:
        return generate.main([str(self.directory), *extra])

    def operations(self) -> dict:
        content = json.loads((self.directory / "services" / "notes.json").read_text(encoding="utf-8"))
        return {op["id"]: op for op in content["operations"]}

    def case(self, name: str) -> dict:
        return json.loads((self.cases / f"{name}.json").read_text(encoding="utf-8"))

    def close(self) -> None:
        self.temp.cleanup()


class Reading(unittest.TestCase):
    def test_lines_keep_strings_and_drop_comments(self):
        lines = generate.stone_lines('namespace a\n    "un # pas un commentaire\n    suite"\nalias B = String  # commentaire\n')
        self.assertEqual(lines[0], (0, "namespace a"))
        self.assertEqual(lines[1][0], 4)
        self.assertIn("# pas un commentaire", lines[1][1])
        self.assertEqual(lines[2], (0, "alias B = String"))
        with self.assertRaises(generate.GenerateError):
            generate.stone_lines('namespace a\n    "ouverte\n')

    def test_types_and_routes(self):
        reader = generate.StoneReader()
        reader.read(STONE, "notes.stone")
        space = reader.namespaces["notes"]
        note = space["types"]["Note"]
        self.assertEqual(note["extends"], "Base")
        self.assertEqual(note["examples"]["default"], {"id": "n1", "title": "Courses", "pinned": False})
        pinned = next(m for m in note["members"] if m["name"] == "pinned")
        self.assertEqual((pinned["has_default"], pinned["default"]), (True, False))
        create = next(r for r in space["routes"] if r["name"] == "create")
        self.assertEqual((create["version"], create["attrs"]), (3, {"scope": "notes.write"}))
        converter = generate.StoneConverter(reader, {})
        schema = converter.schema({"name": "Note", "args": [], "options": {}, "nullable": False}, "notes")
        resolved = converter.components["notes.Note"]
        self.assertEqual(schema, {"$ref": "#/components/schemas/notes.Note"})
        self.assertEqual(list(resolved["properties"])[:2], ["id", "title"])
        self.assertEqual(resolved["required"], ["id", "title", "size"])
        self.assertEqual(resolved["properties"]["title"], {"type": "string", "minLength": 1, "maxLength": 80})
        self.assertEqual(resolved["properties"]["size"], {"type": "integer", "minimum": 0})
        self.assertEqual(resolved["properties"]["at"], {"type": "string", "format": "date-time"})
        self.assertEqual(converter.schema({"name": "Color", "args": [], "options": {}, "nullable": False}, "notes"),
                         {"$ref": "#/components/schemas/notes.Color"})
        self.assertEqual(converter.components["notes.Color"], {"type": "string", "enum": ["red", "green"]})
        converter.schema({"name": "Target", "args": [], "options": {}, "nullable": False}, "notes")
        self.assertEqual(converter.components["notes.Target"]["required"], [".tag"])

    def test_example_follows_the_pattern(self):
        spec = generate.Spec({})
        self.assertEqual(generate.synthesize(spec, {"type": "string", "pattern": "^(?:(/(.|[\\r\\n])*)?|id:.*)$"}), "/exemple")
        self.assertEqual(generate.synthesize(spec, {"type": "string", "pattern": "^[0-9]+$"}), "1")
        self.assertEqual(generate.synthesize(spec, {"type": "string", "pattern": "^ex"}), "exemple")
        self.assertEqual(generate.synthesize(spec, {"type": "string", "pattern": "^[A-Za-z0-9._%+-]+@[A-Za-z0-9-][A-Za-z0-9.-]*\\.[A-Za-z]{2,15}$"}),
                         "client@exemple.test")

    def test_list_examples_and_inline_types(self):
        self.assertEqual(generate.stone_example_value(generate.stone_tokens('["a", "b"]')), ["a", "b"])
        self.assertEqual(generate.stone_example_value(generate.stone_tokens("42")), 42)
        self.assertIsNone(generate.stone_example_value(generate.stone_tokens("[default]")))
        reader = generate.StoneReader()
        reader.read('namespace champs\n\nstruct Champ\n    nom String\n    tags List(String)\n'
                    '    type GenreChamp\n        union\n            "Genre du champ"\n            texte\n            nombre\n\n'
                    '    example default\n        nom = "Titre"\n        tags = ["a", "b"]\n        type = texte\n', "champs.stone")
        space = reader.namespaces["champs"]
        self.assertEqual(space["types"]["Champ_GenreChamp"]["kind"], "union")
        self.assertEqual([m["name"] for m in space["types"]["Champ_GenreChamp"]["members"]], ["texte", "nombre"])
        self.assertEqual(space["types"]["Champ"]["examples"]["default"]["tags"], ["a", "b"])
        converter = generate.StoneConverter(reader, {})
        converter.schema({"name": "Champ", "args": [], "options": {}, "nullable": False}, "champs")
        self.assertEqual(converter.components["champs.Champ"]["properties"]["tags"]["type"], "array")

    def test_unknown_definitions_are_refused(self):
        reader = generate.StoneReader()
        with self.assertRaises(generate.GenerateError):
            reader.read("struct A\n    a String\n", "a.stone")
        with self.assertRaises(generate.GenerateError):
            reader.read("namespace a\nservice b\n", "a.stone")


class Generation(unittest.TestCase):
    def setUp(self):
        self.workspace = Workspace()
        self.assertEqual(self.workspace.run(), 0)
        self.operations = self.workspace.operations()

    def tearDown(self):
        self.workspace.close()

    def test_routes_become_post_operations(self):
        self.assertEqual(sorted(self.operations), ["notes_create_v3", "notes_list", "notes_list_continue", "notes_ping"])
        create = self.operations["notes_create_v3"]
        self.assertEqual(create["http"]["path"], ["notes", "create_v3"])
        self.assertEqual(create["effect"], "write")
        self.assertEqual(create["scopes"], ["notes.write"])
        self.assertEqual(create["labels"]["en"], "Creates a note with the title")
        self.assertEqual(create["errors"], {"style": "json_pointer", "code": "/error/.tag"})
        self.assertEqual(self.operations["notes_list"]["effect"], "read")
        ping = self.operations["notes_ping"]
        self.assertEqual(ping["http"], {"method": "POST", "path": ["notes", "ping"], "auth": "none"})
        coverage = (self.workspace.directory / "coverage.md").read_text(encoding="utf-8")
        self.assertIn("| `POST /notes/export` | route download sur l'hôte content", coverage)

    def test_continue_operation(self):
        listing = self.operations["notes_list"]
        expected = {"style": "continue_operation", "next": "/cursor", "has_more": "/has_more", "operation": "notes_list_continue"}
        self.assertEqual(listing["pagination"], expected)
        self.assertEqual(self.operations["notes_list_continue"]["pagination"], expected)
        self.assertEqual(listing["output"], {"pointer": "/notes", "key": "notes"})
        case = self.workspace.case("notes_list")
        self.assertEqual(case["request"]["path"], "/2/notes/list")
        self.assertEqual(case["next"], {"cursor": case["response"]["body"]["cursor"]})
        self.assertTrue(case["response"]["body"]["has_more"])

    def test_inputs_examples_and_errors(self):
        create = self.operations["notes_create_v3"]
        self.assertEqual(create["input"]["fields"]["title"]["pipeline"], [{"rule": "required_string", "options": {"min_length": 1, "max_length": 80}}])
        self.assertEqual(create["input"]["fields"]["target"]["pipeline"][0], {"rule": "is_object"})
        listing = self.operations["notes_list"]
        self.assertEqual(listing["input"]["fields"]["color"]["pipeline"], [{"rule": "enum", "options": {"allowed": ["red", "green"], "case_sensitive": True}}])
        refused = next(self.workspace.cases.glob("*.404.json"))
        case = json.loads(refused.read_text(encoding="utf-8"))
        self.assertEqual(case["response"]["body"], {"error": {".tag": "not_found"}})
        ping = self.workspace.case("notes_ping")
        self.assertNotIn("authorization", ping["request"]["headers"])
        self.assertNotIn("body_json", ping["request"])


class TestStone(unittest.TestCase):
    def test_test_stone_is_reproduced(self):
        self.assertEqual(generate.main([str(TEST_STONE), "--check"]), 0)


if __name__ == "__main__":
    unittest.main()

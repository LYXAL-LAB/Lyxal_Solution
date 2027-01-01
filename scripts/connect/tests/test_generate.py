"""Essais du générateur de connecteurs depuis OpenAPI (scripts/connect/generate.py, plan §6).

Lancement : python3 -I scripts/connect/tests/test_generate.py
(CI : job « test » de .github/workflows/ci.yml et scripts/ci/ci_local.sh).
"""

import contextlib
import copy
import gzip
import importlib.util
import io
import json
import re
import sys
import tempfile
import types
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
SPEC = importlib.util.spec_from_file_location("generate", HERE.parent / "generate.py")
generate = importlib.util.module_from_spec(SPEC)
sys.modules["generate"] = generate
SPEC.loader.exec_module(generate)

TEST_OPENAPI = ROOT / "crates" / "lyxal_connect" / "connectors" / "test_openapi"

MINIMAL = {
    "openapi": "3.0.3",
    "info": {"title": "Essai", "version": "1.0.0"},
    "servers": [{"url": "https://api.essai.lyxal.test/v1"}],
    "components": {"securitySchemes": {"jeton": {"type": "http", "scheme": "bearer"}}},
    "paths": {
        "/v1/widgets": {
            "get": {
                "tags": ["Widgets"],
                "summary": "List widgets",
                "parameters": [{"name": "cursor", "in": "query", "schema": {"type": "string"}}],
                "responses": {"200": {"description": "ok", "content": {"application/json": {"schema": {
                    "type": "object",
                    "properties": {
                        "data": {"type": "array", "items": {"type": "object", "properties": {"id": {"type": "string"}}}},
                        "next_cursor": {"type": "string"},
                    },
                }}}}},
            },
            "post": {
                "tags": ["Widgets"],
                "summary": "Create a widget",
                "requestBody": {"content": {"application/json": {"schema": {
                    "type": "object",
                    "required": ["name"],
                    "properties": {"name": {"type": "string", "maxLength": 80}, "email": {"type": "string", "format": "email"}},
                }}}},
                "responses": {"201": {"description": "ok", "content": {"application/json": {"schema": {
                    "type": "object", "properties": {"id": {"type": "string"}}}}}}},
            },
        },
        "/v1/widgets/{widget_id}": {
            "get": {
                "tags": ["Widgets"],
                "summary": "Get a widget",
                "parameters": [{"name": "widget_id", "in": "path", "required": True, "schema": {"type": "string"}}],
                "responses": {"200": {"description": "ok", "content": {"application/json": {"schema": {
                    "type": "object", "properties": {"id": {"type": "string"}}}}}}},
            },
        },
    },
}

SETTINGS = """[connector]
id = "essai"
version = "0.1.0"
stability = "beta"
categories = ["test"]

[source]
path = "spec.json"
license = "écrite pour les essais"

[services.map]
Widgets = "widgets"

[services.labels.widgets]
fr = "Widgets"
en = "Widgets"

[test]
operation = "widget_list"

[labels_fr]
widget_list = "Lister les widgets"
widget_create = "Créer un widget"
widget_get = "Lire un widget"
"""


class Workspace:
    """Arborescence connectors/<id> et tests/fixtures/recorded/<id> d'un module, en temporaire."""

    def __init__(self, spec: dict, settings: str = SETTINGS):
        self.temp = tempfile.TemporaryDirectory()
        self.root = Path(self.temp.name)
        self.directory = self.root / "connectors" / "essai"
        self.directory.mkdir(parents=True)
        self.cases = self.root / "tests" / "fixtures" / "recorded" / "essai"
        (self.directory / "generate.toml").write_text(settings, encoding="utf-8")
        self.write_spec(spec)

    def write_spec(self, spec: dict) -> None:
        (self.directory / "spec.json").write_text(json.dumps(spec), encoding="utf-8")

    def run(self, *extra: str) -> int:
        return generate.main([str(self.directory), *extra])

    def header(self) -> dict:
        return json.loads((self.directory / "connector.json").read_text(encoding="utf-8"))

    def operations(self) -> dict:
        content = json.loads((self.directory / "services" / "widgets.json").read_text(encoding="utf-8"))
        return {op["id"]: op for op in content["operations"]}

    def close(self) -> None:
        self.temp.cleanup()


class Examples(unittest.TestCase):
    def test_integer_example_beyond_signed_64_bits_is_dropped(self):
        # Lot C7 ter (Ringover : identifiants uint64) : SurrealDB lirait l'entier comme un flottant
        spec = generate.Spec({})
        self.assertEqual(generate.synthesize(spec, {"type": "integer", "format": "uint64", "example": 12345678909876543210}), 1)
        self.assertEqual(generate.synthesize(spec, {"type": "integer", "example": -(2 ** 63) - 1}), 1)
        # Dans l'intervalle : l'exemple est gardé, bornes comprises ; un booléen n'est pas un entier
        self.assertEqual(generate.synthesize(spec, {"type": "integer", "format": "uint64", "example": 1234567890987654321}), 1234567890987654321)
        self.assertEqual(generate.synthesize(spec, {"type": "integer", "example": 2 ** 63 - 1}), 2 ** 63 - 1)
        self.assertEqual(generate.synthesize(spec, {"type": "integer", "example": -(2 ** 63)}), -(2 ** 63))
        self.assertIs(generate.synthesize(spec, {"type": "boolean", "example": True}), True)


class Names(unittest.TestCase):
    def test_snake(self):
        self.assertEqual(generate.snake("listCustomerInvoices"), "list_customer_invoices")
        self.assertEqual(generate.snake("HTTPServer-Config"), "http_server_config")
        self.assertEqual(generate.snake("v2 items"), "v2_items")
        self.assertEqual(generate.snake("2fa"), "n2fa")
        self.assertEqual(generate.snake("ignoreAppointmentIDs"), "ignore_appointment_ids")
        self.assertEqual(generate.snake("addonID"), "addon_id")
        self.assertEqual(generate.snake("IDsList"), "i_ds_list")
        self.assertTrue(generate.is_snake(generate.snake("Some Weird--Name!")))

    def test_derived_name(self):
        segments = generate.path_segments("/v1/customers/{id}", "")
        self.assertEqual(generate.derived_name("get", segments), "customer_get")
        self.assertEqual(generate.derived_name("get", generate.path_segments("/v1/customers", "")), "customer_list")
        self.assertEqual(generate.derived_name("post", generate.path_segments("/v1/customers", "")), "customer_create")
        self.assertEqual(generate.derived_name("patch", segments), "customer_update")
        self.assertEqual(generate.derived_name("delete", segments), "customer_delete")
        action = generate.path_segments("/v1/invoices/{id}/send", "")
        self.assertEqual(generate.derived_name("post", action), "invoice_send")
        self.assertEqual(generate.derived_name("get", generate.path_segments("/v1/categories", "")), "category_list")


class Rules(unittest.TestCase):
    def setUp(self):
        self.ctx = generate.Context(generate.Spec({"components": {"schemas": {"Nom": {"type": "string", "maxLength": 40}}}}))

    def steps(self, schema: dict, name: str = "champ"):
        return generate.pipeline(self.ctx, schema, name, name)

    def test_strings(self):
        self.assertEqual(self.steps({"type": "string", "format": "email"})[0], [{"rule": "email", "options": {"max_length": 254}}])
        self.assertEqual(self.steps({"type": "string", "format": "date-time"})[0],
                         [{"rule": "iso8601", "options": {"allow_fractional_seconds": True}}])
        self.assertEqual(self.steps({"$ref": "#/components/schemas/Nom"})[0],
                         [{"rule": "required_string", "options": {"min_length": 1, "max_length": 40}}])
        steps = self.steps({"type": "string", "pattern": "^[A-Z]+$"})[0]
        self.assertEqual(steps[-1], {"rule": "regex", "options": {"pattern": "^[A-Z]+$"}})

    def test_uuid_text_is_a_missing_core_rule(self):
        steps = self.steps({"type": "string", "format": "uuid"})[0]
        self.assertEqual(steps[0]["rule"], "regex")
        self.assertTrue(any("uuid" in item for item in self.ctx.missing_core))

    def test_identifier_from_name_is_noted(self):
        self.assertEqual(self.steps({"type": "string"}, "siret")[0], [{"rule": "luhn", "options": {"min_length": 14, "max_length": 14}}])
        self.assertIn("inputs", self.ctx.notes)

    def test_numbers_enum_nullable(self):
        self.assertEqual(self.steps({"type": "integer", "minimum": 1, "exclusiveMaximum": 101})[0],
                         [{"rule": "integer", "options": {"min_value": 1, "max_value": 100}}])
        steps, nullable = self.steps({"type": ["string", "null"], "enum": ["a", "b", None]})
        self.assertEqual(steps, [{"rule": "enum", "options": {"allowed": ["a", "b"], "case_sensitive": True}}])
        self.assertTrue(nullable)

    def test_objects_and_arrays(self):
        steps, _ = self.steps({"type": "object", "required": ["a"], "properties": {
            "a": {"type": "boolean"}, "b": {"type": "string", "readOnly": True}}})
        self.assertEqual(steps[0], {"rule": "is_object"})
        self.assertEqual(steps[1]["rule"], "object")
        self.assertEqual(steps[1]["options"]["schema"], {"fields": {"a": {"pipeline": [{"rule": "boolean"}], "required": True}},
                                                         "unknown_keys": "reject"})
        # Propriétés toutes en lecture seule : jamais un schéma sans champ (refusé par lyxal_core)
        steps, _ = self.steps({"type": "object", "properties": {"b": {"type": "string", "readOnly": True}}})
        self.assertEqual(steps, [{"rule": "is_object"}, {"rule": "max_serialized_length", "options": {"max_length": generate.MAX_SERIALIZED}}])
        self.assertIn("inputs", self.ctx.notes)
        steps, _ = self.steps({"type": "array", "maxItems": 5, "items": {"type": "string"}})
        self.assertEqual(steps, [{"rule": "array_of_strings", "options": {"allow_empty": True}},
                                 {"rule": "array_length", "options": {"max_length": 5}}])


class Reading(unittest.TestCase):
    def test_swagger_is_converted(self):
        swagger = {
            "swagger": "2.0",
            "info": {"title": "Ancien", "version": "1"},
            "host": "api.ancien.lyxal.test",
            "basePath": "/v2",
            "securityDefinitions": {"cle": {"type": "apiKey", "in": "header", "name": "X-Api-Key"}},
            "definitions": {"Item": {"type": "object", "properties": {"id": {"type": "string"}}}},
            "paths": {"/items": {"get": {"parameters": [{"name": "limit", "in": "query", "type": "integer"}],
                                         "responses": {"200": {"description": "ok", "schema": {"$ref": "#/definitions/Item"}}}}}},
        }
        converted = generate.swagger_to_openapi(swagger)
        self.assertEqual(converted["servers"], [{"url": "https://api.ancien.lyxal.test/v2"}])
        self.assertEqual(converted["components"]["securitySchemes"]["cle"], {"type": "apiKey", "in": "header", "name": "X-Api-Key"})
        response = converted["paths"]["/items"]["get"]["responses"]["200"]
        self.assertEqual(response["content"]["application/json"]["schema"], {"$ref": "#/components/schemas/Item"})
        self.assertEqual(converted["paths"]["/items"]["get"]["parameters"][0]["schema"], {"type": "integer"})

    def test_swagger_reusable_parameters_are_resolved(self):
        swagger = {
            "swagger": "2.0",
            "info": {"title": "Ancien", "version": "1"},
            "host": "api.ancien.lyxal.test",
            "securityDefinitions": {"cle": {"type": "apiKey", "in": "header", "name": "X-Api-Key"}},
            "parameters": {
                "Corps": {"name": "corps", "in": "body", "required": True, "schema": {"$ref": "#/definitions/Item"}},
                "Limite": {"name": "limit", "in": "query", "type": "integer"},
            },
            "definitions": {"Item": {"type": "object", "properties": {"id": {"type": "string"}}}},
            "paths": {"/items": {"post": {"parameters": [{"$ref": "#/parameters/Corps"}, {"$ref": "#/parameters/Limite"}],
                                          "responses": {"201": {"description": "ok"}}}}},
        }
        converted = generate.swagger_to_openapi(swagger)
        post = converted["paths"]["/items"]["post"]
        self.assertEqual(post["requestBody"], {"content": {"application/json": {"schema": {"$ref": "#/components/schemas/Item"}}}, "required": True})
        self.assertEqual(post["parameters"], [{"name": "limit", "in": "query", "schema": {"type": "integer"}}])
        self.assertEqual(converted["components"]["parameters"], {"Limite": {"name": "limit", "in": "query", "schema": {"type": "integer"}}})
        # Sans « security » en tête, aucune opération n'est réputée sans authentification.
        self.assertNotIn("security", converted)

    def test_swagger_form_fields_become_a_json_body(self):
        """[source] form_json (lot P6, Mapotempo) : noms à crochets en objets et listes."""
        fields = [("ref", "string", True), ("ids[]", "array", False), ("planning[date]", "string", True),
                  ("quantities[][quantity]", "array", False), ("quantities[][unit_id]", "integer", False), ("image", "file", False)]
        form = [{"name": n, "in": "formData", "type": k, "required": r, **({"items": {"type": "integer"}} if k == "array" else {})} for n, k, r in fields]
        swagger = {"swagger": "2.0", "info": {"title": "Grape", "version": "1"}, "host": "api.grape.lyxal.test", "consumes": ["application/json"],
                   "paths": {"/items": {"post": {"parameters": form, "responses": {"201": {"description": "ok"}}},
                                        "get": {"parameters": [form[0], {"name": "ids[]", "in": "query", "type": "array", "items": {"type": "integer"}}],
                                                "responses": {"200": {"description": "ok"}}}}}}
        path = generate.swagger_to_openapi(swagger, form_json=True)["paths"]["/items"]
        schema = path["post"]["requestBody"]["content"]["application/json"]["schema"]
        self.assertEqual(sorted(schema["properties"]), ["ids", "planning", "quantities", "ref"])
        self.assertEqual(schema["required"], ["ref"])
        self.assertEqual(schema["properties"]["ids"], {"type": "array", "items": {"type": "integer"}})
        self.assertEqual(schema["properties"]["planning"], {"type": "object", "properties": {"date": {"type": "string"}}, "required": ["date"]})
        self.assertEqual(schema["properties"]["quantities"]["items"]["properties"], {"quantity": {"type": "integer"}, "unit_id": {"type": "integer"}})
        # Un GET n'a pas de corps : paramètres de requête ; un nom qui finit par « [] » est répété
        self.assertNotIn("requestBody", path["get"])
        self.assertEqual([(p["name"], p["in"], p.get("explode")) for p in path["get"]["parameters"]], [("ref", "query", None), ("ids[]", "query", True)])
        with self.assertRaises(generate.GenerateError):
            generate.swagger_to_openapi({**swagger, "consumes": ["multipart/form-data"]}, form_json=True)

    def test_openapi_with_the_shape_of_swagger_is_repaired(self):
        """Description qui s'annonce OpenAPI 3.0 à la forme de Swagger 2.0 (lot P6, Yuman)."""
        document = {
            "openapi": "3.0.0", "info": {"title": "Mêlée", "version": "1"}, "host": "api.melee.lyxal.test", "basePath": "/v1", "schemes": ["https"],
            "components": {"schemas": {"Item": {"type": "object", "properties": {"prix": {"type": "float"}, "tags": {"type": "array", "items": [{"type": "string"}]}}}}},
            "paths": {"/items/{id}": {
                "get": {"parameters": [{"name": "ID", "in": "path", "required": True, "type": "object", "example": 12}, {"name": "body", "in": "body", "schema": {"type": "object"}}],
                        "responses": {"200": {"description": "ok", "schema": {"$ref": "#/components/schemas/Item"}}}},
                "delete": {"responses": {"204": {"description": "ok"}}}}},
        }
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / "spec.json"
            path.write_text(json.dumps(document), encoding="utf-8")
            converted, form = generate.read_spec(path)
        self.assertIn("à la forme de Swagger 2.0", form)
        self.assertEqual(converted["servers"], [{"url": "https://api.melee.lyxal.test/v1"}])
        item = converted["paths"]["/items/{id}"]
        for method in ("get", "delete"):
            self.assertEqual([(p["name"], p["in"], p["schema"]["type"]) for p in item[method]["parameters"]], [("id", "path", "integer")])
        self.assertNotIn("requestBody", item["get"])
        properties = converted["components"]["schemas"]["Item"]["properties"]
        self.assertEqual((properties["prix"]["type"], properties["tags"]["items"]), ("number", {"type": "string"}))

    def test_yaml_description(self):
        try:
            import yaml  # noqa: F401
        except ImportError:
            self.skipTest("PyYAML absent : les descriptions YAML sont refusées avec un message")
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / "spec.yaml"
            path.write_text("openapi: 3.1.0\ninfo:\n  title: Essai\n  version: '1'\npaths: {}\n", encoding="utf-8")
            self.assertEqual(generate.load_document(path)["info"]["title"], "Essai")


class Pages(unittest.TestCase):
    def test_expected_next(self):
        self.assertEqual(generate.expected_next({"style": "cursor_param", "param": "cursor", "next": "/next"},
                                                {"next": "c2"}, {}, None, {}), {"cursor": "c2"})
        self.assertIsNone(generate.expected_next({"style": "cursor_param", "param": "cursor", "next": "/next"},
                                                 {"next": ""}, {}, None, {}))
        # Curseur rendu dans un en-tête (next_header)
        header = {"style": "cursor_param", "param": "cursor", "next_header": "x-cursor-next"}
        self.assertEqual(generate.expected_next(header, [1], {"x-cursor-next": "c2"}, None, {}), {"cursor": "c2"})
        self.assertIsNone(generate.expected_next(header, [1], {}, None, {}))
        link = '<https://api.essai.lyxal.test/v1/items?page=2>; rel="next"'
        self.assertEqual(generate.expected_next({"style": "link_header"}, {}, {"link": link}, None, {}),
                         {"url": "https://api.essai.lyxal.test/v1/items?page=2"})
        offset = {"style": "offset_limit", "param": "offset", "items": "/items", "size": "input.limit"}
        self.assertEqual(generate.expected_next(offset, {"items": [1, 2]}, {}, None, {"limit": 2}), {"offset": 2})
        self.assertIsNone(generate.expected_next(offset, {"items": [1]}, {}, None, {"limit": 2}))
        # Départ donné en entrée : gardé pour la page suivante
        bound = {"offset": "offset", "limit": "limit"}
        self.assertEqual(generate.expected_next(offset, {"items": [1, 2]}, {}, None, {"limit": 2, "offset": 50}, bound),
                         {"offset": 52})
        self.assertEqual(generate.expected_next(offset, {"items": [1, 2]}, {}, None, {"limit": 2}, bound), {"offset": 2})
        page = {"style": "page_number", "param": "page", "items": "/items", "start": 0}
        self.assertEqual(generate.expected_next(page, {"items": [1]}, {}, None, {"page_index": 7}, {"page": "page_index"}),
                         {"page": 8})

    def test_expected_next_in_the_body_or_tied(self):
        # Page suivante posée dans le corps (field) et curseur à deux paramètres (tie), lot F8
        page = {"style": "page_number", "field": "pageNumber", "items": "/items", "size": 2, "total": "/total"}
        body = {"items": [1, 2], "total": 9}
        self.assertEqual(generate.expected_next(page, body, {}, None, {}), {"pageNumber": 2})
        self.assertEqual(generate.expected_next(page, body, {}, None, {"page": 4}, {"pageNumber": "page"}), {"pageNumber": 5})
        rank = {"style": "body_cursor", "field": "offset", "next": "/nextOffset", "has_more": "/more", "increasing": True}
        self.assertEqual(generate.expected_next(rank, {"nextOffset": 20, "more": True}, {}, None, {}), {"offset": 20})
        self.assertIsNone(generate.expected_next(rank, {"nextOffset": 20, "more": True}, {}, None, {"from": 20}, {"offset": "from"}))
        tied = {"style": "cursor_param", "param": "start", "next": "/rows/-1/date", "tie": {"param": "start_id", "next": "/rows/-1/id"}}
        self.assertEqual(generate.expected_next(tied, {"rows": [{"date": 5, "id": "a"}]}, {}, None, {}), {"start": "5", "start_id": "a"})
        self.assertIsNone(generate.expected_next(tied, {"rows": []}, {}, None, {}))

    def test_expected_next_by_total(self):
        # Pages comptées : suite tant que les pages lues restent sous le total
        page = {"style": "page_number", "param": "page", "size": "input.page_size", "total": "/meta/total"}
        body = lambda total: {"data": [1, 2], "meta": {"total": total}}
        self.assertEqual(generate.expected_next(page, body(5), {}, [1, 2], {"page_size": 2}), {"page": 2})
        self.assertIsNone(generate.expected_next(page, body(2), {}, [1, 2], {"page_size": 2}))
        bound = {"page": "page", "pageSize": "page_size"}
        self.assertEqual(generate.expected_next(page, body(5), {}, [1, 2], {"page_size": 2, "page": 2}, bound), {"page": 3})
        self.assertIsNone(generate.expected_next(page, body(5), {}, [1, 2], {"page_size": 2, "page": 3}, bound))
        # Total absent ou taille inconnue : aucune suite
        self.assertIsNone(generate.expected_next(page, {"data": [1, 2]}, {}, [1, 2], {"page_size": 2}))
        self.assertIsNone(generate.expected_next(page, body(5), {}, [1, 2], {}))
        # Décalage : éléments lus comparés au total, sans taille
        steps = {"style": "offset_limit", "param": "offset", "size": 100, "total": "/meta/total", "step_by_size": True}
        self.assertEqual(generate.expected_next(steps, {"data": [], "meta": {"total": 101}}, {}, [], {}), {"offset": 100})
        self.assertIsNone(generate.expected_next(steps, {"data": [1], "meta": {"total": 100}}, {}, [], {}))
        offset = {"style": "offset_limit", "param": "offset", "total": "/meta/total"}
        self.assertEqual(generate.expected_next(offset, body(5), {}, [1, 2], {}), {"offset": 2})
        self.assertIsNone(generate.expected_next(offset, body(4), {}, [1, 2], {"offset": 2}, {"offset": "offset"}))
        self.assertIsNone(generate.expected_next(offset, {"data": [], "meta": {"total": 5}}, {}, [], {}))

    def test_expected_next_stops_on_an_empty_page(self):
        token = {"style": "cursor_param", "param": "token", "next": "/token", "stop_on_empty": True}
        self.assertEqual(generate.expected_next(token, {"token": "t2"}, {}, [1], {}), {"token": "t2"})
        self.assertIsNone(generate.expected_next(token, {"token": "t2"}, {}, [], {}))
        self.assertIsNone(generate.expected_next(token, {"token": "t2"}, {}, None, {}))
        listed = dict(token, items="/rows")
        self.assertIsNone(generate.expected_next(listed, {"token": "t2", "rows": []}, {}, [1], {}))
        self.assertEqual(generate.expected_next(listed, {"token": "t2", "rows": [1]}, {}, [], {}), {"token": "t2"})

    def test_expected_next_address(self):
        style = {"style": "next_url", "next": "/next"}
        self.assertEqual(generate.expected_next(style, {"next": "https://api.essai.lyxal.test/p2"}, {}, None, {}),
                         {"url": "https://api.essai.lyxal.test/p2"})
        # Adresse relative à l'adresse de base : rendue telle quelle (complétée par le transport)
        self.assertEqual(generate.expected_next(style, {"next": "/v1/widgets?after=w1"}, {}, None, {}),
                         {"url": "/v1/widgets?after=w1"})
        # Mot nu (« null » d'un exemple) : aucune suite
        self.assertIsNone(generate.expected_next(style, {"next": "null"}, {}, None, {}))
        self.assertIsNone(generate.expected_next(style, {"next": None}, {}, None, {}))

    def test_texts(self):
        self.assertEqual(generate.as_text(True), "true")
        self.assertEqual(generate.as_text(3), "3")
        self.assertEqual(generate.as_text([1, None, False]), ["1", "false"])


class Generation(unittest.TestCase):
    def setUp(self):
        self.workspace = Workspace(MINIMAL)

    def tearDown(self):
        self.workspace.close()

    def test_first_generation_is_reproducible(self):
        self.assertEqual(self.workspace.run(), 0)
        header = self.workspace.header()
        self.assertEqual(header["version"], "0.1.0")
        operations = self.workspace.operations()
        self.assertEqual(sorted(operations), ["widget_create", "widget_get", "widget_list"])
        self.assertEqual(operations["widget_list"]["labels"]["fr"], "Lister les widgets")
        self.assertEqual(operations["widget_create"]["effect"], "write")
        self.assertEqual(operations["widget_list"]["pagination"]["style"], "cursor_param")
        cases = sorted(p.name for p in self.workspace.cases.glob("*.json"))
        self.assertIn("widget_get.json", cases)
        self.assertIn("widget_create.json", cases)
        self.assertEqual(self.workspace.run("--check"), 0)
        settings = (self.workspace.directory / "generate.toml").read_text(encoding="utf-8")
        self.assertIn('"GET /v1/widgets/{widget_id}" = "widget_get"', settings)

    def test_expected_request_is_computed_independently(self):
        self.workspace.run()
        case = json.loads((self.workspace.cases / "widget_get.json").read_text(encoding="utf-8"))
        request = case["request"]
        self.assertEqual(request["method"], "GET")
        self.assertEqual(request["path"], "/v1/widgets/" + case["input"]["widget_id"])
        serialized = json.dumps(case)
        for pattern in ("sk_live_", "ghp_", "xoxb-", "AKIA"):
            self.assertNotIn(pattern, serialized)

    def test_fixed_headers_and_imposed_effect(self):
        settings = SETTINGS.replace("[test]", '[headers]\nEssai-Version = "2026-12-01"\n\n[effects]\n"POST /v1/widgets" = "read"\n\n[test]')
        workspace = Workspace(MINIMAL, settings)
        try:
            self.assertEqual(workspace.run(), 0)
            operations = workspace.operations()
            self.assertEqual(operations["widget_get"]["http"]["headers"], {"essai-version": "2026-12-01"})
            self.assertEqual(operations["widget_create"]["effect"], "read")
            case = json.loads((workspace.cases / "widget_get.json").read_text(encoding="utf-8"))
            self.assertEqual(case["request"]["headers"]["essai-version"], "2026-12-01")
            coverage = (workspace.directory / "coverage.md").read_text(encoding="utf-8")
            self.assertIn("POST /v1/widgets : effet read imposé par les réglages", coverage)
        finally:
            workspace.close()
        for bad in ('[headers]\nAuthorization = "x"\n', '[headers]\nEssai = "input.x"\n', '[effects]\n"POST /v1/widgets" = "lecture"\n'):
            workspace = Workspace(MINIMAL, SETTINGS.replace("[test]", bad + "\n[test]"))
            try:
                self.assertNotEqual(workspace.run(), 0, bad)
            finally:
                workspace.close()

    def test_case_inputs_from_settings_and_mixed_unions(self):
        spec = copy.deepcopy(MINIMAL)
        schema = spec["paths"]["/v1/widgets"]["post"]["requestBody"]["content"]["application/json"]["schema"]
        schema["properties"]["public"] = {"oneOf": [{"type": "boolean"}, {"type": "string", "enum": ["true", "false"]}]}
        schema["properties"]["shape"] = {"oneOf": [{"type": "object", "properties": {"a": {"type": "string"}}},
                                                   {"type": "object", "properties": {"b": {"type": "string"}}}]}
        settings = SETTINGS.replace("[test]", '[cases.input.widget_create]\nname = "Roue"\n\n[test]')
        workspace = Workspace(spec, settings)
        try:
            self.assertEqual(workspace.run(), 0)
            fields = workspace.operations()["widget_create"]["input"]["fields"]
            self.assertEqual(fields["public"]["pipeline"], [{"rule": "allowed_types", "options": {"allowed_types": ["bool", "string"]}}])
            self.assertEqual(fields["shape"]["pipeline"], [{"rule": "max_serialized_length", "options": {"max_length": generate.MAX_SERIALIZED}}])
            case = json.loads((workspace.cases / "widget_create.json").read_text(encoding="utf-8"))
            self.assertEqual(case["input"]["name"], "Roue")
            coverage = (workspace.directory / "coverage.md").read_text(encoding="utf-8")
            self.assertIn("widget_create : entrées du cas fixées par les réglages (name)", coverage)
        finally:
            workspace.close()
        workspace = Workspace(MINIMAL, SETTINGS.replace("[test]", '[cases.input.widget_absent]\nname = "x"\n\n[test]'))
        try:
            self.assertNotEqual(workspace.run(), 0)
        finally:
            workspace.close()

    def test_token_like_examples_are_replaced(self):
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/widgets/{widget_id}"]["get"]["parameters"][0]["example"] = "ghp_" + "0" * 36
        spec["paths"]["/v1/widgets/{widget_id}"]["get"]["responses"]["200"]["content"]["application/json"]["example"] = {
            "id": "w1", "token": "github_pat_" + "A" * 20, "nested": ["ntn_" + "1" * 10]}
        workspace = Workspace(spec, SETTINGS.replace("[test]", '[secrets]\nredact = ["token"]\n\n[test]'))
        try:
            self.assertEqual(workspace.run(), 0)
            case = json.loads((workspace.cases / "widget_get.json").read_text(encoding="utf-8"))
            self.assertEqual(case["input"]["widget_id"], generate.TOKEN_STAND_IN)
            self.assertEqual(case["request"]["path"], "/v1/widgets/" + generate.TOKEN_STAND_IN)
            self.assertEqual(case["response"]["body"], {"id": "w1", "token": generate.TOKEN_STAND_IN, "nested": [generate.TOKEN_STAND_IN]})
            serialized = json.dumps(case)
            for prefix in generate.TOKEN_PREFIXES:
                self.assertNotIn(prefix, serialized)
        finally:
            workspace.close()

    def test_unauthenticated_operation_expects_no_credential(self):
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/widgets/{widget_id}"]["get"]["security"] = []
        workspace = Workspace(spec)
        try:
            self.assertEqual(workspace.run(), 0)
            self.assertEqual(workspace.operations()["widget_get"]["http"]["auth"], "none")
            case = json.loads((workspace.cases / "widget_get.json").read_text(encoding="utf-8"))
            self.assertNotIn("authorization", case["request"]["headers"])
            listed = json.loads((workspace.cases / "widget_list.json").read_text(encoding="utf-8"))
            self.assertIn("authorization", listed["request"]["headers"])
        finally:
            workspace.close()

    def test_name_collision_gets_a_valid_suffix(self):
        spec = copy.deepcopy(MINIMAL)
        item = spec["paths"]["/v1/widgets/{widget_id}"]
        for method in ("put", "patch"):
            item[method] = {"tags": ["Widgets"], "summary": "Update a widget", "parameters": item["get"]["parameters"],
                            "responses": {"200": {"description": "ok", "content": {"application/json": {"schema": {
                                "type": "object", "properties": {"id": {"type": "string"}}}}}}}}
        workspace = Workspace(spec, SETTINGS + 'widget_update = "Modifier un widget"\nwidget_update_alt2 = "Modifier un widget"\n')
        try:
            self.assertEqual(workspace.run(), 0)
            names = sorted(workspace.operations())
            self.assertIn("widget_update", names)
            self.assertIn("widget_update_alt2", names)
        finally:
            workspace.close()

    def test_untranslated_label_is_a_placeholder(self):
        settings = SETTINGS.replace('widget_get = "Lire un widget"\n', "")
        workspace = Workspace(MINIMAL, settings)
        try:
            workspace.run()
            self.assertTrue(workspace.operations()["widget_get"]["labels"]["fr"].startswith("(à traduire)"))
            coverage = (workspace.directory / "coverage.md").read_text(encoding="utf-8")
            self.assertIn("- [ ] `labels_fr`", coverage)
        finally:
            workspace.close()

    def test_addition_is_a_patch_and_names_stay(self):
        self.workspace.run()
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/widgets/{widget_id}"]["delete"] = {
            "tags": ["Widgets"], "summary": "Delete a widget",
            "parameters": [{"name": "widget_id", "in": "path", "required": True, "schema": {"type": "string"}}],
            "responses": {"204": {"description": "ok"}},
        }
        self.workspace.write_spec(spec)
        self.assertEqual(self.workspace.run("--check"), 1)
        self.assertEqual(self.workspace.run(), 0)
        self.assertEqual(self.workspace.header()["version"], "0.1.1")
        self.assertIn("widget_delete", self.workspace.operations())
        self.assertIn("widget_get", self.workspace.operations())
        coverage = (self.workspace.directory / "coverage.md").read_text(encoding="utf-8")
        self.assertIn("Ajoutées : `widget_delete`", coverage)
        self.assertIn('"DELETE /v1/widgets/{widget_id}" = "widget_delete"',
                      (self.workspace.directory / "generate.toml").read_text(encoding="utf-8"))

    def test_names_table_wins_and_rename_is_breaking(self):
        self.workspace.run()
        path = self.workspace.directory / "generate.toml"
        path.write_text(path.read_text(encoding="utf-8").replace('= "widget_get"', '= "widget_read"'), encoding="utf-8")
        self.assertEqual(self.workspace.run(), 0)
        self.assertIn("widget_read", self.workspace.operations())
        self.assertNotIn("widget_get", self.workspace.operations())
        self.assertEqual(self.workspace.header()["version"], "0.2.0")
        self.assertTrue((self.workspace.cases / "widget_read.json").exists())
        self.assertFalse((self.workspace.cases / "widget_get.json").exists())

    def test_removal_is_breaking_and_checked_boxes_are_kept(self):
        self.workspace.run()
        coverage = self.workspace.directory / "coverage.md"
        text = coverage.read_text(encoding="utf-8")
        self.assertIn("- [ ] ", text)
        coverage.write_text(text.replace("- [ ] ", "- [x] "), encoding="utf-8")
        self.assertEqual(self.workspace.run("--check"), 0)
        spec = copy.deepcopy(MINIMAL)
        del spec["paths"]["/v1/widgets/{widget_id}"]
        self.workspace.write_spec(spec)
        self.assertEqual(self.workspace.run(), 0)
        self.assertEqual(self.workspace.header()["version"], "0.2.0")
        self.assertNotIn("widget_get", self.workspace.operations())
        self.assertFalse((self.workspace.cases / "widget_get.json").exists())
        text = coverage.read_text(encoding="utf-8")
        self.assertIn("Retirées : `widget_get`", text)
        self.assertIn("- [x] `auth`", text)

    def test_missing_spec_is_reported_apart(self):
        (self.workspace.directory / "spec.json").unlink()
        self.assertEqual(self.workspace.run("--check"), 3)


class SeveralFiles(unittest.TestCase):
    """API décrite en plusieurs fichiers (HubSpot, PR B2) et règles ajoutées en PR B2."""

    def description(self, path: str, title: str) -> dict:
        return {
            "openapi": "3.0.3",
            "info": {"title": title, "version": "2026-09"},
            "servers": [{"url": "https://api.essai.lyxal.test"}],
            "components": {
                "securitySchemes": {"oauth": {"type": "oauth2", "flows": {"authorizationCode": {
                    "authorizationUrl": "https://essai.lyxal.test/autoriser", "tokenUrl": "https://api.essai.lyxal.test/jeton",
                    "scopes": {f"{title}.read": "lecture"}}}}},
                "schemas": {"Item": {"type": "object", "properties": {"id": {"type": "string"}}}},
            },
            "security": [{"oauth": [f"{title}.read"]}],
            "paths": {path: {"get": {"summary": f"List {title}", "responses": {"200": {"description": "ok", "content": {
                "application/json": {"schema": {"$ref": "#/components/schemas/Item"}}}}}}}},
        }

    def test_descriptions_are_merged_with_prefixed_components(self):
        with tempfile.TemporaryDirectory() as temp:
            folder = Path(temp)
            (folder / "crm_widgets.json").write_text(json.dumps(self.description("/crm/widgets/2026-09", "widgets")), encoding="utf-8")
            (folder / "crm_gadgets.json").write_text(json.dumps(self.description("/crm/gadgets/2026-09", "gadgets")), encoding="utf-8")
            document, kind = generate.read_spec(folder)
            self.assertEqual(kind, "OpenAPI en 2 fichiers")
            self.assertEqual(sorted(document["components"]["schemas"]), ["crm_gadgets__Item", "crm_widgets__Item"])
            operation = document["paths"]["/crm/widgets/2026-09"]["get"]
            self.assertEqual(operation["x-lyxal-file"], "crm_widgets.json")
            schema = operation["responses"]["200"]["content"]["application/json"]["schema"]
            self.assertEqual(schema, {"$ref": "#/components/schemas/crm_widgets__Item"})
            scopes = document["components"]["securitySchemes"]["oauth"]["flows"]["authorizationCode"]["scopes"]
            self.assertEqual(sorted(scopes), ["gadgets.read", "widgets.read"])
            other = self.description("/crm/widgets/2026-09", "widgets")
            other["servers"] = [{"url": "https://ailleurs.lyxal.test"}]
            (folder / "zz.json").write_text(json.dumps(other), encoding="utf-8")
            with self.assertRaises(generate.GenerateError):
                generate.read_spec(folder)

    def test_operation_server_matching_address_labels_is_not_an_own_base(self):
        generator = generate.Generator.__new__(generate.Generator)
        generator.base = "https://{environment}.essai.lyxal.test/v1"
        self.assertIsNone(generator.operation_base({"servers": [{"url": "https://bac-a-sable.essai.lyxal.test/v1"}]}))
        self.assertEqual(
            generator.operation_base({"servers": [{"url": "https://ailleurs.lyxal.test/v1"}]}),
            "https://ailleurs.lyxal.test/v1",
        )
        generator.base = "https://api.essai.lyxal.test/v1"
        self.assertIsNone(generator.operation_base({"servers": [{"url": "https://api.essai.lyxal.test/v2"}]}))
        self.assertEqual(
            generator.operation_base({"servers": [{"url": "https://apixessai.lyxal.test"}]}),
            "https://apixessai.lyxal.test",
        )

    def test_closed_choice_of_hosts_is_the_connector_own_base(self):
        # Lot M4 : {region.api} occupe tout l'hôte ; les hôtes viennent de l'étiquette
        generator = generate.Generator.__new__(generate.Generator)
        generator.base = "https://{region.api}/v1"
        generator.settings = {"cases": {"config": {"region": "au"}}}
        generator.host_choices = {"region": {"au": {"api": "api.essai.lyxal.com.test"}, "eu": {"api": "api.eu.essai.lyxal.test"}}}
        generator.host_defaults = {"region": None}
        for host in ("api.essai.lyxal.com.test", "api.eu.essai.lyxal.test"):
            self.assertIsNone(generator.operation_base({"servers": [{"url": f"https://{host}/v1"}]}))
        self.assertEqual(generator.operation_base({"servers": [{"url": "https://envois.essai.lyxal.test/v1"}]}), "https://envois.essai.lyxal.test/v1")
        self.assertEqual(generator.case_base(), "https://api.essai.lyxal.com.test/v1")
        # Valeur par défaut quand le cas n'en donne pas ; ni valeur ni défaut : arrêt
        generator.settings = {}
        with self.assertRaises(generate.GenerateError):
            generator.case_base()
        generator.host_defaults = {"region": "eu"}
        self.assertEqual(generator.case_base(), "https://api.eu.essai.lyxal.test/v1")
        # Adresse propre à une opération, au même choix d'hôtes (API Track de Customer.io, lot P12)
        self.assertEqual(generator.case_host({"base": "https://{region.api}/autre"}), "api.eu.essai.lyxal.test")

    def test_a_closed_choice_may_follow_an_account_label(self):
        generator = generate.Generator.__new__(generate.Generator)
        generator.base = "https://{account}.{environment.domain}/v1"
        generator.settings = {"cases": {"config": {"account": "atelier"}}}
        generator.host_choices = {"environment": {"production": {"domain": "essai.lyxal.test"}, "test": {"domain": "essai-test.lyxal.test"}}}
        generator.host_defaults = {"environment": "production"}
        self.assertEqual(generator.case_base(), "https://{account}.essai.lyxal.test/v1")
        for host in ("atelier.essai.lyxal.test", "atelier.essai-test.lyxal.test"):
            self.assertIsNone(generator.operation_base({"servers": [{"url": f"https://{host}/v1"}]}))
        for host in ("essai.lyxal.test", "a.b.essai.lyxal.test", "atelier.autre.lyxal.test"):
            self.assertEqual(generator.operation_base({"servers": [{"url": f"https://{host}/v1"}]}), f"https://{host}/v1")

    def test_headers_kept_to_the_test_host_follow_the_case(self):
        generator = generate.Generator.__new__(generate.Generator)
        generator.base = "https://{environment.api}/v2"
        generator.host_choices = {"environment": {"production": {"api": "api.essai.lyxal.test"}, "sandbox": {"api": "bac.essai.lyxal.test"}}}
        generator.host_defaults = {"environment": "production"}
        auth = {"kind": "composite_key", "parts": ["cle", "bac"], "headers": [
            {"name": "authorization", "template": "{cle}"},
            {"name": "x-bac", "template": "{bac}", "hosts": ["bac.essai.lyxal.test"]}]}
        generator.settings = {}
        self.assertEqual(sorted(generator.joined_headers(auth, generator.case_host({}))), ["authorization"])
        generator.settings = {"cases": {"config": {"environment": "sandbox"}}}
        self.assertEqual(sorted(generator.joined_headers(auth, generator.case_host({}))), ["authorization", "x-bac"])

    def test_hosts_of_a_closed_choice_are_exact_hosts(self):
        settings = SETTINGS.replace('categories = ["test"]', 'categories = ["test"]\nbase_url = "https://{region.api}/v1"')
        settings = settings.replace("[test]", '[cases]\nconfig = { region = "eu" }\n\n[test]')
        workspace = Workspace(copy.deepcopy(MINIMAL), settings)
        try:
            label = {"source": "config", "hosts": {"eu": {"api": "api.eu.essai.lyxal.test"}, "us": {"api": "api.essai.lyxal.test"}}}
            (workspace.directory / "connector.json").write_text(json.dumps({"version": "0.1.0", "address_labels": {"region": label}}), encoding="utf-8")
            self.assertEqual(workspace.run(), 0)
            header = workspace.header()
            self.assertEqual(header["hosts"], {"exact": ["api.essai.lyxal.test", "api.eu.essai.lyxal.test"], "suffixes": []})
            self.assertEqual((header["base_url"], header["address_labels"]), ("https://{region.api}/v1", {"region": label}))
        finally:
            workspace.close()

    def test_dated_version_segments_are_not_names(self):
        self.assertEqual(generate.derived_name("get", [("lit", "crm"), ("lit", "widgets"), ("lit", "2026-09")]), "crm_widget_list")
        self.assertEqual(generate.derived_name("get", [("lit", "widgets"), ("lit", "2027-03-beta"), ("param", "id")]), "widget_get")

    def test_service_is_chosen_by_source_file(self):
        generator = generate.Generator.__new__(generate.Generator)
        generator.settings = {"services": {"files": {"crm_widgets": "widgets"}, "map": {"Autre": "autre"}}}
        chosen = types.SimpleNamespace(path="/crm/widgets", raw={"x-lyxal-file": "crm_widgets.json"}, tags=["Autre"])
        self.assertEqual(generate.Generator.service_of(generator, chosen), "widgets")

    def test_alternative_requirements_keep_common_scopes(self):
        notes = []
        generator = types.SimpleNamespace(spec=types.SimpleNamespace(document={}), settings={},
                                          ctx=types.SimpleNamespace(note=lambda kind, text: notes.append(text)),
                                          required_scopes=set(), alternative_scopes=set())
        operation = types.SimpleNamespace(key="k", security=[{"oauth": ["a", "b"]}, {"oauth": ["a"]}, {"cle": []}])
        self.assertEqual(generate.Generator.scopes(generator, operation, {"oauth"}), ["a"])
        self.assertEqual(len(notes), 1)
        operation = types.SimpleNamespace(key="k", security=[{"oauth": ["a", "b"]}])
        self.assertEqual(generate.Generator.scopes(generator, operation, {"oauth"}), ["a", "b"])
        self.assertEqual(generator.required_scopes, {"a", "b"})
        self.assertEqual(generator.alternative_scopes, {"a", "b"})

    def test_alternative_scopes_stay_authorizable(self):
        # Portées d'une seule alternative : exigées par aucune opération, mais offertes à
        # l'autorisation par le moyen OAuth (offered_scopes), sans celles demandées par défaut
        spec = copy.deepcopy(MINIMAL)
        spec["components"]["securitySchemes"]["oauth"] = {"type": "oauth2", "flows": {"authorizationCode": {
            "authorizationUrl": "https://api.essai.lyxal.test/oauth/authorize",
            "tokenUrl": "https://api.essai.lyxal.test/oauth/token",
            "scopes": {"widgets.read": "", "widgets.sensitive.read": "", "widgets.write": ""}}}}
        spec["paths"]["/v1/widgets"]["get"]["security"] = [{"oauth": ["widgets.read"]}, {"oauth": ["widgets.sensitive.read"]}]
        spec["paths"]["/v1/widgets"]["post"]["security"] = [{"oauth": ["widgets.write"]}]
        # Seule exigence OAuth (l'autre moyen n'a pas de portée) : widgets.write exigée
        spec["paths"]["/v1/widgets/{widget_id}"]["get"]["security"] = [{"oauth": ["widgets.write"]}, {"jeton": []}]
        workspace = Workspace(spec)
        try:
            self.assertEqual(workspace.run(), 0)
            auth = {entry["kind"]: entry for entry in workspace.header()["auth"]}
            self.assertEqual(auth["oauth2_code"]["offered_scopes"], ["widgets.read", "widgets.sensitive.read"])
            self.assertNotIn("offered_scopes", auth["bearer"])
            operations = workspace.operations()
            self.assertNotIn("scopes", operations["widget_list"])
            self.assertEqual(operations["widget_get"]["scopes"], ["widgets.write"])
            self.assertEqual(operations["widget_create"]["scopes"], ["widgets.write"])
            coverage = (workspace.directory / "coverage.md").read_text(encoding="utf-8")
            self.assertIn("moyen oauth2_code : 2 portées offertes à l'autorisation (offered_scopes)", coverage)
        finally:
            workspace.close()
        # Portée offerte déjà demandée par défaut : non répétée
        generator = types.SimpleNamespace(required_scopes={"b"}, alternative_scopes={"a", "b", "c"}, permissions=None,
                                          ctx=types.SimpleNamespace(note=lambda kind, text: None))
        entries = [{"kind": "oauth2_code", "default_scopes": ["a"]}, {"kind": "bearer"}]
        out = generate.Generator.offered_scopes(generator, entries)
        self.assertEqual(out, [{"kind": "oauth2_code", "default_scopes": ["a"], "offered_scopes": ["c"]}, {"kind": "bearer"}])
        self.assertNotIn("offered_scopes", entries[0])

    def test_fixed_path_parameter_is_never_an_input(self):
        spec = copy.deepcopy(MINIMAL)
        spec["paths"] = {"/{Version}/widgets": {"get": {
            "tags": ["Widgets"], "summary": "List widgets",
            "parameters": [{"name": "Version", "in": "path", "required": True, "schema": {"type": "string"}}],
            "responses": {"200": {"description": "ok", "content": {"application/json": {"schema": {"type": "object"}}}}}}}}
        spec["servers"] = [{"url": "https://api.essai.lyxal.test"}]
        settings = SETTINGS.replace("[test]", '[paths.fixed]\nVersion = "v23.0"\n\n[test]').replace(
            'widget_create = "Créer un widget"\nwidget_get = "Lire un widget"\n', "")
        workspace = Workspace(spec, settings)
        try:
            self.assertEqual(workspace.run(), 0)
            operation = workspace.operations()["widget_list"]
            self.assertNotIn("Version", operation.get("input", {}).get("fields", {}))
            case = json.loads((workspace.cases / "widget_list.json").read_text(encoding="utf-8"))
            self.assertEqual(case["request"]["path"], "/v23.0/widgets")
        finally:
            workspace.close()
        bad = SETTINGS.replace("[test]", '[paths.fixed]\nVersion = "v23/0"\n\n[test]')
        workspace = Workspace(spec, bad)
        try:
            self.assertNotEqual(workspace.run(), 0)
        finally:
            workspace.close()

    def test_meta_and_brevo_tokens_and_identifier_rules(self):
        self.assertEqual(generate.without_tokens("EAAB" + "x" * 20), generate.TOKEN_STAND_IN)
        self.assertEqual(generate.without_tokens({"k": "xkeysib-" + "0" * 20}), {"k": generate.TOKEN_STAND_IN})
        self.assertEqual(generate.without_tokens("pat-eu1-" + "0" * 8), generate.TOKEN_STAND_IN)
        self.assertEqual(generate.without_tokens("Une phrase avec EAA"), "Une phrase avec EAA")
        self.assertIsNone(generate.identifier_rule("phone_number_id", {"type": "string"}))
        self.assertEqual(generate.identifier_rule("phone_number", {"type": "string"}), {"rule": "phone"})
        self.assertIsNone(generate.identifier_rule("phone_number", {"type": "string", "pattern": "^[1-9][0-9]{6,14}$"}))
        self.assertIsNone(generate.identifier_rule("currency", {"type": "string", "example": "Euro"}))
        self.assertEqual(generate.identifier_rule("currency", {"type": "string", "example": "EUR"})["rule"], "currency_code")
        self.assertIsNone(generate.identifier_rule("country", {"type": "string", "example": "France"}))


    def test_b3_tokens_and_examples_contrary_to_their_schema(self):
        # Secrets de signature (whsec_), jetons Ory (Qonto), jetons de Shopify et adresse présignée
        # (identifiant de clé d'accès AWS)
        for token in ("whsec_" + "0" * 24, "ory_at_" + "a" * 20, "ory_rt_" + "a" * 20, "shpat_" + "0" * 32,
                      "shpca_" + "0" * 32, "shppa_" + "0" * 32, "shpss_" + "0" * 32,
                      "https://s3.exemple.test/f?X-Amz-Credential=" + "AKIA" + "0" * 16):
            self.assertEqual(generate.without_tokens({"k": token}), {"k": generate.TOKEN_STAND_IN}, token)
        self.assertTrue(generate.example_fits({"type": "array", "items": {"type": "string", "enum": ["a", "b"]}}, ["a"]))
        self.assertFalse(generate.example_fits({"type": "array", "items": {"type": "string"}}, "a,b"))
        self.assertFalse(generate.example_fits({"type": "array", "items": {"type": "string", "enum": ["a"]}}, ["c"]))
        self.assertFalse(generate.example_fits({"type": "string", "enum": ["created_at:asc"]}, "created_at"))
        self.assertTrue(generate.example_fits({"type": "integer"}, 3))
        self.assertFalse(generate.example_fits({"type": "integer"}, True))
        self.assertFalse(generate.example_fits({"type": "boolean"}, "true"))
        self.assertTrue(generate.example_fits({}, {"libre": 1}))
        # Format uuid contredit par l'exemple (IBAN de Qonto) : écarté, règle déduite du nom
        ctx = generate.Context(None)
        steps = generate.string_pipeline(ctx, {"type": "string", "format": "uuid", "example": "FR7616958000019475096658493"},
                                         "debit_iban", "op.debit_iban")
        self.assertEqual(steps, [{"rule": "iban"}])
        self.assertIn("op.debit_iban : format uuid contredit par l'exemple, écarté", ctx.notes["inputs"])
        steps = generate.string_pipeline(ctx, {"type": "string", "format": "uuid", "example": "0190a2b4-7c1e-7d3a-9f00-1234567890ab"},
                                         "id", "op.id")
        self.assertEqual(steps[0]["rule"], "regex")
        # Énumération écrite en oneOf de const : enum
        spec = generate.Spec({"openapi": "3.1.0", "paths": {}})
        # Jour, ou jour et heure : les deux écritures admises (lot P2, Close)
        either, _, _ = spec.flatten({"oneOf": [{"type": "string", "format": "date-time"}, {"type": "string", "format": "date"}]})
        self.assertNotIn("format", either)
        for text, fits in (("2026-01-15", True), ("2026-01-15T09:00:00Z", True), ("2026-01-15T09:00:00.5+02:00", True), ("demain", False), ("2026-01-15 x", False)):
            self.assertEqual(bool(re.search(either["pattern"], text)), fits, text)
        flat, _, notes = spec.flatten({"type": "string", "oneOf": [{"const": "A"}, {"const": "B", "description": "b"}]})
        self.assertEqual((flat.get("enum"), flat.get("type"), notes), (["A", "B"], "string", []))
        # Période « 01-2023 » déclarée en date : format écarté
        steps = generate.string_pipeline(ctx, {"type": "string", "format": "date", "example": "01-2023"}, "period_from", "op.period_from")
        self.assertEqual(steps[0]["rule"], "required_string")
        steps = generate.string_pipeline(ctx, {"type": "string", "format": "date", "example": "2023-01-31"}, "day", "op.day")
        self.assertEqual(steps, [{"rule": "date_string"}])

    def test_query_integers_omitted_headers_and_case_config(self):
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/widgets"]["get"]["parameters"] += [
            {"name": "per_page", "in": "query", "schema": {"type": "string"}, "example": "25"},
            {"name": "X-Sandbox-Token", "in": "header", "schema": {"type": "string"}},
            {"name": "statuses[]", "in": "query", "schema": {"type": "array", "items": {"type": "string", "enum": ["a", "b"]}},
             "example": "statuses[]=a&statuses[]=b"},
        ]
        settings = SETTINGS.replace("[test]", '[inputs]\nintegers = ["per_page"]\nheaders_omitted = ["X-Sandbox-Token"]\n\n'
                                    '[cases]\nconfig = { region = "eu" }\n\n[test]')
        workspace = Workspace(spec, settings)
        try:
            self.assertEqual(workspace.run(), 0)
            fields = workspace.operations()["widget_list"]["input"]["fields"]
            self.assertEqual(fields["per_page"]["pipeline"][0]["rule"], "integer")
            self.assertNotIn("x_sandbox_token", fields)
            case = json.loads((workspace.cases / "widget_list.json").read_text(encoding="utf-8"))
            self.assertEqual(case["config"], {"region": "eu"})
            self.assertNotIn("statuses", case["input"])
            coverage = (workspace.directory / "coverage.md").read_text(encoding="utf-8")
            self.assertIn("widget_list.per_page : texte de la spécification lu comme un entier (réglages [inputs] integers)", coverage)
            self.assertIn("en-tête X-Sandbox-Token non repris (réglages [inputs] headers_omitted)", coverage)
            self.assertIn("exemple du paramètre statuses[] contraire à son schéma, écarté", coverage)
        finally:
            workspace.close()

    def test_query_integers_keep_bounds(self):
        # Rang et nombre déclarés en texte (Insee Sirene) : bornes de la spécification gardées
        # (rang compté depuis 0), sinon celles de [inputs.integer_bounds], sinon entier positif
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/widgets"]["get"]["parameters"] += [
            {"name": "debut", "in": "query", "schema": {"type": "string", "minimum": 0, "maximum": 10000}},
            {"name": "nombre", "in": "query", "schema": {"type": "string"}},
            {"name": "rang", "in": "query", "schema": {"type": "string"}},
        ]
        spec["paths"]["/v1/widgets"]["post"]["parameters"] = [{"name": "debut", "in": "query", "schema": {"type": "string"}}]
        settings = SETTINGS.replace("[test]", '[inputs]\nintegers = ["debut", "nombre", "rang"]\n\n'
                                    '[inputs.integer_bounds]\ndebut = { minimum = 0 }\nnombre = { minimum = 0, maximum = 1000 }\n\n[test]')
        workspace = Workspace(spec, settings)
        try:
            self.assertEqual(workspace.run(), 0)
            operations = workspace.operations()
            fields = operations["widget_list"]["input"]["fields"]
            self.assertEqual(fields["debut"]["pipeline"], [{"rule": "integer", "options": {"min_value": 0, "max_value": 10000}}])
            self.assertEqual(fields["nombre"]["pipeline"], [{"rule": "integer", "options": {"min_value": 0, "max_value": 1000}}])
            self.assertEqual(fields["rang"]["pipeline"], [{"rule": "integer", "options": {"min_value": 1}}])
            create = operations["widget_create"]["input"]["fields"]
            self.assertEqual(create["debut"]["pipeline"], [{"rule": "integer", "options": {"min_value": 0}}])
        finally:
            workspace.close()
        for bad in ('[inputs]\nintegers = "debut"\n', '[inputs]\nintegers = ["debut"]\n\n[inputs.integer_bounds]\nnombre = { minimum = 0 }\n',
                    '[inputs]\nintegers = ["debut"]\n\n[inputs.integer_bounds]\ndebut = { minimum = "0" }\n',
                    '[inputs]\nintegers = ["debut"]\n\n[inputs.integer_bounds]\ndebut = { minimum = 5, maximum = 1 }\n',
                    '[inputs]\nintegers = ["debut"]\n\n[inputs.integer_bounds]\ndebut = { default = 0 }\n'):
            workspace = Workspace(MINIMAL, SETTINGS.replace("[test]", bad + "\n[test]"))
            try:
                self.assertNotEqual(workspace.run(), 0, bad)
            finally:
                workspace.close()

    def test_documented_maximum_bounds_an_integer(self):
        # Lot C12 a (BambooHR) : « max 200 » écrit dans le texte seul
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/widgets"]["get"]["parameters"] += [
            {"name": "pageSize", "in": "query", "schema": {"type": "integer"}, "description": "Records per page (max 200)."},
            {"name": "limite", "in": "query", "schema": {"type": "integer", "maximum": 50}},
        ]
        workspace = Workspace(spec, SETTINGS.replace("[test]", '[inputs.maximums]\n"widget_list.page_size" = 200\n\n[test]'))
        try:
            self.assertEqual(workspace.run(), 0)
            fields = workspace.operations()["widget_list"]["input"]["fields"]
            self.assertEqual(fields["page_size"]["pipeline"], [{"rule": "integer", "options": {"min_value": 1, "max_value": 200}}])
            self.assertIn("page_size : 200 au plus (réglages [inputs.maximums])", (workspace.directory / "coverage.md").read_text(encoding="utf-8"))
        finally:
            workspace.close()
        for bad in ('"widget_list.page_size" = 0', '"widget_list.page_size" = "200"', '"widget_list.limite" = 60', '"widget_list.inconnue" = 10', '"page_size" = 10'):
            workspace = Workspace(spec, SETTINGS.replace("[test]", f"[inputs.maximums]\n{bad}\n\n[test]"))
            try:
                self.assertNotEqual(workspace.run(), 0, bad)
            finally:
                workspace.close()

    def test_named_comma_lists_keep_their_values(self):
        # Lot C9 a (Typeform) : listes que la description déclare éclatées et que le service lit
        # « a,b,c » ; valeurs admises gardées par un motif
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/widgets"]["get"]["parameters"] += [
            {"name": "response_type", "in": "query", "schema": {"type": "array", "items": {"type": "string", "enum": ["partial", "completed"]}}},
            {"name": "fields", "in": "query", "schema": {"type": "array", "items": {"type": "string"}}},
            {"name": "tag", "in": "query", "schema": {"type": "array", "items": {"type": "string"}}},
        ]
        settings = SETTINGS.replace("[test]", '[inputs]\ncomma_lists = ["response_type", "fields"]\n\n[test]')
        workspace = Workspace(spec, settings)
        try:
            self.assertEqual(workspace.run(), 0)
            fields = workspace.operations()["widget_list"]["input"]["fields"]
            self.assertEqual([s["rule"] for s in fields["fields"]["pipeline"]], ["required_string"])
            self.assertEqual(fields["response_type"]["pipeline"][1],
                             {"rule": "regex", "options": {"pattern": "^(?:partial|completed)(?:,(?:partial|completed))*$"}})
            self.assertEqual(fields["tag"]["pipeline"][0]["rule"], "array_of_strings")
        finally:
            workspace.close()
        for names in ('["inconnu"]', '["cursor"]', '"fields"'):
            workspace = Workspace(spec, SETTINGS.replace("[test]", f"[inputs]\ncomma_lists = {names}\n\n[test]"))
            try:
                self.assertNotEqual(workspace.run(), 0, names)
            finally:
                workspace.close()

    def test_bracket_list_of_a_value_or_a_list(self):
        # Lot C9 a (ActiveCampaign, filters[stage]) : « une valeur ou une liste », lue en `nom[]`
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/widgets"]["get"]["parameters"].append(
            {"name": "stage", "in": "query", "schema": {"oneOf": [{"type": "integer"}, {"type": "array", "items": {"type": "integer"}}]}})
        workspace = Workspace(spec, SETTINGS.replace("[test]", '[inputs]\nbracket_lists = ["stage"]\n\n[test]'))
        try:
            self.assertEqual(workspace.run(), 0)
            operation = workspace.operations()["widget_list"]
            self.assertEqual(operation["http"]["query"]["stage[]"], "input.stage")
            self.assertEqual(operation["input"]["fields"]["stage"]["pipeline"][0]["rule"], "array_integers")
        finally:
            workspace.close()

    def test_contrary_filters_of_the_page_cursor_are_dropped(self):
        # Lot C9 a : le curseur de la page suivante s'ajouterait au repère de l'appelant
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/widgets"]["get"]["parameters"] += [
            {"name": "page", "in": "query", "schema": {"type": "integer"}},
            {"name": "before", "in": "query", "schema": {"type": "string", "format": "date-time"}},
        ]
        workspace = Workspace(spec, SETTINGS)
        try:
            self.assertEqual(workspace.run(), 0)
            operation = workspace.operations()["widget_list"]
            self.assertNotIn("page", operation["http"]["query"])
            self.assertNotIn("page", operation["input"]["fields"])
            self.assertIn("before", operation["input"]["fields"])  # borne de date à côté d'un jeton
            self.assertIn("contraire au curseur", (workspace.directory / "coverage.md").read_text(encoding="utf-8"))
        finally:
            workspace.close()
        # Sans pagination déclarée, tous les filtres sont gardés
        workspace = Workspace(spec, SETTINGS + '\n[pagination.operations]\nwidget_list = { style = "none" }\n')
        try:
            self.assertEqual(workspace.run(), 0)
            self.assertIn("page", workspace.operations()["widget_list"]["input"]["fields"])
        finally:
            workspace.close()

    def test_undeclared_comma_list_stops_the_generation(self):
        # Lot F5 : une liste sans explode envoyée en paramètre répété serait mal lue sans erreur ;
        # comma_enums garde les valeurs admises
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/widgets"]["get"]["parameters"].append(
            {"name": "state", "in": "query", "explode": False, "schema": {"type": "array", "items": {"type": "string", "enum": ["open", "won"]}}})
        pattern = {"rule": "regex", "options": {"pattern": "^(?:open|won)(?:,(?:open|won))*$"}}
        for settings, code, kept in (("", 2, None), ("comma_lists = true", 0, False), ("comma_lists = true\ncomma_enums = true", 0, True), ("comma_enums = true", 2, None)):
            workspace = Workspace(spec, SETTINGS.replace("[test]", f"[inputs]\n{settings}\n\n[test]"))
            try:
                self.assertEqual(workspace.run(), code, settings)
                if kept is not None:
                    self.assertEqual(pattern in workspace.operations()["widget_list"]["input"]["fields"]["state"]["pipeline"], kept, settings)
            finally:
                workspace.close()

    def test_comma_lists_examples_and_names(self):
        # Filtres à plusieurs valeurs form sans explode (Lucca) : texte à virgules, exemple de la
        # liste écrit « a,b » dans le cas, aucune règle d'identifiant déduite du nom (codes de pays
        # en liste), liste explode gardée en liste
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/widgets"]["get"]["parameters"] += [
            {"name": "id", "in": "query", "style": "form", "explode": False,
             "schema": {"type": "array", "items": {"type": "string", "minLength": 1}, "examples": [["123", "456"]]}},
            {"name": "countryCode", "in": "query", "style": "form", "explode": False,
             "schema": {"type": "array", "items": {"type": "string", "enum": ["FRA", "DEU"]}}, "example": ["FRA", "DEU"]},
            {"name": "tag", "in": "query", "schema": {"type": "array", "items": {"type": "string"}}, "example": ["a", "b"]},
        ]
        settings = SETTINGS.replace("[test]", "[inputs]\ncomma_lists = true\n\n[test]")
        workspace = Workspace(spec, settings)
        try:
            self.assertEqual(workspace.run(), 0)
            fields = workspace.operations()["widget_list"]["input"]["fields"]
            self.assertEqual(fields["id"]["pipeline"], [{"rule": "required_string", "options": {"min_length": 1, "max_length": 4096}}])
            self.assertEqual(fields["country_code"]["pipeline"][0]["rule"], "required_string")
            self.assertEqual(fields["tag"]["pipeline"][0]["rule"], "array_of_strings")
            case = json.loads((workspace.cases / "widget_list.json").read_text(encoding="utf-8"))
            self.assertEqual(case["input"]["id"], "123,456")
            self.assertEqual(case["input"]["country_code"], "FRA,DEU")
            self.assertEqual(case["request"]["query"]["id"], "123,456")
            self.assertEqual(case["request"]["query"]["countryCode"], "FRA,DEU")
            self.assertEqual(case["request"]["query"]["tag"], ["a", "b"])
            coverage = (workspace.directory / "coverage.md").read_text(encoding="utf-8")
            self.assertNotIn("country_code_iso2", coverage)
        finally:
            workspace.close()

    def test_long_comma_list_example_keeps_whole_values(self):
        # Lot C8 a (Asana, opt_fields) : exemple de plus de 4 096 caractères une fois écrit « a,b » ;
        # le cas garde les premières valeurs entières qui tiennent dans la règle
        spec = copy.deepcopy(MINIMAL)
        names = [f"champ_{n:04}" for n in range(600)]
        spec["paths"]["/v1/widgets"]["get"]["parameters"].append(
            {"name": "optFields", "in": "query", "style": "form", "explode": False,
             "schema": {"type": "array", "items": {"type": "string"}}, "example": names})
        workspace = Workspace(spec, SETTINGS.replace("[test]", "[inputs]\ncomma_lists = true\n\n[test]"))
        try:
            self.assertEqual(workspace.run(), 0)
            written = json.loads((workspace.cases / "widget_list.json").read_text(encoding="utf-8"))["input"]["opt_fields"]
            self.assertLessEqual(len(written), generate.MAX_STRING)
            self.assertEqual(written.split(","), names[:len(written.split(","))])
            self.assertGreater(len(written.split(",")), 300)
        finally:
            workspace.close()

    def test_joined_path_segments(self):
        # Identifiant suivi d'une action collée ({name}:batchUpdate de Google) : paramètre puis
        # suffixe, segment composé dans la déclaration, nom dérivé inchangé
        segments = generate.path_segments("/v4/spreadsheets/{spreadsheetId}:batchUpdate", "/v4")
        self.assertEqual(segments, [("lit", "spreadsheets"), ("param", "spreadsheetId"), ("suffix", ":batchUpdate")])
        self.assertEqual(generate.plain_segments(segments), [("lit", "spreadsheets"), ("lit", "{spreadsheetId}:batchUpdate")])
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/widgets/{widget_id}:archive"] = {"post": {
            "operationId": "archiveWidget", "tags": ["widgets"],
            "parameters": [{"name": "widget_id", "in": "path", "required": True, "schema": {"type": "string"}, "example": "w 1"}],
            "responses": {"200": {"description": "ok", "content": {"application/json": {"schema": {"type": "object"}}}}}}}
        workspace = Workspace(spec, SETTINGS)
        try:
            self.assertEqual(workspace.run(), 0)
            found = [op for op in workspace.operations().values() if op["http"]["path"] and isinstance(op["http"]["path"][-1], dict)]
            self.assertEqual(len(found), 1)
            self.assertEqual(found[0]["http"]["path"][-1], {"join": ["input.widget_id", ":archive"]})
            case = json.loads((workspace.cases / f"{found[0]['id']}.json").read_text(encoding="utf-8"))
            self.assertTrue(case["request"]["path"].endswith("/widgets/w%201:archive"), case["request"]["path"])
        finally:
            workspace.close()

    def test_parameter_inside_a_path_segment(self):
        # Paramètre au milieu d'un segment ({contentType}-ids de 360Learning) : segment composé,
        # jamais un texte envoyé tel quel ; deux paramètres dans un segment arrêtent la génération
        self.assertEqual(generate.path_segments("/catalog/{contentType}-ids", ""), [("lit", "catalog"), ("param", "contentType"), ("suffix", "-ids")])
        self.assertEqual(generate.path_segments("/by-{kind}", ""), [("prefix", "by-"), ("param", "kind"), ("suffix", "")])

        def spec_with(path, names):
            spec = copy.deepcopy(MINIMAL)
            spec["paths"][path] = {"post": {
                "operationId": "glued", "tags": ["widgets"],
                "parameters": [{"name": n, "in": "path", "required": True, "schema": {"type": "string"}, "example": n} for n in names],
                "responses": {"200": {"description": "ok", "content": {"application/json": {"schema": {"type": "object"}}}}}}}
            return spec

        for segment, joined, sent in (("{kind}-ids", ["input.kind", "-ids"], "kind-ids"), ("by-{kind}", ["by-", "input.kind"], "by-kind"),
                                      ("by-{kind}-ids", ["by-", "input.kind", "-ids"], "by-kind-ids")):
            workspace = Workspace(spec_with(f"/v1/widgets/{segment}", ["kind"]), SETTINGS)
            try:
                self.assertEqual(workspace.run(), 0)
                found = [op for op in workspace.operations().values() if op["http"]["path"] and isinstance(op["http"]["path"][-1], dict)]
                self.assertEqual([op["http"]["path"][-1] for op in found], [{"join": joined}])
                case = json.loads((workspace.cases / f"{found[0]['id']}.json").read_text(encoding="utf-8"))
                self.assertTrue(case["request"]["path"].endswith(f"/widgets/{sent}"), case["request"]["path"])
            finally:
                workspace.close()
        workspace = Workspace(spec_with("/v1/widgets/{first}-{second}", ["first", "second"]), SETTINGS)
        try:
            self.assertNotEqual(workspace.run(), 0)
        finally:
            workspace.close()

    def test_path_parameter_absent_from_the_path(self):
        # Paramètre de chemin que le chemin ne porte pas : retiré et noté ; écrit autrement que
        # l'étiquette (« Widget ID » pour {widget_id}, Yuman) : c'est elle, et une seule entrée
        described = {"in": "path", "required": True, "schema": {"type": "integer"}, "example": 7}
        self.assertEqual(generate.path_names("/widgets/{code}", [{**described, "name": "id"}, {**described, "name": "code"}]),
                         ([{**described, "name": "code"}], ["id"]))
        self.assertEqual(generate.path_names("/widgets/{widget_id}", [{**described, "name": "Widget ID"}, {"name": "widget_id", "in": "path", "required": True}]),
                         ([{**described, "name": "widget_id"}], []))
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/widgets/{widget_id}/lock"] = {"post": {
            "operationId": "lockWidget", "tags": ["widgets"],
            "parameters": [{**described, "name": "Widget ID"}, {**described, "name": "tenant"}],
            "responses": {"200": {"description": "ok", "content": {"application/json": {"schema": {"type": "object"}}}}}}}
        workspace = Workspace(spec, SETTINGS)
        try:
            self.assertEqual(workspace.run(), 0)
            found = [op for op in workspace.operations().values() if "input.widget_id" in op["http"]["path"] and op["http"]["path"][-1] == "lock"]
            self.assertEqual(len(found), 1)
            self.assertEqual(list(found[0]["input"]["fields"]), ["widget_id"])
            self.assertIn(f"{found[0]['id']} : paramètre de chemin tenant absent du chemin, non repris", (workspace.directory / "coverage.md").read_text(encoding="utf-8"))
        finally:
            workspace.close()

    def test_empty_strings_and_query_omitted(self):
        # [inputs] empty_strings : texte vide accepté dans un champ facultatif d'un corps
        # d'écriture (jamais dans un champ exigé, un élément de liste ni hors d'un corps)
        ctx = generate.Context(None)
        ctx.empty_strings = ctx.in_body = True
        self.assertEqual(generate.string_pipeline(ctx, {"type": "string", "maxLength": 5000}, "email", "op.email"),
                         [{"rule": "max_length", "options": {"max_length": 5000}}])
        self.assertEqual(generate.string_pipeline(ctx, {"type": "string", "minLength": 1}, "name", "op.name")[0]["rule"], "required_string")
        self.assertEqual(generate.string_pipeline(ctx, {"type": "string"}, "tag", "op.tags[]")[0]["rule"], "required_string")
        ctx.in_body = False
        self.assertEqual(generate.string_pipeline(ctx, {"type": "string"}, "email", "op.email")[0]["rule"], "required_string")
        # [inputs] query_omitted : paramètre de requête jamais repris (curseur arrière)
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/widgets"]["get"]["parameters"] += [
            {"name": "ending_before", "in": "query", "schema": {"type": "string"}},
        ]
        settings = SETTINGS.replace("[test]", '[inputs]\nempty_strings = true\nquery_omitted = ["ending_before"]\n\n[test]')
        workspace = Workspace(spec, settings)
        try:
            self.assertEqual(workspace.run(), 0)
            operation = workspace.operations()["widget_list"]
            self.assertNotIn("ending_before", operation["input"]["fields"])
            self.assertNotIn("ending_before", operation["http"].get("query", {}))
            coverage = (workspace.directory / "coverage.md").read_text(encoding="utf-8")
            self.assertIn("paramètre ending_before non repris (réglages [inputs] query_omitted)", coverage)
        finally:
            workspace.close()

    def test_service_patterns_and_scopes_any(self):
        generator = types.SimpleNamespace(settings={"services": {"default": "admin", "pattern": [
            {"pattern": "^(query|mutation) (orderEdit)", "service": "order_edits"},
            {"pattern": "^(query|mutation) (order)", "service": "orders"}]}})
        for key, service in (("mutation orderEditBegin", "order_edits"), ("query orders", "orders"), ("query shop", "admin")):
            chosen = types.SimpleNamespace(path="/graphql", key=key, raw={}, tags=[])
            self.assertEqual(generate.Generator.service_of(generator, chosen), service, key)
        notes = []
        generator = types.SimpleNamespace(spec=types.SimpleNamespace(document={}), settings={"scopes_any": True},
                                          ctx=types.SimpleNamespace(note=lambda kind, text: notes.append(text)),
                                          required_scopes=set(), alternative_scopes=set())
        operation = types.SimpleNamespace(key="k", security=[{"oauth": ["x:readonly", "x:all"]}])
        self.assertEqual(generate.Generator.scopes(generator, operation, {"oauth"}), [])
        self.assertEqual(generator.alternative_scopes, {"x:readonly", "x:all"})

    def test_bracket_forms_deep_objects_and_empty_bodies(self):
        spec = copy.deepcopy(MINIMAL)
        get = spec["paths"]["/v1/widgets"]["get"]
        get["parameters"] += [
            {"name": "created", "in": "query", "style": "deepObject", "explode": True, "schema": {"anyOf": [
                {"type": "object", "properties": {"gt": {"type": "integer"}, "gte": {"type": "integer"}}},
                {"type": "integer"}]}},
            {"name": "expand", "in": "query", "style": "deepObject", "explode": True,
             "schema": {"type": "array", "items": {"type": "string", "maxLength": 5000}}},
        ]
        # Corps vide et fermé sur une lecture (Stripe) : aucun corps
        get["requestBody"] = {"required": False, "content": {"application/x-www-form-urlencoded": {"schema": {
            "type": "object", "properties": {}, "additionalProperties": False}}}}
        spec["paths"]["/v1/widgets"]["post"]["requestBody"] = {"content": {"application/x-www-form-urlencoded": {"schema": {
            "type": "object", "required": ["name"], "properties": {
                "name": {"type": "string", "maxLength": 80},
                "metadata": {"type": "object", "additionalProperties": {"type": "string"}},
                "items": {"type": "array", "items": {"type": "object", "properties": {"price": {"type": "string"}}}}}}}}}
        settings = SETTINGS.replace("[test]", '[body]\nform_encoder = "form_brackets"\n\n[inputs]\ndeep_object = true\n\n'
                                    '[cases.input.widget_create]\nname = "Roue"\nmetadata = { lot = "3" }\n'
                                    'items = [{ price = "p_1" }]\n\n[cases.input.widget_list]\ncreated_gte = 1764583200\n'
                                    'expand = ["data.owner"]\n\n[test]')
        workspace = Workspace(spec, settings)
        try:
            self.assertEqual(workspace.run(), 0)
            operations = workspace.operations()
            listed = operations["widget_list"]
            self.assertNotIn("body", listed["http"])
            self.assertEqual({k: v for k, v in listed["http"]["query"].items() if k != "cursor"},
                             {"created[gt]": "input.created_gt", "created[gte]": "input.created_gte",
                              "created": "input.created", "expand[]": "input.expand"})
            self.assertEqual(operations["widget_create"]["http"]["body"],
                             {"encoder": "form_brackets", "value": {"name": "input.name", "metadata": "input.metadata", "items": "input.items"}})
            case = json.loads((workspace.cases / "widget_create.json").read_text(encoding="utf-8"))
            self.assertEqual(case["request"]["headers"]["content-type"], "application/x-www-form-urlencoded")
            self.assertEqual(case["request"]["body_form"], {"name": "Roue", "metadata[lot]": "3", "items[0][price]": "p_1"})
            case = json.loads((workspace.cases / "widget_list.json").read_text(encoding="utf-8"))
            self.assertEqual(case["request"]["query"]["created[gte]"], "1764583200")
            self.assertEqual(workspace.run("--check"), 0)
        finally:
            workspace.close()
        self.assertEqual(generate.bracket_pairs({"a": {"b": [1, None, True]}, "c": None}), {"a[b][0]": "1", "a[b][2]": "true"})

    def test_form_objects_become_one_query_parameter_per_declared_member(self):
        # Objet de style form éclaté (lot C3, filtres de Melodi) : sans le réglage, non repris
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/widgets"]["get"]["parameters"] += [
            {"name": "filter", "in": "query", "schema": {"type": "object", "properties": {
                "GEO": {"type": "string", "maxLength": 40}, "maxResult": {"type": "integer", "minimum": 1},
                "extra": {"type": "object"}}}},
        ]
        workspace = Workspace(spec, SETTINGS)
        try:
            self.assertEqual(workspace.run(), 0)
            self.assertNotIn("GEO", workspace.operations()["widget_list"]["http"]["query"])
        finally:
            workspace.close()
        # Colonne de date filtrée « opérateur.valeur » ([inputs] plain, BDNB) : format écarté
        dated = copy.deepcopy(MINIMAL)
        # « type: date » (Insee) : texte au format date
        dated["paths"]["/v1/widgets"]["get"]["parameters"] += [
            {"name": "date_mutation", "in": "query", "schema": {"type": "string", "format": "date"}},
            {"name": "dateProjection", "in": "query", "schema": {"type": "date", "example": "1950-01-01"}}]
        for plain, rule in (("", "date_string"), ('[inputs]\nplain = ["date_mutation"]\n\n', "required_string")):
            workspace = Workspace(dated, SETTINGS.replace("[test]", plain + "[test]"))
            try:
                self.assertEqual(workspace.run(), 0)
                steps = workspace.operations()["widget_list"]["input"]["fields"]["date_mutation"]["pipeline"]
                self.assertEqual(steps[0]["rule"], rule)
                projected = workspace.operations()["widget_list"]["input"]["fields"]["date_projection"]["pipeline"]
                self.assertEqual(projected, [{"rule": "date_string"}])
            finally:
                workspace.close()
        workspace = Workspace(spec, SETTINGS.replace("[test]", "[inputs]\nform_objects = true\n\n[test]"))
        try:
            self.assertEqual(workspace.run(), 0)
            listed = workspace.operations()["widget_list"]
            self.assertEqual(listed["http"]["query"]["GEO"], "input.geo")
            self.assertEqual(listed["http"]["query"]["maxResult"], "input.max_result")
            self.assertNotIn("extra", listed["http"]["query"])
            self.assertNotIn("filter", listed["http"]["query"])
            self.assertIn("geo", listed["input"]["fields"])
            self.assertEqual(workspace.run("--check"), 0)
        finally:
            workspace.close()


class LargeApi(unittest.TestCase):
    """Réglages d'une grande API (PR V1-4, Microsoft Graph) : périmètre, propriétés écartées,
    listes à virgules, libellés anglais relus, description compressée."""

    def test_scope_rules_choose_service_and_count_exclusions(self):
        settings = SETTINGS.replace("[test]", '[scope]\nreason = "hors du périmètre"\n\n'
                                    '[[scope.rules]]\npath = "/v1/widgets/\\\\{[^/}]+\\\\}"\nkeep = false\nreason = "élément : liste suffisante"\n\n'
                                    '[[scope.rules]]\npath = "/v1/widgets"\nmethods = ["GET"]\nservice = "widgets"\n\n[test]')
        workspace = Workspace(MINIMAL, settings)
        try:
            self.assertEqual(workspace.run(), 0)
            self.assertEqual(sorted(workspace.operations()), ["widget_list"])
            coverage = (workspace.directory / "coverage.md").read_text(encoding="utf-8")
            self.assertIn("* Opérations : 1 générées, 2 exclues", coverage)
            self.assertIn("| élément : liste suffisante | 1 |", coverage)
            self.assertIn("| hors du périmètre | 1 |", coverage)
            self.assertNotIn("`POST /v1/widgets`", coverage)
            self.assertEqual(workspace.run("--check"), 0)
        finally:
            workspace.close()
        for bad in ('[scope]\nreason = ""\n', '[scope]\nreason = "x"\n\n[[scope.rules]]\npath = "/v1/widgets"\nkeep = false\n',
                    '[scope]\nreason = "x"\n\n[[scope.rules]]\npath = "/v1/widgets"\nmethods = ["FETCH"]\n'):
            workspace = Workspace(MINIMAL, SETTINGS.replace("[test]", bad + "\n[test]"))
            try:
                self.assertNotEqual(workspace.run(), 0, bad)
            finally:
                workspace.close()

    def test_scope_rules_by_tag(self):
        # Lot C7 (Procore) : une API rangée par étiquettes se délimite par `tag` ; avec `path`,
        # les deux sont exigés ; ni l'un ni l'autre, ou un motif illisible : refusé
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/widgets"]["post"]["tags"] = ["Admin/Widgets"]
        settings = SETTINGS.replace("[test]", '[scope]\nreason = "hors du périmètre"\n\n'
                                    '[[scope.rules]]\ntag = "Admin/.*"\nkeep = false\nreason = "administration"\n\n'
                                    '[[scope.rules]]\ntag = "Widgets"\npath = "/v1/widgets"\nservice = "catalog"\n\n[test]')
        workspace = Workspace(spec, settings)
        try:
            self.assertEqual(workspace.run(), 0)
            header = json.loads((workspace.directory / "connector.json").read_text(encoding="utf-8"))
            self.assertEqual([service["id"] for service in header["services"]], ["catalog"])
            content = json.loads((workspace.directory / "services" / "catalog.json").read_text(encoding="utf-8"))
            self.assertEqual([operation["id"] for operation in content["operations"]], ["widget_list"])
            coverage = (workspace.directory / "coverage.md").read_text(encoding="utf-8")
            self.assertIn("| administration | 1 |", coverage)
            self.assertIn("| hors du périmètre | 1 |", coverage)
            self.assertEqual(workspace.run("--check"), 0)
        finally:
            workspace.close()
        for bad in ('[scope]\nreason = "x"\n\n[[scope.rules]]\nkeep = true\n', '[scope]\nreason = "x"\n\n[[scope.rules]]\ntag = "("\n',
                    '[scope]\nreason = "x"\n\n[[scope.rules]]\ntag = 3\npath = "/v1/widgets"\n'):
            workspace = Workspace(MINIMAL, SETTINGS.replace("[test]", bad + "\n[test]"))
            try:
                self.assertNotEqual(workspace.run(), 0, bad)
            finally:
                workspace.close()

    def test_marked_properties_comma_lists_and_english_labels(self):
        spec = copy.deepcopy(MINIMAL)
        body = spec["paths"]["/v1/widgets"]["post"]["requestBody"]["content"]["application/json"]["schema"]
        body["required"] = ["name", "@odata.type"]
        body["properties"]["@odata.type"] = {"type": "string"}
        body["properties"]["owner"] = {"x-ms-navigationProperty": True, "type": "object", "properties": {"id": {"type": "string"}}}
        spec["paths"]["/v1/widgets"]["get"]["parameters"].append(
            {"name": "$select", "in": "query", "style": "form", "explode": False,
             "schema": {"type": "array", "items": {"type": "string", "enum": ["id", "name"]}}})
        settings = SETTINGS.replace("[test]", '[inputs]\nskip_marked = ["x-ms-navigationProperty"]\nnever_required = ["@odata.type"]\n'
                                    'comma_lists = true\n\n[labels_en]\nwidget_get = "Get a widget by its identifier"\n\n[test]')
        workspace = Workspace(spec, settings)
        try:
            self.assertEqual(workspace.run(), 0)
            operations = workspace.operations()
            fields = operations["widget_create"]["input"]["fields"]
            self.assertNotIn("owner", fields)
            self.assertIn("odata_type", fields)
            self.assertFalse(fields["odata_type"].get("required"))
            self.assertTrue(fields["name"]["required"])
            self.assertEqual(operations["widget_list"]["http"]["query"]["$select"], "input.select")
            self.assertEqual(operations["widget_list"]["input"]["fields"]["select"]["pipeline"][0]["rule"], "required_string")
            self.assertEqual(operations["widget_get"]["labels"]["en"], "Get a widget by its identifier")
            self.assertEqual(operations["widget_list"]["labels"]["en"], "List widgets")
            coverage = (workspace.directory / "coverage.md").read_text(encoding="utf-8")
            self.assertIn("widget_list.$select : liste sans explode lue comme un texte à virgules", coverage)
        finally:
            workspace.close()
        for bad in ('[inputs]\nskip_marked = ["readOnly"]\n', '[inputs]\nnever_required = [""]\n'):
            workspace = Workspace(MINIMAL, SETTINGS.replace("[test]", bad + "\n[test]"))
            try:
                self.assertNotEqual(workspace.run(), 0, bad)
            finally:
                workspace.close()

    def test_kept_navigations_and_odata_binds(self):
        spec = copy.deepcopy(MINIMAL)
        body = spec["paths"]["/v1/widgets"]["post"]["requestBody"]["content"]["application/json"]["schema"]
        body["properties"]["members"] = {"x-ms-navigationProperty": True, "type": "array",
                                         "items": {"type": "object", "properties": {"roles": {"type": "array", "items": {"type": "string"}}}}}
        body["properties"]["owner"] = {"x-ms-navigationProperty": True, "type": "object", "properties": {"id": {"type": "string"}}}
        kept = ('[inputs]\nskip_marked = ["x-ms-navigationProperty"]\n\n'
                '[inputs.keep_marked]\n"POST /v1/widgets" = { members = "required" }\n\n'
                '[inputs.odata_bind]\n"POST /v1/widgets" = { owner = { required = true }, followers = { many = true, max_items = 20 } }\n\n[test]')
        workspace = Workspace(spec, SETTINGS.replace("[test]", kept))
        try:
            self.assertEqual(workspace.run(), 0)
            operation = workspace.operations()["widget_create"]
            fields = operation["input"]["fields"]
            self.assertTrue(fields["members"]["required"])
            self.assertEqual([s["rule"] for s in fields["members"]["pipeline"]], ["array_objects", "array_length", "each"])
            self.assertNotIn("owner", fields)
            self.assertTrue(fields["owner_odata_bind"]["required"])
            self.assertEqual(fields["owner_odata_bind"]["pipeline"], [{"rule": "url", "options": {"max_length": 2048}}])
            self.assertNotIn("required", fields["followers_odata_bind"])
            self.assertEqual(fields["followers_odata_bind"]["pipeline"][1]["options"], {"min_length": 1, "max_length": 20})
            template = operation["http"]["body"]["json"]
            self.assertEqual((template["members"], template["owner@odata.bind"], template["followers@odata.bind"]),
                             ("input.members", "input.owner_odata_bind", "input.followers_odata_bind"))
            case = json.loads((workspace.cases / "widget_create.json").read_text(encoding="utf-8"))
            self.assertEqual(case["input"]["members"], [{}])
            self.assertEqual(case["request"]["body_json"]["owner@odata.bind"], "https://api.essai.lyxal.test/v1/owner('exemple')")
            coverage = (workspace.directory / "coverage.md").read_text(encoding="utf-8")
            self.assertIn("[inputs.keep_marked]", coverage)
            self.assertEqual(workspace.run("--check"), 0)
        finally:
            workspace.close()
        for bad in ('[inputs.keep_marked]\n"POST /v1/inconnue" = { members = "required" }\n',
                    '[inputs.keep_marked]\n"POST /v1/widgets" = { absent = "optional" }\n',
                    '[inputs.keep_marked]\n"POST /v1/widgets" = { members = "toujours" }\n',
                    '[inputs.odata_bind]\n"GET /v1/widgets" = { owner = {} }\n',
                    '[inputs.odata_bind]\n"POST /v1/widgets" = { owner = { many = "oui" } }\n'):
            workspace = Workspace(spec, SETTINGS.replace("[test]", '[inputs]\nskip_marked = ["x-ms-navigationProperty"]\n\n' + bad + "\n[test]"))
            try:
                self.assertNotEqual(workspace.run(), 0, bad)
            finally:
                workspace.close()

    def test_list_keys_keep_whole_singleton_bodies(self):
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/drive"] = {"get": {"tags": ["Widgets"], "summary": "Get the drive", "responses": {"200": {
            "description": "ok", "content": {"application/json": {"schema": {"type": "object", "properties": {
                "count": {"type": "integer"}, "items": {"type": "array", "items": {"type": "object", "properties": {"id": {"type": "string"}}}}}}}}}}}}
        labels = 'widget_get = "Lire un widget"\ndrive_get = "Lire le lecteur"\n'
        settings = SETTINGS.replace('widget_get = "Lire un widget"\n', labels)
        workspace = Workspace(spec, settings)
        try:
            self.assertEqual(workspace.run(), 0)
            self.assertEqual(workspace.operations()["drive_get"]["output"], {"pointer": "/items", "key": "drive"})
        finally:
            workspace.close()
        workspace = Workspace(spec, settings.replace("[test]", '[output]\nlist_keys = ["data"]\n\n[test]'))
        try:
            self.assertEqual(workspace.run(), 0)
            operations = workspace.operations()
            self.assertNotIn("output", operations["drive_get"])
            self.assertEqual(operations["widget_list"]["output"]["pointer"], "/data")
            case = json.loads((workspace.cases / "drive_get.json").read_text(encoding="utf-8"))
            self.assertEqual(case["output"], case["response"]["body"])
        finally:
            workspace.close()

    def test_permissions_table_gives_least_privileged_scopes(self):
        table = {"permissions": {
            "Widget.Read": {"schemes": {"DelegatedWork": {"privilegeLevel": 1}, "Application": {"privilegeLevel": 1}},
                            "pathSets": [{"schemeKeys": ["DelegatedWork", "Application"], "methods": ["GET"],
                                          "paths": {"/v1/widgets": "least=DelegatedWork,Application", "/v1/widgets/{id}": "least=DelegatedWork"}}]},
            "Widget.ReadWrite": {"schemes": {"DelegatedWork": {"privilegeLevel": 3}},
                                 "pathSets": [{"schemeKeys": ["DelegatedWork"], "methods": ["GET"], "paths": {"/v1/widgets": ""}},
                                              {"schemeKeys": ["DelegatedWork"], "methods": ["POST"],
                                               "paths": {"/v1/widgets": "least=DelegatedWork;AlsoRequires=Widget.Audit"}}]},
            "Widget.Manage": {"schemes": {"DelegatedWork": {"privilegeLevel": 4}},
                              "pathSets": [{"schemeKeys": ["DelegatedWork"], "methods": ["GET"], "paths": {"/v1/widgets/{id}": ""}}]},
            "Widget.Sync": {"schemes": {"Application": {"privilegeLevel": 2}},
                            "pathSets": [{"schemeKeys": ["Application"], "methods": ["GET"], "paths": {"/v1/widgets": "least=Application"}}]},
        }}
        auth = ('[[auth.entries]]\nkind = "oauth2_code"\napply = "bearer"\n'
                'authorize_url = "https://login.essai.lyxal.test/authorize"\ntoken_url = "https://login.essai.lyxal.test/token"\n'
                'default_scopes = ["offline_access"]\n\n'
                '[[auth.entries]]\nkind = "oauth2_client_credentials"\napply = "bearer"\n'
                'token_url = "https://login.essai.lyxal.test/token"\ndefault_scopes = ["https://api.essai.lyxal.test/.default"]\n\n'
                '[permissions]\npath = "permissions.json"\nurl = "table d\'essai"\nlicense = "écrite pour les essais"\n\n[test]')
        workspace = Workspace(MINIMAL, SETTINGS.replace("[test]", auth))
        try:
            (workspace.directory / "permissions.json").write_text(json.dumps(table), encoding="utf-8")
            self.assertEqual(workspace.run(), 0)
            operations = workspace.operations()
            self.assertEqual(operations["widget_list"]["scopes"], ["Widget.Read"])
            self.assertEqual(operations["widget_get"]["scopes"], ["Widget.Read"])
            self.assertEqual(operations["widget_create"]["scopes"], ["Widget.ReadWrite"])
            code, application = workspace.header()["auth"]
            self.assertEqual(code["offered_scopes"], ["Widget.Audit", "Widget.Manage"])
            self.assertNotIn("offered_scopes", application)
            coverage = (workspace.directory / "coverage.md").read_text(encoding="utf-8")
            self.assertIn("* Table des permissions : table d'essai, empreinte `sha256:", coverage)
            self.assertIn("3 opérations à permission exigée lue pour leur chemin", coverage)
            self.assertEqual(workspace.run("--check"), 0)
            (workspace.directory / "permissions.json").unlink()
            self.assertEqual(workspace.run("--check"), 3)
        finally:
            workspace.close()
        permissions = generate.GraphPermissions.__new__(generate.GraphPermissions)
        permissions.aliases = [("/me", "/users/{id}")]
        self.assertEqual(permissions.variants("/me/drive"), ["/me/drive", "/users/{id}/drive"])
        self.assertEqual(generate.GraphPermissions.normalize("/Groups/{group-id}/members/$ref"), "/groups/{id}/members")
        self.assertEqual(generate.GraphPermissions.normalize("/users/delta()"), "/users/delta")

    def test_compressed_description_is_read_and_fingerprinted_uncompressed(self):
        import gzip  # noqa: PLC0415
        import hashlib  # noqa: PLC0415
        workspace = Workspace(MINIMAL, SETTINGS.replace('path = "spec.json"', 'path = "spec.json.gz"'))
        try:
            raw = json.dumps(MINIMAL).encode("utf-8")
            (workspace.directory / "spec.json").unlink()
            (workspace.directory / "spec.json.gz").write_bytes(gzip.compress(raw, mtime=0))
            self.assertEqual(workspace.run(), 0)
            self.assertEqual(sorted(workspace.operations()), ["widget_create", "widget_get", "widget_list"])
            self.assertEqual(generate.spec_fingerprint(workspace.directory / "spec.json.gz"), "sha256:" + hashlib.sha256(raw).hexdigest())
            self.assertEqual(generate.spec_suffix(Path("openapi.yaml.gz")), ".yaml")
            self.assertEqual(workspace.run("--check"), 0)
        finally:
            workspace.close()


class LotC1(unittest.TestCase):
    """Réglages ajoutés au lot C1 : [inputs] plain, [cases.replace], [output] binary, hôte à
    étiquettes d'adresse, configuration des cas OAuth, dates YAML gardées en texte."""

    def test_plain_names_have_no_identifier_rule(self):
        self.assertEqual(generate.identifier_rule("siret_city", {"type": "string"}), {"rule": "luhn", "options": {"min_length": 14, "max_length": 14}})
        self.assertIsNone(generate.identifier_rule("siret_city", {"type": "string"}, frozenset({"siret_city"})))
        self.assertEqual(generate.identifier_rule("country", {"type": "string"})["rule"], "country_code_iso2")
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/widgets"]["post"]["requestBody"]["content"]["application/json"]["schema"]["properties"]["country"] = {"type": "string"}
        settings = SETTINGS.replace("[test]", '[inputs]\nplain = ["country"]\n\n[test]')
        workspace = Workspace(spec, settings)
        try:
            self.assertEqual(workspace.run(), 0)
            fields = workspace.operations()["widget_create"]["input"]["fields"]
            self.assertEqual(fields["country"]["pipeline"][0]["rule"], "required_string")
        finally:
            workspace.close()

    def test_open_values_drop_a_declared_list(self):
        # Lot C7 (Procore) : la « liste » d'une unité de mesure est une phrase qui renvoie à un
        # référentiel ; [inputs] open_values ne garde que le type, et le rapport le note
        spec = copy.deepcopy(MINIMAL)
        properties = spec["paths"]["/v1/widgets"]["post"]["requestBody"]["content"]["application/json"]["schema"]["properties"]
        properties["uom"] = {"type": "string", "enum": ["Any value of the company list"]}
        for settings, rule in ((SETTINGS, "enum"),
                               (SETTINGS.replace("[test]", '[inputs]\nopen_values = ["uom"]\n\n[test]'), "required_string")):
            workspace = Workspace(spec, settings)
            try:
                self.assertEqual(workspace.run(), 0)
                fields = workspace.operations()["widget_create"]["input"]["fields"]
                self.assertEqual(fields["uom"]["pipeline"][0]["rule"], rule)
                coverage = (workspace.directory / "coverage.md").read_text(encoding="utf-8")
                self.assertEqual("liste de valeurs déclarée non reprise" in coverage, rule == "required_string")
            finally:
                workspace.close()
        workspace = Workspace(spec, SETTINGS.replace("[test]", '[inputs]\nopen_values = "uom"\n\n[test]'))
        try:
            self.assertNotEqual(workspace.run(), 0)
        finally:
            workspace.close()

    def test_enum_with_an_empty_or_blank_text_keeps_its_values(self):
        # Lot C8 c (Stripe, Sellsy) : la règle enum du Core refuse une liste qui contient un texte
        # vide ou fait d'espaces, dès que le champ est rempli ; enum_any compare la valeur telle
        # quelle et garde le texte vide, qui efface un réglage chez Stripe
        spec = copy.deepcopy(MINIMAL)
        properties = spec["paths"]["/v1/widgets"]["post"]["requestBody"]["content"]["application/json"]["schema"]["properties"]
        properties["tax_exempt"] = {"type": "string", "enum": ["", "exempt", "none"]}
        properties["separator"] = {"type": "string", "enum": [" ", ","]}
        properties["uom"] = {"type": "string", "enum": ["m2", "h"]}
        workspace = Workspace(spec, SETTINGS)
        try:
            self.assertEqual(workspace.run(), 0)
            fields = workspace.operations()["widget_create"]["input"]["fields"]
            self.assertEqual(fields["tax_exempt"]["pipeline"], [{"rule": "enum_any", "options": {"allowed_values": ["", "exempt", "none"]}}])
            self.assertEqual(fields["separator"]["pipeline"], [{"rule": "enum_any", "options": {"allowed_values": [" ", ","]}}])
            self.assertEqual(fields["uom"]["pipeline"][0]["rule"], "enum")
        finally:
            workspace.close()

    def test_body_described_as_any_media_type_is_json(self):
        # Lot C8 c (Typeform) : corps décrit sous le seul type */*, exemples en JSON
        spec = copy.deepcopy(MINIMAL)
        body = spec["paths"]["/v1/widgets"]["post"]["requestBody"]
        body["content"] = {"*/*": body["content"]["application/json"]}
        plain, wild = Workspace(MINIMAL, SETTINGS), Workspace(spec, SETTINGS)
        try:
            self.assertEqual((plain.run(), wild.run()), (0, 0))
            created = wild.operations()["widget_create"]
            self.assertIn("json", created["http"]["body"])
            self.assertEqual(created["http"], plain.operations()["widget_create"]["http"])
        finally:
            plain.close()
            wild.close()

    def test_integer_bounds_beyond_64_bits_are_dropped(self):
        # Lot C8 a (Todoist) : SurrealDB refuse un entier hors de l'intervalle signé de 64 bits
        self.assertEqual(generate.bounds({"minimum": 0, "maximum": 2**64 - 1}, True), {"min_value": 0})
        self.assertEqual(generate.bounds({"minimum": -2**64, "maximum": 2**63 - 1}, True), {"max_value": 2**63 - 1})

    def test_numeric_texts_are_read_as_integers(self):
        # Lot C8 a (Calendly) : liste d'entiers écrits en texte, que le service attend en nombres
        spec = copy.deepcopy(MINIMAL)
        properties = spec["paths"]["/v1/widgets"]["post"]["requestBody"]["content"]["application/json"]["schema"]["properties"]
        properties["buffer"] = {"$ref": "#/components/schemas/WidgetBuffer"}
        spec.setdefault("components", {}).setdefault("schemas", {})["WidgetBuffer"] = {"type": "string", "enum": ["0", "5"]}
        for settings, expected in ((SETTINGS, {"rule": "enum", "options": {"allowed": ["0", "5"], "case_sensitive": True}}),
                                   (SETTINGS.replace("[test]", '[inputs]\nnumeric_texts = ["buffer"]\n\n[test]'),
                                    {"rule": "enum_any", "options": {"allowed_values": [0, 5]}})):
            workspace = Workspace(spec, settings)
            try:
                self.assertEqual(workspace.run(), 0)
                self.assertEqual(workspace.operations()["widget_create"]["input"]["fields"]["buffer"]["pipeline"], [expected])
            finally:
                workspace.close()
        for value in ('"buffer"', '["name"]', '["absent"]'):
            workspace = Workspace(spec, SETTINGS.replace("[test]", f"[inputs]\nnumeric_texts = {value}\n\n[test]"))
            try:
                self.assertNotEqual(workspace.run(), 0)
            finally:
                workspace.close()

    def test_case_texts_are_replaced_and_unused_texts_refused(self):
        spec = copy.deepcopy(MINIMAL)
        body = spec["paths"]["/v1/widgets"]["post"]["requestBody"]["content"]["application/json"]
        body["example"] = {"name": "Alice Durand", "email": "alice@corp.com"}
        settings = SETTINGS.replace("[test]", '[cases.replace]\n"alice@corp.com" = "alice@exemple.test"\n"Durand" = "Martin"\n\n[test]')
        workspace = Workspace(spec, settings)
        try:
            self.assertEqual(workspace.run(), 0)
            case = json.loads((workspace.cases / "widget_create.json").read_text(encoding="utf-8"))
            self.assertEqual(case["input"], {"name": "Alice Martin", "email": "alice@exemple.test"})
            coverage = (workspace.directory / "coverage.md").read_text(encoding="utf-8")
            self.assertIn("textes d'exemple remplacés par des textes fictifs ([cases.replace]) : 2", coverage)
        finally:
            workspace.close()
        workspace = Workspace(spec, SETTINGS.replace("[test]", '[cases.replace]\n"absent" = "x"\n\n[test]'))
        try:
            self.assertNotEqual(workspace.run(), 0)
        finally:
            workspace.close()

    def test_untyped_values_accept_any_type_when_asked(self):
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/widgets"]["post"]["requestBody"]["content"]["application/json"]["schema"]["properties"]["value"] = {"description": "valeur libre"}
        expected = {False: [{"rule": "max_serialized_length", "options": {"max_length": generate.MAX_SERIALIZED}}],
                    True: [{"rule": "allowed_types", "options": {"allowed_types": ["array", "bool", "decimal", "float", "int", "object", "string"]}}]}
        for untyped in (False, True):
            settings = SETTINGS.replace("[test]", "[inputs]\nuntyped_values = true\n\n[test]") if untyped else SETTINGS
            workspace = Workspace(spec, settings)
            try:
                self.assertEqual(workspace.run(), 0)
                fields = workspace.operations()["widget_create"]["input"]["fields"]
                self.assertEqual(fields["value"]["pipeline"], expected[untyped])
            finally:
                workspace.close()
        workspace = Workspace(spec, SETTINGS.replace("[test]", '[inputs]\nuntyped_values = "oui"\n\n[test]'))
        try:
            self.assertNotEqual(workspace.run(), 0)
        finally:
            workspace.close()

    def test_trimmed_patterns_are_rewritten_without_lookaround(self):
        self.assertEqual(generate.trimmed_pattern(r"^(?!\s)[a-z' -]+(?<!\s)$"), r"^[a-z'-](?:[a-z' -]*[a-z'-])?$")
        self.assertEqual(generate.trimmed_pattern(r"^(?!\s)[^/]+(?<!\s)$"), r"^[^/\s](?:[^/]*[^/\s])?$")
        self.assertEqual(generate.trimmed_pattern(r"^(?!\s)[a-z]+(?<!\s)$"), "^[a-z]+$")
        # Espace dans un intervalle, espace écrit \s, autre forme : gardés tels quels
        self.assertIsNone(generate.trimmed_pattern(r"^(?!\s)[a -z]+(?<!\s)$"))
        self.assertIsNone(generate.trimmed_pattern(r"^(?!\s)[a\s]+(?<!\s)$"))
        self.assertIsNone(generate.trimmed_pattern(r"^(?=a)[a-z]+$"))
        rewritten = generate.trimmed_pattern(r"^(?!\s)[a-z' -]+(?<!\s)$")
        for text, valid in (("jean d'arc", True), ("a", True), (" jean", False), ("jean ", False), ("j3an", False)):
            self.assertEqual(bool(re.fullmatch(rewritten, text)), valid, text)
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/widgets"]["post"]["requestBody"]["content"]["application/json"]["schema"]["properties"]["label"] = {"type": "string", "pattern": r"^(?!\s)[a-z ]+(?<!\s)$"}
        workspace = Workspace(spec, SETTINGS)
        try:
            self.assertEqual(workspace.run(), 0)
            steps = workspace.operations()["widget_create"]["input"]["fields"]["label"]["pipeline"]
            self.assertEqual(steps[-1], {"rule": "regex", "options": {"pattern": "^[a-z](?:[a-z ]*[a-z])?$"}})
            self.assertIn("réécrit sans anticipation", (workspace.directory / "coverage.md").read_text(encoding="utf-8"))
        finally:
            workspace.close()

    def test_format_of_a_success_follows_the_description(self):
        # (contenu décrit du 200, réglages, output.format attendu)
        pdf = {"application/pdf": {"schema": {"type": "string", "format": "binary"}}}
        csv = {"text/csv": {"schema": {"type": "string"}}}
        xml = {"application/xml": {"schema": {"type": "string"}}}
        both = {"application/json": {"schema": {"type": "object"}}, **csv}
        undescribed = "[output]\nundescribed = \"json\"\n\n[test]"
        forced = "[output.formats]\nwidget_get = \"text\"\n\n[test]"
        for content, settings, expected in (
            (pdf, "[test]", "binary"), (csv, "[test]", "text"), (xml, "[test]", "text"), (both, "[test]", None),
            (None, "[test]", "any"), (None, undescribed, None), (both, forced, "text"),
        ):
            spec = copy.deepcopy(MINIMAL)
            spec["paths"]["/v1/widgets/{widget_id}"]["get"]["responses"]["200"] = {"description": "ok", **({"content": content} if content else {})}
            workspace = Workspace(spec, SETTINGS.replace("[test]", settings))
            try:
                self.assertEqual(workspace.run(), 0)
                self.assertEqual((workspace.operations()["widget_get"].get("output") or {}).get("format"), expected, (content, settings))
                case = json.loads((workspace.cases / "widget_get.json").read_text(encoding="utf-8"))
                kind = {"binary": "application/octet-stream", "text": "text/plain; charset=utf-8"}.get(expected)
                if kind:
                    self.assertEqual(case["response"]["headers"]["content-type"], kind)
                coverage = (workspace.directory / "coverage.md").read_text(encoding="utf-8")
                self.assertEqual("ne dit pas le contenu" in coverage, expected == "any")
                self.assertEqual(workspace.run("--check"), 0)
            finally:
                workspace.close()

    def test_unknown_formats_are_refused(self):
        for settings in ("[output.formats]\nwidget_get = \"yaml\"\n\n[test]", "[output.formats]\nwidget_absent = \"text\"\n\n[test]"):
            workspace = Workspace(MINIMAL, SETTINGS.replace("[test]", settings))
            try:
                self.assertNotEqual(workspace.run(), 0)
            finally:
                workspace.close()

    def test_page_size_is_declared_only_with_a_known_maximum(self):
        def listed(schema: dict, pagination: str = "", style: str = 'style = "offset_limit", param = "offset", size = "input.limit"'):
            spec = copy.deepcopy(MINIMAL)
            spec["paths"]["/v1/widgets"]["get"]["parameters"] = [
                {"name": "offset", "in": "query", "schema": {"type": "integer"}}, {"name": "limit", "in": "query", "schema": schema}]
            workspace = Workspace(spec, SETTINGS.replace("[test]", f"[pagination]\n{pagination}\n[pagination.operations]\nwidget_list = {{ {style} }}\n\n[test]"))
            try:
                if workspace.run():
                    return None
                operation = workspace.operations()["widget_list"]
                options = operation["input"]["fields"]["limit"]["pipeline"][0].get("options", {})
                return operation["pagination"], options.get("max_value"), (workspace.directory / "coverage.md").read_text(encoding="utf-8")
            finally:
                workspace.close()
        free, bounded = {"type": "integer"}, {"type": "integer", "maximum": 50}
        base = {"style": "offset_limit", "param": "offset", "items": "/data"}
        pagination, _, coverage = listed(free)
        self.assertEqual(pagination.get("size"), None)
        self.assertIn("sans maximum connu de taille de page", coverage)
        pagination, maximum, coverage = listed(bounded)
        self.assertEqual((pagination["size"], maximum), ("input.limit", 50))
        self.assertNotIn("sans maximum connu de taille de page", coverage)
        # Maximum documenté hors de la description ; service qui rend moins que demandé ; rang
        pagination, maximum, _ = listed(free, "size_max = 20\nmax_rank = 10000")
        self.assertEqual((pagination["size"], maximum, pagination["max_rank"]), ("input.limit", 20, 10000))
        pagination, _, _ = listed(bounded, "short_pages = true")
        self.assertNotIn("size", pagination)
        self.assertEqual(pagination["style"], base["style"])
        # Total rendu sans maximum connu : le numéro de page ne dit pas combien a été lu
        self.assertIsNone(listed(free, "", 'style = "page_number", param = "offset", size = "input.limit", total = "/total"'))

    def test_path_identifier_encoded_twice(self):
        settings = SETTINGS.replace("[test]", "[paths]\ndouble_encode = [\"widget_id\"]\n\n[test]")
        workspace = Workspace(MINIMAL, settings)
        try:
            self.assertEqual(workspace.run(), 0)
            self.assertEqual(workspace.operations()["widget_get"]["http"]["path"][-1], {"double_encode": "input.widget_id"})
            self.assertEqual(workspace.run("--check"), 0)
        finally:
            workspace.close()
        workspace = Workspace(MINIMAL, settings.replace('["widget_id"]', '["absent"]'))
        try:
            self.assertNotEqual(workspace.run(), 0)
        finally:
            workspace.close()

    def test_labelled_host_and_oauth_case_config(self):
        spec = copy.deepcopy(MINIMAL)
        spec["servers"] = [{"url": "https://{host}"}]
        spec["components"]["securitySchemes"] = {"oauth": {"type": "oauth2", "flows": {"clientCredentials": {
            "tokenUrl": "https://jetons.essai.lyxal.test/token", "scopes": {}}}}}
        spec["security"] = [{"oauth": []}]
        settings = SETTINGS.replace('categories = ["test"]', 'categories = ["test"]\nbase_url = "https://{account}.essai.lyxal.test/v1"\nhost_suffixes = ["essai.lyxal.test"]')
        settings = settings.replace("[test]", '[cases]\nauth = "oauth2_client_credentials"\nconfig = { account = "atelier" }\n\n[test]')
        workspace = Workspace(spec, settings)
        try:
            self.assertEqual(workspace.run(), 0)
            self.assertEqual(workspace.header()["hosts"]["exact"], [])
            case = json.loads((workspace.cases / "widget_list.json").read_text(encoding="utf-8"))
            self.assertEqual((case["connection"], case["config"]), ("oauth", {"account": "atelier"}))
        finally:
            workspace.close()

    def test_yaml_dates_stay_text(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "spec.yaml"
            path.write_text("openapi: 3.0.3\ninfo:\n  title: Essai\n  version: '1'\npaths: {}\nx-exemple:\n  date: 2024-05-12\n  heure: 2024-05-12T10:00:00Z\n", encoding="utf-8")
            try:
                document = generate.load_document(path)
            except generate.YamlUnavailable:
                self.skipTest("PyYAML absent")
            self.assertEqual(document["x-exemple"], {"date": "2024-05-12", "heure": "2024-05-12T10:00:00Z"})
            json.dumps(document)


class LotC2(unittest.TestCase):
    """Réglages et entrées ajoutés au lot C2 : descriptions réunies d'un même hôte à chemins
    différents, extension collée à un paramètre de chemin, [inputs.defaults], codes de réponse
    YAML entiers, listes Swagger 2.0 en paramètre de requête."""

    def description(self, server: str, path: str) -> dict:
        return {
            "openapi": "3.0.3",
            "info": {"title": "Essai", "version": "1"},
            "servers": [{"url": server}],
            "paths": {path: {"get": {"summary": "Lire", "responses": {"200": {"description": "ok"}}}}},
        }

    def test_same_host_descriptions_are_merged_under_a_common_path(self):
        with tempfile.TemporaryDirectory() as temp:
            folder = Path(temp)
            (folder / "a.json").write_text(json.dumps(self.description("https://api.essai.lyxal.test/geo", "/search/")), encoding="utf-8")
            (folder / "b.json").write_text(json.dumps(self.description("https://api.essai.lyxal.test/geo/completion/", "/")), encoding="utf-8")
            (folder / "c.json").write_text(json.dumps(self.description("https://api.essai.lyxal.test/recherche", "/api/indexes")), encoding="utf-8")
            document, _ = generate.read_spec(folder)
            self.assertEqual(document["servers"], [{"url": "https://api.essai.lyxal.test"}])
            self.assertEqual(sorted(document["paths"]), ["/geo/completion", "/geo/search", "/recherche/api/indexes"])
            # Hôtes différents, ou adresse relative : refusés comme avant
            (folder / "d.json").write_text(json.dumps(self.description("https://ailleurs.lyxal.test/x", "/y")), encoding="utf-8")
            with self.assertRaises(generate.GenerateError):
                generate.read_spec(folder)
        documents = [(Path("a.json"), self.description("https://h.lyxal.test/v1/a", "/x")), (Path("b.json"), self.description("https://h.lyxal.test/v1/b", "/x"))]
        self.assertEqual(generate.merged_prefixes(documents), {"": "https://h.lyxal.test/v1", "a.json": "/a", "b.json": "/b"})
        same = [(Path("a.json"), self.description("https://h.lyxal.test/v1", "/x")), (Path("b.json"), self.description("https://h.lyxal.test/v1/", "/y"))]
        self.assertEqual(generate.merged_prefixes(same), {})
        relative = [(Path("a.json"), self.description("/", "/x")), (Path("b.json"), self.description("/api", "/y"))]
        self.assertEqual(generate.merged_prefixes(relative), {})

    def test_extension_after_a_path_parameter_is_joined(self):
        self.assertEqual(generate.path_segments("/{zone}/{annee}.json", ""), [("param", "zone"), ("param", "annee"), ("suffix", ".json")])
        self.assertEqual(generate.path_segments("/{name}:batchUpdate", ""), [("param", "name"), ("suffix", ":batchUpdate")])
        self.assertEqual(generate.path_segments("/{a}-{b}", ""), [("lit", "{a}-{b}")])

    def test_input_defaults_make_parameters_optional(self):
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/widgets"]["get"]["parameters"].append({"name": "zone", "in": "query", "required": True, "schema": {"type": "string"}})
        settings = SETTINGS.replace("[test]", '[inputs.defaults.widget_list]\nzone = "metropole"\n\n[test]')
        workspace = Workspace(spec, settings)
        try:
            self.assertEqual(workspace.run(), 0)
            operation = workspace.operations()["widget_list"]
            self.assertEqual(operation["input"]["fields"]["zone"]["default"], "metropole")
            self.assertNotIn("required", operation["input"]["fields"]["zone"])
            self.assertIn("valeur par défaut \"metropole\" (réglages [inputs.defaults])", (workspace.directory / "coverage.md").read_text(encoding="utf-8"))
        finally:
            workspace.close()
        # Paramètre facultatif à valeur par défaut, absent des entrées du cas : attendu dans la requête
        spec["paths"]["/v1/widgets"]["get"]["parameters"].append({"name": "tri", "in": "query", "schema": {"type": "string"}})
        workspace = Workspace(spec, settings.replace('zone = "metropole"', 'zone = "metropole"\ntri = "nom"'))
        try:
            self.assertEqual(workspace.run(), 0)
            case = json.loads((workspace.cases / "widget_list.json").read_text(encoding="utf-8"))
            self.assertNotIn("tri", case["input"])
            self.assertEqual(case["request"]["query"]["tri"], "nom")
        finally:
            workspace.close()
        for wrong in ('[inputs.defaults.widget_list]\ninconnue = "x"', '[inputs.defaults.widget_list]\nzone = ["x"]', '[inputs.defaults]\nwidget_list = "x"'):
            workspace = Workspace(spec, SETTINGS.replace("[test]", wrong + "\n\n[test]"))
            try:
                self.assertNotEqual(workspace.run(), 0, wrong)
            finally:
                workspace.close()

    def test_yaml_integer_status_codes_become_text(self):
        node = {"paths": {"/a": {"get": {"responses": {200: {"description": "ok"}, "default": {}}}}}, "x": {True: 1, 3: 2}}
        self.assertEqual(generate.text_status_codes(node), {"paths": {"/a": {"get": {"responses": {"200": {"description": "ok"}, "default": {}}}}}, "x": {True: 1, 3: 2}})
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "spec.yaml"
            path.write_text("openapi: 3.0.3\ninfo:\n  title: Essai\n  version: '1'\npaths:\n  /a:\n    get:\n      responses:\n        200:\n          description: ok\n", encoding="utf-8")
            try:
                document = generate.load_document(path)
            except generate.YamlUnavailable:
                self.skipTest("PyYAML absent")
            self.assertEqual(list(document["paths"]["/a"]["get"]["responses"]), ["200"])

    def test_swagger_query_lists_keep_their_collection_format(self):
        swagger = {"swagger": "2.0", "info": {"title": "Essai", "version": "1"}, "host": "api.essai.lyxal.test", "schemes": ["https"], "paths": {"/a": {"get": {
            "parameters": [
                {"name": "csv", "in": "query", "type": "array", "items": {"type": "string"}},
                {"name": "multi", "in": "query", "type": "array", "collectionFormat": "multi", "items": {"type": "string"}},
                {"name": "pipes", "in": "query", "type": "array", "collectionFormat": "pipes", "items": {"type": "string"}},
                {"name": "seul", "in": "query", "type": "string"},
            ],
            "responses": {"200": {"description": "ok"}}}}}}
        parameters = {p["name"]: p for p in generate.swagger_to_openapi(swagger)["paths"]["/a"]["get"]["parameters"]}
        self.assertEqual((parameters["csv"]["style"], parameters["csv"]["explode"]), ("form", False))
        self.assertEqual((parameters["multi"]["style"], parameters["multi"]["explode"]), ("form", True))
        self.assertNotIn("style", parameters["pipes"])
        self.assertNotIn("style", parameters["seul"])


class LotC2Complements(unittest.TestCase):
    """Compléments du lot C2 : motifs des paramètres remplacés par les réglages
    ([inputs.patterns] : codes INSEE et de département de la Corse), barre oblique finale des
    chemins gardée ([paths] trailing_slash : RNB)."""

    def test_input_patterns_replace_the_source_patterns(self):
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/widgets"]["get"]["parameters"] += [
            # Le motif des réglages l'emporte aussi sur le format (lot P6 : identifiant UUID ou libre)
            {"name": "code_insee", "in": "query", "schema": {"type": "string", "format": "uuid", "pattern": "\\d{5}"}},
            {"name": "code_dep", "in": "query", "schema": {"type": ["string", "null"], "pattern": "\\d{2,3}"}},
        ]
        spec["paths"]["/v1/widgets/{widget_id}"]["get"]["parameters"][0]["schema"]["pattern"] = "\\d{5}"
        spec["paths"]["/v1/widgets/{widget_id}"]["get"]["parameters"][0]["name"] = "code_insee"
        spec["paths"]["/v1/widgets/{code_insee}"] = spec["paths"].pop("/v1/widgets/{widget_id}")
        settings = SETTINGS.replace("[test]", "[inputs.patterns]\ncode_insee = '^(?:\\d{5}|2[AB]\\d{3})$'\n"
                                    "code_dep = '^(?:\\d{2}|2[AB])$'\n\n[cases.input.widget_list]\ncode_insee = \"2A004\"\n\n[test]")
        workspace = Workspace(spec, settings)
        try:
            self.assertEqual(workspace.run(), 0)
            operations = workspace.operations()
            fields = operations["widget_list"]["input"]["fields"]
            self.assertEqual(fields["code_insee"]["pipeline"][-1], {"rule": "regex", "options": {"pattern": "^(?:\\d{5}|2[AB]\\d{3})$"}})
            self.assertNotIn("uuid", json.dumps(fields["code_insee"]))
            self.assertEqual(fields["code_dep"]["pipeline"][-1], {"rule": "regex", "options": {"pattern": "^(?:\\d{2}|2[AB])$"}})
            self.assertTrue(fields["code_dep"]["nullable"])
            path_field = operations["widget_get"]["input"]["fields"]["code_insee"]
            self.assertEqual(path_field["pipeline"][-1]["options"]["pattern"], "^(?:\\d{5}|2[AB]\\d{3})$")
            case = json.loads((workspace.cases / "widget_list.json").read_text(encoding="utf-8"))
            self.assertEqual(case["input"]["code_insee"], "2A004")
            coverage = (workspace.directory / "coverage.md").read_text(encoding="utf-8")
            self.assertIn("widget_list.code_insee : motif remplacé par les réglages ([inputs.patterns])", coverage)
        finally:
            workspace.close()
        for wrong in ("[inputs.patterns]\ninconnu = '^a$'",          # paramètre jamais rencontré
                      "[inputs.patterns]\ncursor = '\\d{5}'",          # motif non ancré
                      "[inputs.patterns]\ncursor = '^(?!x)a$'",       # anticipation
                      "[inputs.patterns]\ncursor = '^(a$'",           # motif invalide
                      "[inputs.patterns]\ncursor = 5",                # motif qui n'est pas un texte
                      "[inputs.patterns]\ncursor = '^a\\$'"):        # fin d'ancrage échappée
            workspace = Workspace(spec, SETTINGS.replace("[test]", wrong + "\n\n[test]"))
            try:
                self.assertNotEqual(workspace.run(), 0, wrong)
            finally:
                workspace.close()
        # Paramètre qui n'est pas un texte : refusé
        typed = copy.deepcopy(MINIMAL)
        typed["paths"]["/v1/widgets"]["get"]["parameters"].append({"name": "rang", "in": "query", "schema": {"type": "integer"}})
        workspace = Workspace(typed, SETTINGS.replace("[test]", "[inputs.patterns]\nrang = '^1$'\n\n[test]"))
        try:
            self.assertNotEqual(workspace.run(), 0)
        finally:
            workspace.close()

    def test_enum_declared_on_an_array_is_the_enum_of_its_items(self):
        # « type: array, enum: [a, b], items: { type: string } » (lot C5, filtres de Factorial) :
        # la liste de valeurs est celle des éléments ; une énumération de tableaux reste celle du
        # tableau
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/widgets"]["get"]["parameters"] += [
            {"name": "states", "in": "query", "example": ["draft"],
             "schema": {"type": "array", "enum": ["draft", "published"], "items": {"type": "string"}}},
            {"name": "pairs", "in": "query", "schema": {"type": "array", "enum": [["a", "b"]], "items": {"type": "string"}}},
        ]
        workspace = Workspace(spec, SETTINGS)
        try:
            self.assertEqual(workspace.run(), 0)
            fields = workspace.operations()["widget_list"]["input"]["fields"]
            self.assertEqual(fields["states"]["pipeline"], [
                {"rule": "array_of_strings", "options": {"allow_empty": True}},
                {"rule": "array_length", "options": {"max_length": fields["states"]["pipeline"][1]["options"]["max_length"]}},
                {"rule": "each", "options": {"pipeline": [{"rule": "enum", "options": {"allowed": ["draft", "published"], "case_sensitive": True}}]}},
            ])
            self.assertEqual(fields["pairs"]["pipeline"], [{"rule": "enum_any", "options": {"allowed_values": [["a", "b"]]}}])
            case = json.loads((workspace.cases / "widget_list.json").read_text(encoding="utf-8"))
            self.assertEqual(case["input"]["states"], ["draft"])
            coverage = (workspace.directory / "coverage.md").read_text(encoding="utf-8")
            self.assertIn("widget_list.states : valeurs admises déclarées sur le tableau, lues comme celles de ses éléments", coverage)
        finally:
            workspace.close()

    def test_body_patterns_replace_the_pattern_of_a_body_field(self):
        # Champ de corps au motif écrit avec une anticipation, refusée par SurrealDB (lot C5 :
        # numéro de voie de l'Urssaf) : motif des réglages à sa place, à tout niveau du corps ;
        # sans le réglage, le motif de la description est gardé et signalé à relire
        spec = copy.deepcopy(MINIMAL)
        properties = spec["paths"]["/v1/widgets"]["post"]["requestBody"]["content"]["application/json"]["schema"]["properties"]
        properties["numero"] = {"type": "string", "pattern": "^(?!^0$)([0-9]){0,20}$"}
        properties["adresse"] = {"type": "object", "properties": {"numero": {"type": "string", "pattern": "^(?!^0$)([0-9]){0,20}$"}}}
        motif = "^(?:[1-9][0-9]{0,19}|0[0-9]{1,19})$"
        for setting, expected in ((f"[inputs.body_patterns]\nnumero = '{motif}'\n\n", motif), ("", "^(?!^0$)([0-9]){0,20}$")):
            workspace = Workspace(spec, SETTINGS.replace("[test]", setting + "[test]"))
            try:
                self.assertEqual(workspace.run(), 0)
                fields = workspace.operations()["widget_create"]["input"]["fields"]
                self.assertEqual(fields["numero"]["pipeline"][-1], {"rule": "regex", "options": {"pattern": expected}})
                nested = fields["adresse"]["pipeline"][-1]["options"]["schema"]["fields"]["numero"]
                self.assertEqual(nested["pipeline"][-1], {"rule": "regex", "options": {"pattern": expected}})
                coverage = (workspace.directory / "coverage.md").read_text(encoding="utf-8")
                self.assertEqual("widget_create.numero : motif remplacé par les réglages ([inputs.body_patterns])" in coverage, bool(setting))
                self.assertEqual("widget_create.numero : motif à relire" in coverage, not setting)
            finally:
                workspace.close()
        for wrong in ("[inputs.body_patterns]\ninconnu = '^a$'",      # champ jamais rencontré
                      "[inputs.body_patterns]\nname = '^a$'",         # champ sans motif dans la description
                      "[inputs.body_patterns]\nnumero = '^(?!x)a$'",  # anticipation
                      "[inputs.body_patterns]\nnumero = '[0-9]+'"):   # motif non ancré
            workspace = Workspace(spec, SETTINGS.replace("[test]", wrong + "\n\n[test]"))
            try:
                self.assertNotEqual(workspace.run(), 0, wrong)
            finally:
                workspace.close()

    def test_text_lengths_widen_a_body_text_without_maximum(self):
        # Texte de corps que la description ne borne pas (lot C8 b : contenu HTML d'une campagne) :
        # 4 096 caractères par défaut, longueur des réglages à sa place, à tout niveau du corps ; un
        # maxLength déclaré et un paramètre de même nom gardent leur règle
        spec = copy.deepcopy(MINIMAL)
        properties = spec["paths"]["/v1/widgets"]["post"]["requestBody"]["content"]["application/json"]["schema"]["properties"]
        properties["html"] = {"type": "string"}
        properties["contenu"] = {"type": "object", "properties": {"html": {"type": "string"}}}
        properties["court"] = {"type": "object", "properties": {"html": {"type": "string", "maxLength": 20}}}
        for setting, expected in (("[inputs.text_lengths]\nhtml = 1000000\n\n", 1000000), ("", 4096)):
            workspace = Workspace(spec, SETTINGS.replace("[test]", setting + "[test]"))
            try:
                self.assertEqual(workspace.run(), 0)
                fields = workspace.operations()["widget_create"]["input"]["fields"]
                rule = {"rule": "required_string", "options": {"min_length": 1, "max_length": expected}}
                self.assertEqual(fields["html"]["pipeline"], [rule])
                self.assertEqual(fields["contenu"]["pipeline"][-1]["options"]["schema"]["fields"]["html"]["pipeline"], [rule])
                self.assertEqual(fields["court"]["pipeline"][-1]["options"]["schema"]["fields"]["html"]["pipeline"][0]["options"]["max_length"], 20)
            finally:
                workspace.close()
        for wrong in ("inconnu = 5000", "html = 4096", "html = 1000001", 'html = "5000"', "html = true"):
            workspace = Workspace(spec, SETTINGS.replace("[test]", f"[inputs.text_lengths]\n{wrong}\n\n[test]"))
            try:
                self.assertNotEqual(workspace.run(), 0, wrong)
            finally:
                workspace.close()

    def test_list_lengths_bound_a_body_list(self):
        # Lot C11 a (Klaviyo) : travail à plusieurs profils dont la réponse ne rend aucun résultat
        # par profil, ramené à un seul élément, à tout niveau du corps
        spec = copy.deepcopy(MINIMAL)
        properties = spec["paths"]["/v1/widgets"]["post"]["requestBody"]["content"]["application/json"]["schema"]["properties"]
        properties["profiles"] = {"type": "object", "properties": {"data": {"type": "array", "items": {"type": "object", "properties": {"code": {"type": "string"}}}}}}
        for setting, expected in (('[inputs.list_lengths]\n"widget_create.profiles.data" = 1\n\n', {"max_length": 1, "min_length": 1}), ("", {"max_length": generate.MAX_ARRAY})):
            workspace = Workspace(spec, SETTINGS.replace("[test]", setting + "[test]"))
            try:
                self.assertEqual(workspace.run(), 0)
                fields = workspace.operations()["widget_create"]["input"]["fields"]["profiles"]["pipeline"][-1]["options"]["schema"]["fields"]
                self.assertEqual(fields["data"]["pipeline"][1], {"rule": "array_length", "options": expected})
            finally:
                workspace.close()
        for wrong in ('"widget_create.inconnu" = 1', '"widget_create.profiles.data" = 0', '"widget_create.profiles.data" = true'):
            workspace = Workspace(spec, SETTINGS.replace("[test]", f"[inputs.list_lengths]\n{wrong}\n\n[test]"))
            try:
                self.assertNotEqual(workspace.run(), 0, wrong)
            finally:
                workspace.close()

    def test_trailing_slash_is_kept_when_asked(self):
        # Chemins de Django REST Framework (RNB) : barre oblique finale gardée par [paths]
        # trailing_slash, pour les seuls chemins qui la portent ; sans le réglage, sortie inchangée
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/widgets/"] = spec["paths"].pop("/v1/widgets")
        for setting, expected in (("[paths]\ntrailing_slash = true\n\n", True), ("", False)):
            workspace = Workspace(spec, SETTINGS.replace("[test]", setting + "[test]"))
            try:
                self.assertEqual(workspace.run(), 0)
                operations = workspace.operations()
                self.assertEqual(operations["widget_list"]["http"].get("trailing_slash", False), expected)
                self.assertNotIn("trailing_slash", operations["widget_get"]["http"])
                case = json.loads((workspace.cases / "widget_list.json").read_text(encoding="utf-8"))
                self.assertEqual(case["request"]["path"], "/v1/widgets/" if expected else "/v1/widgets")
                other = json.loads((workspace.cases / "widget_get.json").read_text(encoding="utf-8"))
                self.assertFalse(other["request"]["path"].endswith("/"))
            finally:
                workspace.close()
        workspace = Workspace(spec, SETTINGS.replace("[test]", "[paths]\ntrailing_slash = \"oui\"\n\n[test]"))
        try:
            self.assertNotEqual(workspace.run(), 0)
        finally:
            workspace.close()


class LotC4(unittest.TestCase):
    """Réglages ajoutés au lot C4 : [writes] sensitive (écritures sensibles nommées, que ni la
    méthode ni le chemin ne désignent : création d'une facture), [inputs] bracket_lists
    (liste de requête lue par le fournisseur en `nom[]` : field[] et embed[] de Sellsy) et
    [inputs] free_objects (objet à clés libres : champs personnalisés d'Axonaut) ; libellés
    listés pour un nombre non repris comme une énumération (« 1: Debit » d'Axonaut)."""

    def test_bracket_lists_are_declared_and_replayed_with_brackets(self):
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/widgets"]["get"]["parameters"].append(
            {"name": "embed", "in": "query", "schema": {"type": "array", "items": {"type": "string", "enum": ["owner", "acl"]}}})
        settings = SETTINGS.replace("[test]", '[inputs]\nbracket_lists = ["embed"]\n\n[test]')
        workspace = Workspace(spec, settings)
        try:
            self.assertEqual(workspace.run(), 0)
            operation = workspace.operations()["widget_list"]
            self.assertEqual(operation["http"]["query"]["embed[]"], "input.embed")
            self.assertNotIn("embed", operation["http"]["query"])
            self.assertIn("embed", operation["input"]["fields"])
            self.assertEqual(workspace.run("--check"), 0)
        finally:
            workspace.close()

    def test_bracket_lists_refuse_unknown_and_scalar_parameters(self):
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/widgets"]["get"]["parameters"].append({"name": "order", "in": "query", "schema": {"type": "string"}})
        for name in ("order", "inconnu"):
            settings = SETTINGS.replace("[test]", f'[inputs]\nbracket_lists = ["{name}"]\n\n[test]')
            workspace = Workspace(spec, settings)
            try:
                self.assertNotEqual(workspace.run(), 0)
            finally:
                workspace.close()

    def test_free_objects_are_bounded_by_size_and_unknown_names_refused(self):
        spec = copy.deepcopy(MINIMAL)
        body = spec["paths"]["/v1/widgets"]["post"]["requestBody"]["content"]["application/json"]["schema"]
        body["properties"]["custom_fields"] = {"type": "object", "properties": {"customFieldName": {}}, "example": {"couleur": 1}}
        closed = Workspace(spec, SETTINGS)
        try:
            self.assertEqual(closed.run(), 0)
            steps = closed.operations()["widget_create"]["input"]["fields"]["custom_fields"]["pipeline"]
            self.assertEqual(steps[1]["options"]["schema"]["unknown_keys"], "reject")
        finally:
            closed.close()
        workspace = Workspace(spec, SETTINGS.replace("[test]", '[inputs]\nfree_objects = ["custom_fields"]\n\n[test]'))
        try:
            self.assertEqual(workspace.run(), 0)
            steps = workspace.operations()["widget_create"]["input"]["fields"]["custom_fields"]["pipeline"]
            self.assertEqual([step["rule"] for step in steps], ["is_object", "max_serialized_length"])
            self.assertEqual(workspace.run("--check"), 0)
        finally:
            workspace.close()
        unknown = Workspace(spec, SETTINGS.replace("[test]", '[inputs]\nfree_objects = ["inconnu"]\n\n[test]'))
        try:
            self.assertNotEqual(unknown.run(), 0)
        finally:
            unknown.close()

    def test_labels_listed_for_a_number_are_not_an_enumeration(self):
        spec = copy.deepcopy(MINIMAL)
        body = spec["paths"]["/v1/widgets"]["post"]["requestBody"]["content"]["application/json"]["schema"]
        body["properties"]["nature"] = {"type": "integer", "enum": ["1: Debit", "2: Transfer"], "example": 2}
        body["properties"]["rank"] = {"type": "integer", "enum": ["1", "2"]}
        workspace = Workspace(spec, SETTINGS)
        try:
            self.assertEqual(workspace.run(), 0)
            fields = workspace.operations()["widget_create"]["input"]["fields"]
            self.assertEqual(fields["nature"]["pipeline"], [{"rule": "integer"}])
            self.assertEqual(fields["rank"]["pipeline"][0]["rule"], "enum")
            coverage = (workspace.directory / "coverage.md").read_text(encoding="utf-8")
            self.assertIn("liste de libellés déclarée pour un entier", coverage)
        finally:
            workspace.close()

    def test_named_writes_are_reported_as_sensitive(self):
        settings = SETTINGS.replace("[test]", '[writes]\nsensitive = ["widget_create"]\n\n[test]')
        workspace = Workspace(copy.deepcopy(MINIMAL), settings)
        try:
            self.assertEqual(workspace.run(), 0)
            coverage = (workspace.directory / "coverage.md").read_text(encoding="utf-8")
            line = next(l for l in coverage.splitlines() if "`sensitive`" in l)
            self.assertIn("widget_create", line)
        finally:
            workspace.close()

    def test_unknown_or_read_operations_are_refused(self):
        for name in ("widget_list", "inconnue"):
            settings = SETTINGS.replace("[test]", f'[writes]\nsensitive = ["{name}"]\n\n[test]')
            workspace = Workspace(copy.deepcopy(MINIMAL), settings)
            try:
                self.assertNotEqual(workspace.run(), 0)
            finally:
                workspace.close()


class LotCM1(unittest.TestCase):
    """Cas enregistrés ajoutés au lot CM1 : en-tête du jeton écrit selon le gabarit déclaré
    (`token_template` : « Alma-Auth {token} ») et cas du moyen `session` (parties saisies
    fictives, appel de connexion attendu et réponse servie : Evoliz)."""

    SESSION = ('[auth]\nentries = [\n    {{ kind = "session", apply = "bearer", parts = ["public_key", "secret_key"], '
               'login = {{ url = "https://api.essai.lyxal.test/{{account}}/login", {body}, token = "/data/access_token", '
               '{expiry}, ttl_seconds = 1200 }} }},\n]\n\n[cases]\nauth = "session"{config}\n\n[test]')

    def session_settings(self, body: str, expiry: str, config: str = '\nconfig = { account = "atelier" }') -> str:
        return SETTINGS.replace("[test]", self.SESSION.format(body=body, expiry=expiry, config=config))

    def test_token_template_is_written_in_the_expected_header(self):
        settings = SETTINGS.replace(
            "[test]", '[auth]\nentries = [\n    { kind = "bearer", apply = "bearer", token_template = "Essai-Auth {token}" },\n]\n\n[test]')
        workspace = Workspace(MINIMAL, settings)
        try:
            self.assertEqual(workspace.run(), 0)
            self.assertEqual(workspace.header()["auth"][0]["token_template"], "Essai-Auth {token}")
            for name in ("widget_list", "widget_create", "widget_get"):
                case = json.loads((workspace.cases / f"{name}.json").read_text(encoding="utf-8"))
                self.assertEqual(case["request"]["headers"]["authorization"], "Essai-Auth jeton-essai")
                self.assertNotIn("login", case)
            self.assertEqual(workspace.run("--check"), 0)
        finally:
            workspace.close()

    def test_oauth_token_in_its_own_header(self):
        """Jeton OAuth 2.0 posé dans un en-tête propre (HubRise) : le cas attend le jeton, pas une clé."""
        settings = SETTINGS.replace(
            "[test]", '[auth]\nentries = [\n    { kind = "oauth2_code", apply = "api_key_header", header = "x-access-token", '
            'authorize_url = "https://api.essai.lyxal.test/authorize", token_url = "https://api.essai.lyxal.test/token", '
            'client_auth = "client_secret_basic", pkce = "none", scope_separator = " ", default_scopes = [], offered_scopes = [] },\n]\n\n'
            '[cases]\nauth = "oauth2_code"\n\n[test]')
        workspace = Workspace(MINIMAL, settings)
        try:
            self.assertEqual(workspace.run(), 0)
            case = json.loads((workspace.cases / "widget_get.json").read_text(encoding="utf-8"))
            self.assertEqual(case["connection"], "oauth")
            self.assertEqual(case["request"]["headers"]["x-access-token"], "jeton-essai")
        finally:
            workspace.close()

    def test_session_cases_carry_parts_and_the_login_call(self):
        body = 'body = { json = { public_key = "secret.public_key", secret = { key = "secret.secret_key", account = "config.account", kind = { "$value" = "api" } } } }'
        workspace = Workspace(MINIMAL, self.session_settings(body, 'expires_at = "/data/expires_at"'))
        try:
            self.assertEqual(workspace.run(), 0)
            for path in sorted(workspace.cases.glob("*.json")):
                case = json.loads(path.read_text(encoding="utf-8"))
                self.assertEqual((case["connection"], case["auth_mode"]), ("static", "session"), path.name)
                self.assertEqual(case["credentials"], {"parts": {"public_key": "public-key-essai", "secret_key": "secret-key-essai"}})
                self.assertEqual(case["login"]["request"], {
                    "method": "POST", "path": "/atelier/login", "headers": {"content-type": "application/json"},
                    "body_json": {"public_key": "public-key-essai", "secret": {"key": "secret-key-essai", "account": "atelier", "kind": "api"}},
                })
                self.assertEqual(case["login"]["response"]["body"], {"data": {"access_token": "jeton-session-essai", "expires_at": "{window_end}"}})
                self.assertEqual(case["request"]["headers"]["authorization"], "Bearer jeton-session-essai")
            self.assertEqual(workspace.run("--check"), 0)
        finally:
            workspace.close()

    def test_session_form_login_and_duration(self):
        body = 'body = { form = { login = "secret.public_key", password = "secret.secret_key", realm = "config.account" } }'
        workspace = Workspace(MINIMAL, self.session_settings(body, 'expires_in = "/data/expires_in"'))
        try:
            self.assertEqual(workspace.run(), 0)
            case = json.loads((workspace.cases / "widget_list.json").read_text(encoding="utf-8"))
            self.assertEqual(case["login"]["request"]["headers"], {"content-type": "application/x-www-form-urlencoded"})
            self.assertEqual(case["login"]["request"]["body_form"], {"login": "public-key-essai", "password": "secret-key-essai", "realm": "atelier"})
            self.assertEqual(case["login"]["response"]["body"], {"data": {"access_token": "jeton-session-essai", "expires_in": 1200}})
        finally:
            workspace.close()

    def test_external_paths_are_skipped_on_demand_only(self):
        # Lot C11 a (Grist) : chemin décrit dans un autre fichier, que la description ne contient pas
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/scim/Users"] = {"$ref": "./scim/users.yml#/users"}
        setting = SETTINGS + '\n[paths]\nskip_external = "décrit dans un autre fichier"\n'
        for document, settings, status in ((spec, SETTINGS, 2), (MINIMAL, setting, 2), (spec, setting, 0)):
            workspace = Workspace(document, settings)
            try:
                with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
                    self.assertEqual(workspace.run(), status)
                if status == 0:
                    self.assertEqual(sorted(workspace.operations()), ["widget_create", "widget_get", "widget_list"])
                    coverage = (workspace.directory / "coverage.md").read_text(encoding="utf-8")
                    self.assertRegex(coverage, r"\* /v1/scim/Users.*décrit dans un autre fichier")
            finally:
                workspace.close()

    def test_session_login_refuses_a_missing_configuration(self):
        body = 'body = { json = { public_key = "secret.public_key", secret_key = "secret.secret_key" } }'
        workspace = Workspace(MINIMAL, self.session_settings(body, 'expires_at = "/data/expires_at"', config=""))
        try:
            self.assertNotEqual(workspace.run(), 0)
        finally:
            workspace.close()

    def test_session_login_refuses_a_malformed_token_pointer(self):
        body = 'body = { json = { public_key = "secret.public_key", secret_key = "secret.secret_key" } }'
        for pointer in ("access_token", "/data//access_token", "/"):
            settings = self.session_settings(body, 'expires_at = "/data/expires_at"').replace('token = "/data/access_token"', f'token = "{pointer}"')
            workspace = Workspace(MINIMAL, settings)
            try:
                self.assertNotEqual(workspace.run(), 0, pointer)
            finally:
                workspace.close()


class LotCM2(unittest.TestCase):
    """Réglages et cas ajoutés au lot CM2 : opération réservée aux connexions
    d'un moyen (`[auth.operations]`), en-têtes secrets joints au jeton attendus dans les cas
    (`session`, `oauth2_client_credentials` à parties), cas d'une connexion d'application à
    parties (`connection: "application"`, demande de jeton servie)."""

    JOINED = ('[auth]\nentries = [\n    { kind = "oauth2_client_credentials", apply = "bearer", '
              'token_url = "https://{realm}.essai.lyxal.test/oauth/token", parts = ["login", "password"], '
              'headers = [{ name = "X-Account", template = "{login}:{password}", encoding = "base64" }] },\n]\n\n'
              '[cases]\nauth = "oauth2_client_credentials"\nconfig = { realm = "atelier" }\n\n[test]')
    SESSION = ('[auth]\nentries = [\n    { kind = "session", apply = "bearer", parts = ["client_id", "client_secret"], '
               'login = { url = "https://api.essai.lyxal.test/v1/token", body = { json = { user = "config.user" } }, '
               'headers = [{ name = "client-id", template = "{client_id}" }, { name = "api-version", template = "2025-01-15" }], '
               'token = "/access_token", expires_at = "/expires_at", ttl_seconds = 7200 }, '
               'headers = [{ name = "client-id", template = "{client_id}" }, { name = "client-secret", template = "{client_secret}" }] },\n'
               '    { kind = "composite_key", apply = "composite_key", parts = ["client_id", "client_secret"], '
               'headers = [{ name = "client-id", template = "{client_id}" }, { name = "client-secret", template = "{client_secret}" }] },\n]\n\n'
               '[auth.operations]\nwidget_get = "bearer"\n\n[cases]\nauth = "session"\nconfig = { user = "u-1" }\n\n[test]')

    def test_application_cases_carry_parts_token_call_and_joined_header(self):
        workspace = Workspace(MINIMAL, SETTINGS.replace("[test]", self.JOINED))
        try:
            self.assertEqual(workspace.run(), 0)
            for path in sorted(workspace.cases.glob("*.json")):
                case = json.loads(path.read_text(encoding="utf-8"))
                self.assertEqual((case["connection"], case["auth_mode"]), ("application", "oauth2_client_credentials"), path.name)
                self.assertNotIn("scopes", case)
                self.assertEqual(case["config"], {"realm": "atelier"})
                self.assertEqual(case["credentials"], {"parts": {"login": "login-essai", "password": "password-essai"}})
                self.assertEqual(case["token"]["request"], {"method": "POST", "path": "/oauth/token"})
                self.assertEqual(case["token"]["response"]["body"], {"access_token": "jeton-essai", "token_type": "Bearer", "expires_in": 3600})
                self.assertEqual(case["request"]["headers"]["authorization"], "Bearer jeton-essai")
                # Base64 de « login-essai:password-essai »
                self.assertEqual(case["request"]["headers"]["x-account"], "bG9naW4tZXNzYWk6cGFzc3dvcmQtZXNzYWk=")
            self.assertEqual(workspace.run("--check"), 0)
        finally:
            workspace.close()

    def test_application_without_parts_keeps_the_stored_token_case(self):
        settings = SETTINGS.replace(
            "[test]", '[auth]\nentries = [\n    { kind = "oauth2_client_credentials", apply = "bearer", '
                      'token_url = "https://api.essai.lyxal.test/oauth/token" },\n]\n\n[test]')
        workspace = Workspace(MINIMAL, settings)
        try:
            self.assertEqual(workspace.run(), 0)
            case = json.loads((workspace.cases / "widget_list.json").read_text(encoding="utf-8"))
            self.assertEqual(case["connection"], "oauth")
            self.assertNotIn("token", case)
            self.assertNotIn("credentials", case)
        finally:
            workspace.close()

    SIGNED = ('[auth]\nentries = [\n    { kind = "oauth2_client_credentials", apply = "bearer", '
              'token_url = "https://api.essai.lyxal.test/oauth/token", default_scopes = ["pis"], '
              'token_params = [{ name = "app_id", source = "client_id" }], '
              'request_signature = { scheme = "http_signature_rsa_sha256", key_id = "app.client_id", '
              'digest = "sha-256", request_id_header = "x-request-id" } },\n]\n\n[test]')

    def test_application_with_token_params_replays_its_token_call_and_signs(self):
        workspace = Workspace(MINIMAL, SETTINGS.replace("[test]", self.SIGNED))
        try:
            self.assertEqual(workspace.run(), 0)
            auth = workspace.header()["auth"][0]
            self.assertEqual(auth["token_params"], [{"name": "app_id", "source": "client_id"}])
            self.assertEqual(auth["request_signature"]["request_id_header"], "x-request-id")
            seen = set()
            for path in sorted(workspace.cases.glob("*.json")):
                case = json.loads(path.read_text(encoding="utf-8"))
                self.assertEqual((case["connection"], case["auth_mode"]), ("application", "oauth2_client_credentials"), path.name)
                # Aucune partie saisie : pas de « credentials » ; le champ exigé est cherché dans
                # le formulaire de la demande de jeton
                self.assertNotIn("credentials", case)
                self.assertEqual(case["token"]["request"], {
                    "method": "POST", "path": "/oauth/token",
                    "body_contains": ["grant_type=client_credentials", "app_id=client-essai"]})
                body = any(key.startswith("body_") for key in case["request"])
                self.assertEqual(case["signature"], {
                    "key_id": "client-essai",
                    "headers": "(request-target) date digest x-request-id" if body else "(request-target) date x-request-id"}, path.name)
                seen.add(body)
            self.assertEqual(seen, {True, False})
            self.assertEqual(workspace.run("--check"), 0)
        finally:
            workspace.close()

    def test_token_params_refuse_a_source_outside_the_closed_list(self):
        workspace = Workspace(MINIMAL, SETTINGS.replace("[test]", self.SIGNED.replace('source = "client_id"', 'source = "client_secret"')))
        try:
            self.assertNotEqual(workspace.run(), 0)
        finally:
            workspace.close()

    def test_token_params_accept_a_fixed_text(self):
        workspace = Workspace(MINIMAL, SETTINGS.replace("[test]", self.SIGNED.replace('source = "client_id"', 'value = "fixe-1"')))
        try:
            self.assertEqual(workspace.run(), 0)
            case = json.loads((workspace.cases / "widget_get.json").read_text(encoding="utf-8"))
            self.assertIn("app_id=fixe-1", case["token"]["request"]["body_contains"])
        finally:
            workspace.close()

    def test_token_params_accept_a_fixed_address_encoded_in_the_form(self):
        workspace = Workspace(MINIMAL, SETTINGS.replace("[test]", self.SIGNED.replace('source = "client_id"', 'value = "https://api.essai.lyxal.test"')))
        try:
            self.assertEqual(workspace.run(), 0)
            case = json.loads((workspace.cases / "widget_get.json").read_text(encoding="utf-8"))
            self.assertIn("app_id=https%3A%2F%2Fapi.essai.lyxal.test", case["token"]["request"]["body_contains"])
        finally:
            workspace.close()

    def test_unsigned_means_carry_no_signature(self):
        workspace = Workspace(MINIMAL, SETTINGS)
        try:
            self.assertEqual(workspace.run(), 0)
            for path in sorted(workspace.cases.glob("*.json")):
                self.assertNotIn("signature", json.loads(path.read_text(encoding="utf-8")), path.name)
        finally:
            workspace.close()

    def test_session_cases_expect_the_joined_headers(self):
        workspace = Workspace(MINIMAL, SETTINGS.replace("[test]", self.SESSION))
        try:
            self.assertEqual(workspace.run(), 0)
            case = json.loads((workspace.cases / "widget_get.json").read_text(encoding="utf-8"))
            self.assertEqual(case["login"]["request"]["headers"],
                             {"client-id": "client-id-essai", "api-version": "2025-01-15", "content-type": "application/json"})
            self.assertEqual(case["login"]["request"]["body_json"], {"user": "u-1"})
            self.assertEqual(case["request"]["headers"], {
                "authorization": "Bearer jeton-session-essai", "client-id": "client-id-essai", "client-secret": "client-secret-essai"})
            # Opération réservée au moyen session ; les autres restent ouvertes aux deux moyens
            operations = workspace.operations()
            self.assertEqual(operations["widget_get"]["http"]["auth"], "bearer")
            self.assertNotIn("auth", operations["widget_list"]["http"])
            self.assertEqual(workspace.run("--check"), 0)
        finally:
            workspace.close()

    def test_reserved_operations_are_checked(self):
        refused = (
            ('widget_get = "bearer"', 'widget_delete = "bearer"'),          # opération inconnue
            ('widget_get = "bearer"', 'widget_get = "api_key_header"'),     # moyen absent de [auth] entries
            ('auth = "session"', 'auth = "composite_key"'),                 # cas d'un moyen qui n'appelle pas l'opération
        )
        for old, new in refused:
            workspace = Workspace(MINIMAL, SETTINGS.replace("[test]", self.SESSION.replace(old, new)))
            try:
                self.assertNotEqual(workspace.run(), 0, new)
            finally:
                workspace.close()


class LotF1(unittest.TestCase):
    """Formats du lot F1 : pagination par total, fin par page vide, adresse relative de la page
    suivante, refus rendu dans un succès (`success_code`), contenus de fichier en Base64
    (`[inputs] base64_content`)."""

    def listed(self, extra: dict, example: dict | None = None) -> dict:
        spec = copy.deepcopy(MINIMAL)
        get = spec["paths"]["/v1/widgets"]["get"]
        get["parameters"] = [{"name": "page", "in": "query", "schema": {"type": "integer", "minimum": 1}},
                             {"name": "pageSize", "in": "query", "schema": {"type": "integer", "minimum": 1, "maximum": 50}}]
        content = get["responses"]["200"]["content"]["application/json"]
        content["schema"]["properties"] = {
            "data": {"type": "array", "items": {"type": "object", "properties": {"id": {"type": "string"}}}}, **extra}
        if example is not None:
            content["example"] = example
        return spec

    def generated(self, spec: dict, settings: str) -> tuple[dict, dict, str]:
        workspace = Workspace(spec, SETTINGS.replace("[test]", settings + "\n\n[test]"))
        try:
            self.assertEqual(workspace.run(), 0)
            self.assertEqual(workspace.run("--check"), 0)
            case = json.loads((workspace.cases / "widget_list.json").read_text(encoding="utf-8"))
            return workspace.operations(), case, (workspace.directory / "coverage.md").read_text(encoding="utf-8")
        finally:
            workspace.close()

    def test_pages_counted_up_to_the_total(self):
        spec = self.listed({"meta": {"type": "object", "properties": {"total": {"type": "integer"}}}})
        operations, case, _ = self.generated(spec, (
            '[pagination.operations]\nwidget_list = { style = "page_number", param = "page", size = "input.page_size", total = "/meta/total" }\n\n'
            '[inputs.defaults.widget_list]\npage_size = 20'))
        listed = operations["widget_list"]
        self.assertEqual(listed["pagination"], {"style": "page_number", "param": "page", "size": "input.page_size", "total": "/meta/total"})
        self.assertEqual(listed["input"]["fields"]["page_size"]["default"], 20)
        # Cas : une page d'un élément sous un total plus grand, la page suivante est attendue
        self.assertEqual(case["input"], {"page_size": 1})
        self.assertEqual(case["response"]["body"]["meta"]["total"], generate.CASE_TOTAL)
        self.assertEqual(case["next"], {"page": 2})

    def test_offsets_counted_up_to_the_total(self):
        spec = self.listed({"total": {"type": "integer"}})
        spec["paths"]["/v1/widgets"]["get"]["parameters"] = [{"name": "offset", "in": "query", "schema": {"type": "integer", "minimum": 0}}]
        operations, case, _ = self.generated(spec, '[pagination.operations]\nwidget_list = { style = "offset_limit", param = "offset", total = "/total" }')
        self.assertEqual(operations["widget_list"]["pagination"], {"style": "offset_limit", "param": "offset", "total": "/total"})
        self.assertEqual(case["next"], {"offset": len(case["output"]["widgets"])})

    def test_token_list_ends_on_an_empty_page(self):
        spec = self.listed({"token": {"type": "string"}})
        spec["paths"]["/v1/widgets"]["get"]["parameters"] = [{"name": "token", "in": "query", "schema": {"type": "string"}}]
        settings = '[pagination.operations]\nwidget_list = { style = "cursor_param", param = "token", next = "/token", stop_on_empty = true }\n\n[secrets.exceptions]\ntoken = "jeton de la page suivante"'
        operations, case, _ = self.generated(spec, settings)
        self.assertEqual(operations["widget_list"]["pagination"],
                         {"style": "cursor_param", "param": "token", "next": "/token", "stop_on_empty": True})
        self.assertEqual(case["next"], {"token": case["response"]["body"]["token"]})
        self.assertTrue(case["output"]["widgets"])
        # Page vide : le jeton rendu n'annonce aucune suite
        spec = self.listed({"token": {"type": "string"}}, {"data": [], "token": "encore"})
        spec["paths"]["/v1/widgets"]["get"]["parameters"] = [{"name": "token", "in": "query", "schema": {"type": "string"}}]
        _, case, _ = self.generated(spec, settings)
        self.assertEqual(case["output"], {"widgets": []})
        self.assertNotIn("next", case)

    def test_relative_next_address_is_declared(self):
        extra = {"pagination": {"type": "object", "properties": {"next_uri": {"type": "string"}}}}
        settings = '[pagination.operations]\nwidget_list = { style = "next_url", next = "/pagination/next_uri" }'
        spec = self.listed(extra, {"data": [{"id": "w1"}], "pagination": {"next_uri": "/v1/widgets?after=w1"}})
        operations, case, coverage = self.generated(spec, settings)
        listed = operations["widget_list"]
        self.assertNotIn("functions", listed)
        self.assertEqual(listed["pagination"], {"style": "next_url", "next": "/pagination/next_uri"})
        self.assertEqual(listed["output"], {"pointer": "/data", "key": "widgets"})
        self.assertIn("errors", listed)
        self.assertEqual(case["output"], {"widgets": [{"id": "w1"}]})
        self.assertEqual(case["next"], {"url": "/v1/widgets?after=w1"})
        self.assertNotIn("fonction propre", coverage)
        # Mot nu de l'exemple : aucune suite
        spec = self.listed(extra, {"data": [{"id": "w1"}], "pagination": {"next_uri": "null"}})
        _, case, _ = self.generated(spec, settings)
        self.assertNotIn("next", case)

    def test_refusal_inside_a_success_is_declared(self):
        spec = self.listed({"codeRetour": {"type": "integer"}, "libelle": {"type": "string"}})
        operations, case, coverage = self.generated(spec, '[errors]\nstyle = "success_code"\ncode = "/codeRetour"\nsuccess = 0')
        for operation in operations.values():
            self.assertEqual(operation["errors"], {"style": "success_code", "code": "/codeRetour", "success": 0})
        # Cas de succès : le corps porte la valeur du succès
        self.assertEqual(case["response"]["body"]["codeRetour"], 0)
        self.assertIn("success_code", coverage)

    def test_base64_content_is_bounded_by_the_request_body(self):
        spec = copy.deepcopy(MINIMAL)
        properties = spec["paths"]["/v1/widgets"]["post"]["requestBody"]["content"]["application/json"]["schema"]["properties"]
        properties["fichierWidget"] = {"type": "string"}
        workspace = Workspace(spec, SETTINGS.replace("[test]", '[inputs]\nbase64_content = ["fichierWidget"]\n\n[test]'))
        try:
            self.assertEqual(workspace.run(), 0)
            fields = workspace.operations()["widget_create"]["input"]["fields"]
            self.assertEqual(fields["fichier_widget"]["pipeline"], [
                {"rule": "max_length", "options": {"max_length": generate.BASE64_CONTENT_MAX}},
                {"rule": "base64", "options": {"url_safe": False, "require_padding": True}}])
            self.assertLess(generate.BASE64_CONTENT_MAX, 4 * 1024 * 1024)
            # Les autres textes gardent leur limite
            self.assertEqual(fields["name"]["pipeline"][0]["options"]["max_length"], 80)
            self.assertIn("base64_content", (workspace.directory / "coverage.md").read_text(encoding="utf-8"))
        finally:
            workspace.close()

    def test_unknown_base64_content_is_refused(self):
        for value in ('["absent"]', '"fichierWidget"'):
            workspace = Workspace(MINIMAL, SETTINGS.replace("[test]", f"[inputs]\nbase64_content = {value}\n\n[test]"))
            try:
                self.assertNotEqual(workspace.run(), 0, value)
            finally:
                workspace.close()


class Repository(unittest.TestCase):
    def test_test_openapi_is_reproduced(self):
        self.assertEqual(generate.main([str(TEST_OPENAPI), "--check"]), 0)


class LotC7Bis(unittest.TestCase):
    """Cas enregistrés ajoutés au lot C7 bis : en-tête attendu d'un moyen `basic` (identifiant et
    mot de passe fictifs de la connexion du rejeu : Boxtal) ; plusieurs types déclarés ensemble
    (`type: [string, object]` : Sendcloud, Weezevent)."""

    def test_declared_type_lists_with_a_scalar_allow_those_types(self):
        spec = copy.deepcopy(MINIMAL)
        schema = spec["paths"]["/v1/widgets"]["post"]["requestBody"]["content"]["application/json"]["schema"]
        schema["properties"]["body"] = {"type": ["string", "object", "null"]}
        schema["properties"]["code"] = {"type": ["integer", "string"]}
        schema["properties"]["shape"] = {"type": ["object", "array"]}
        schema["properties"]["label"] = {"type": ["string", None], "maxLength": 20}
        schema["required"] = ["code"]
        workspace = Workspace(spec, SETTINGS)
        try:
            self.assertEqual(workspace.run(), 0)
            fields = workspace.operations()["widget_create"]["input"]["fields"]
            self.assertEqual(fields["body"], {
                "pipeline": [{"rule": "allowed_types", "options": {"allowed_types": ["object", "string"]}}], "nullable": True})
            self.assertEqual(fields["code"]["pipeline"],
                             [{"rule": "allowed_types", "options": {"allowed_types": ["int", "string"]}}])
            # Objet ou liste : forme la plus large, bornée par sa taille sérialisée
            self.assertEqual(fields["shape"]["pipeline"], [{"rule": "max_serialized_length", "options": {"max_length": 65536}}])
            # `null` sans guillemets : texte qui peut être nul
            self.assertTrue(fields["label"]["nullable"])
            self.assertEqual(fields["label"]["pipeline"][0]["rule"], "required_string")
            # Valeur d'exemple d'une entrée exigée : un des types admis
            case = json.loads((workspace.cases / "widget_create.json").read_text(encoding="utf-8"))
            self.assertEqual(case["input"]["code"], "exemple")
            self.assertEqual(workspace.run("--check"), 0)
        finally:
            workspace.close()

    def test_basic_cases_expect_the_authorization_header(self):
        settings = SETTINGS.replace(
            "[test]", '[auth]\nentries = [\n    { kind = "basic", apply = "basic" },\n]\n\n[cases]\nauth = "basic"\n\n[test]')
        workspace = Workspace(MINIMAL, settings)
        try:
            self.assertEqual(workspace.run(), 0)
            for name in ("widget_list", "widget_create", "widget_get"):
                case = json.loads((workspace.cases / f"{name}.json").read_text(encoding="utf-8"))
                self.assertEqual((case["connection"], case["auth_mode"]), ("static", "basic"))
                self.assertEqual(case["request"]["headers"]["authorization"],
                                 "Basic aWRlbnRpZmlhbnQtZXNzYWk6bW90LWRlLXBhc3NlLWVzc2Fp")
            self.assertEqual(workspace.run("--check"), 0)
        finally:
            workspace.close()

    def test_merge_alternatives_admits_the_properties_of_every_form(self):
        spec = copy.deepcopy(MINIMAL)
        schema = spec["paths"]["/v1/widgets"]["post"]["requestBody"]["content"]["application/json"]["schema"]
        schema["properties"]["order"] = {"allOf": [
            {"type": "object", "properties": {"parcels": {"type": "integer"}}},
            {"oneOf": [{"type": "object", "properties": {"order_id": {"type": "string"}}, "required": ["order_id"]},
                       {"type": "object", "properties": {"order_number": {"type": "string"}}, "required": ["order_number"]}]}]}
        for settings, expected in ((SETTINGS, ["parcels"]),
                                   (SETTINGS.replace("[test]", "[inputs]\nmerge_alternatives = true\n\n[test]"),
                                    ["order_id", "order_number", "parcels"])):
            workspace = Workspace(spec, settings)
            try:
                self.assertEqual(workspace.run(), 0)
                order = workspace.operations()["widget_create"]["input"]["fields"]["order"]["pipeline"][1]["options"]["schema"]
                self.assertEqual(sorted(order["fields"]), expected)
                # Formes au choix : aucune propriété exigée
                self.assertFalse(any(field.get("required") for field in order["fields"].values()))
                self.assertEqual(workspace.run("--check"), 0)
            finally:
                workspace.close()
        workspace = Workspace(spec, SETTINGS.replace("[test]", '[inputs]\nmerge_alternatives = "oui"\n\n[test]'))
        try:
            self.assertEqual(workspace.run(), 2)
        finally:
            workspace.close()


class LotC7Quater(unittest.TestCase):
    """Lot C7 quater (Infomaniak, OpenAPI 3.1) : paramètre référencé dont le schéma est précisé à
    côté de la référence (`{"$ref": ".../Page", "schema": {"default": 1}}`)."""

    def test_schema_written_beside_a_parameter_reference_completes_it(self):
        spec = copy.deepcopy(MINIMAL)
        spec["components"]["parameters"] = {
            "PerPage": {"name": "per_page", "in": "query", "schema": {"type": "integer", "maximum": 100}},
            "OrderBy": {"name": "order_by", "in": "query", "schema": {"type": "string"}},
            "Lang": {"name": "lang", "in": "query", "schema": {"type": "string", "maxLength": 5}},
            "Sort": {"name": "sort", "in": "query", "schema": {"type": "string", "enum": ["asc", "desc"]}},
        }
        spec["paths"]["/v1/widgets"]["get"]["parameters"] += [
            {"$ref": "#/components/parameters/PerPage", "schema": {"minimum": 1}},
            {"$ref": "#/components/parameters/OrderBy", "schema": {"enum": ["name", "id"]}},
            {"$ref": "#/components/parameters/Lang"},
            # Schéma qui n'est pas un objet : celui du paramètre référencé reste
            {"$ref": "#/components/parameters/Sort", "schema": []},
        ]
        workspace = Workspace(spec, SETTINGS)
        try:
            self.assertEqual(workspace.run(), 0)
            fields = workspace.operations()["widget_list"]["input"]["fields"]
            # Type et borne du paramètre référencé gardés, borne écrite à côté ajoutée
            self.assertEqual(fields["per_page"]["pipeline"],
                             [{"rule": "integer", "options": {"min_value": 1, "max_value": 100}}])
            self.assertEqual(fields["order_by"]["pipeline"],
                             [{"rule": "enum", "options": {"allowed": ["name", "id"], "case_sensitive": True}}])
            self.assertEqual(fields["sort"]["pipeline"],
                             [{"rule": "enum", "options": {"allowed": ["asc", "desc"], "case_sensitive": True}}])
            # Référence seule : inchangée
            self.assertEqual(fields["lang"]["pipeline"][0]["options"]["max_length"], 5)
            self.assertEqual(workspace.run("--check"), 0)
        finally:
            workspace.close()

    def test_values_written_with_their_quotes_lose_them(self):
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/widgets"]["get"]["parameters"] += [
            {"name": "kind", "in": "query", "schema": {"type": "string", "enum": ['"dbaas"', '"kaas"']}},
            # Une valeur nue dans la liste : rien n'est retiré
            {"name": "mode", "in": "query", "schema": {"type": "string", "enum": ['"a"', "b"]}},
        ]
        workspace = Workspace(spec, SETTINGS)
        try:
            self.assertEqual(workspace.run(), 0)
            fields = workspace.operations()["widget_list"]["input"]["fields"]
            self.assertEqual(fields["kind"]["pipeline"],
                             [{"rule": "enum", "options": {"allowed": ["dbaas", "kaas"], "case_sensitive": True}}])
            self.assertEqual(fields["mode"]["pipeline"][0]["options"]["allowed"], ['"a"', "b"])
            self.assertIn("guillemets retirés", (workspace.directory / "coverage.md").read_text(encoding="utf-8"))
            self.assertEqual(workspace.run("--check"), 0)
        finally:
            workspace.close()


class LotC7Quinquies(unittest.TestCase):
    """Corrections de la relecture de la PR 331 : liste paginée dont la description ne déclare pas
    une liste au pointeur de la sortie (Infomaniak : `data` booléen ou objet d'un seul élément)."""

    PAGED = """
[pagination]
default = { style = "page_number", param = "page", size = "input.per_page" }

[output.operations]
widget_list = { pointer = "/data", key = "widgets" }
gadget_list = { pointer = "/data", key = "gadgets" }
"""

    @staticmethod
    def paged(data: dict | None) -> dict:
        properties = {"total": {"type": "integer"}}
        if data is not None:
            properties["data"] = data
        return {
            "tags": ["Widgets"],
            "summary": "List",
            "parameters": [{"name": "page", "in": "query", "schema": {"type": "integer"}},
                           {"name": "per_page", "in": "query", "schema": {"type": "integer"}}],
            "responses": {"200": {"description": "ok", "content": {"application/json": {"schema": {
                "type": "object", "properties": properties}}}}},
        }

    def test_declared_list_output_shapes_the_case(self):
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/widgets"]["get"] = self.paged({"type": "object", "properties": {"id": {"type": "string"}}})
        spec["paths"]["/v1/gadgets"] = {"get": self.paged({"type": "boolean"})}
        settings = SETTINGS.replace("[test]", self.PAGED.strip() + "\n\n[test]") + 'gadget_list = "Lister les gadgets"\n'
        workspace = Workspace(spec, settings)
        try:
            self.assertEqual(workspace.run(), 0)
            operations = workspace.operations()
            for name, key in (("widget_list", "widgets"), ("gadget_list", "gadgets")):
                self.assertEqual(operations[name]["output"], {"pointer": "/data", "key": key})
                self.assertEqual(operations[name]["pagination"]["style"], "page_number")
            # Objet décrit : liste d'un élément ; page pleine (per_page = 1) : page suivante
            case = json.loads((workspace.cases / "widget_list.json").read_text(encoding="utf-8"))
            self.assertIsInstance(case["response"]["body"]["data"], list)
            self.assertEqual(len(case["response"]["body"]["data"]), 1)
            self.assertEqual(case["output"]["widgets"], case["response"]["body"]["data"])
            self.assertEqual(case["next"], {"page": case["input"].get("page", 1) + 1})
            # Booléen : liste vide, aucune page suivante
            case = json.loads((workspace.cases / "gadget_list.json").read_text(encoding="utf-8"))
            self.assertEqual(case["response"]["body"]["data"], [])
            self.assertNotIn("next", case)
            report = (workspace.directory / "coverage.md").read_text(encoding="utf-8")
            self.assertIn("n'est pas une liste : mis en liste dans le cas", report)
            self.assertEqual(workspace.run("--check"), 0)
        finally:
            workspace.close()

    def test_described_list_is_left_alone(self):
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/widgets"]["get"] = self.paged({"type": "array", "items": {"type": "object", "properties": {"id": {"type": "string"}}}})
        settings = SETTINGS.replace("[test]", self.PAGED.replace('gadget_list = { pointer = "/data", key = "gadgets" }', "").strip() + "\n\n[test]")
        workspace = Workspace(spec, settings)
        try:
            self.assertEqual(workspace.run(), 0)
            self.assertNotIn("mis en liste", (workspace.directory / "coverage.md").read_text(encoding="utf-8"))
        finally:
            workspace.close()

    def test_list_query_adds_undeclared_paging_parameters(self):
        """[inputs.list_query] (Mailjet) : `Limit` et `Offset` documentés en prose, ajoutés aux
        lectures GET de liste, jamais à une lecture d'une ressource ni à une écriture."""
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/widgets"]["get"]["parameters"] = [
            # Déjà déclaré par la description : gardé tel quel
            {"name": "Limit", "in": "query", "schema": {"type": "integer", "maximum": 50}},
        ]
        del spec["paths"]["/v1/widgets"]["get"]["responses"]["200"]["content"]["application/json"]["schema"]["properties"]["next_cursor"]
        settings = SETTINGS.replace("[test]", """[inputs.list_query]
Limit = { type = "integer", minimum = 1, maximum = 1000 }
Offset = { type = "integer", minimum = 0 }

[pagination]
default = { style = "offset_limit", param = "Offset", size = "input.limit" }

[test]""")
        workspace = Workspace(spec, settings)
        try:
            self.assertEqual(workspace.run(), 0)
            operations = workspace.operations()
            listed = operations["widget_list"]
            self.assertEqual(listed["http"]["query"], {"Limit": "input.limit", "Offset": "input.offset"})
            self.assertEqual(listed["input"]["fields"]["limit"]["pipeline"][0]["options"], {"max_value": 50})
            self.assertEqual(listed["input"]["fields"]["offset"]["pipeline"][0]["options"], {"min_value": 0})
            self.assertEqual(listed["pagination"], {"style": "offset_limit", "param": "Offset", "size": "input.limit"})
            self.assertNotIn("offset", operations["widget_get"]["input"]["fields"])
            self.assertNotIn("offset", operations["widget_create"]["input"]["fields"])
            report = (workspace.directory / "coverage.md").read_text(encoding="utf-8")
            self.assertIn("paramètre de requête Offset ajouté à 1 lectures de liste", report)
            self.assertNotIn("paramètre de requête Limit ajouté", report)
            self.assertEqual(workspace.run("--check"), 0)
        finally:
            workspace.close()

    def test_list_query_skips_a_reading_declared_without_pagination(self):
        """Lecture d'une ressource unique au chemin littéral ([pagination.operations] none) :
        aucun paramètre de liste ajouté."""
        settings = SETTINGS.replace("[test]", """[inputs.list_query]
Offset = { type = "integer", minimum = 0 }

[pagination.operations]
widget_list = { style = "none" }

[test]""") + ('\n# --- Noms stables : table tenue par generate.py (dernière table du fichier) ---\n'
                      '[names]\n"GET /v1/widgets" = "widget_list"\n')
        workspace = Workspace(copy.deepcopy(MINIMAL), settings)
        try:
            self.assertEqual(workspace.run(), 0)
            listed = workspace.operations()["widget_list"]
            self.assertNotIn("offset", listed["input"]["fields"])
            self.assertNotIn("pagination", listed)
        finally:
            workspace.close()

    def test_skip_binary_drops_binary_body_properties(self):
        """[inputs] skip_binary (Front) : pièces jointes binaires déclarées dans un corps JSON,
        que le service n'accepte qu'en multipart : non reprises, au premier niveau et imbriquées."""
        spec = copy.deepcopy(MINIMAL)
        properties = spec["paths"]["/v1/widgets"]["post"]["requestBody"]["content"]["application/json"]["schema"]["properties"]
        properties["attachments"] = {"type": "array", "items": {"type": "string", "format": "binary"}}
        properties["avatar"] = {"type": "string", "format": "binary"}
        properties["comment"] = {"type": "object", "properties": {
            "body": {"type": "string"},
            "attachments": {"type": "array", "items": {"type": "string", "format": "binary"}},
        }}
        workspace = Workspace(spec)
        try:
            self.assertEqual(workspace.run(), 0)
            fields = workspace.operations()["widget_create"]["input"]["fields"]
            self.assertIn("attachments", fields)
            self.assertIn("avatar", fields)
        finally:
            workspace.close()
        workspace = Workspace(spec, SETTINGS.replace("[test]", "[inputs]\nskip_binary = true\n\n[test]"))
        try:
            self.assertEqual(workspace.run(), 0)
            operation = workspace.operations()["widget_create"]
            fields = operation["input"]["fields"]
            self.assertNotIn("attachments", fields)
            self.assertNotIn("avatar", fields)
            self.assertIn("comment", fields)
            self.assertNotIn("attachments", json.dumps(operation))
            self.assertIn("name", fields)
            self.assertEqual(workspace.run("--check"), 0)
        finally:
            workspace.close()

    def test_path_parameter_without_schema_is_a_text(self):
        """Paramètre de chemin sans schéma (Agorapulse) : lu comme un texte, comme le paramètre
        déclaré `type: string` ; sans cela l'entrée ne recevrait qu'un objet, refusé dans un chemin."""
        workspace = Workspace(copy.deepcopy(MINIMAL))
        try:
            self.assertEqual(workspace.run(), 0)
            declared = workspace.operations()["widget_get"]["input"]["fields"]["widget_id"]
        finally:
            workspace.close()
        spec = copy.deepcopy(MINIMAL)
        del spec["paths"]["/v1/widgets/{widget_id}"]["get"]["parameters"][0]["schema"]
        workspace = Workspace(spec)
        try:
            self.assertEqual(workspace.run(), 0)
            self.assertEqual(workspace.operations()["widget_get"]["input"]["fields"]["widget_id"], declared)
            coverage = (workspace.directory / "coverage.md").read_text(encoding="utf-8")
            self.assertIn("paramètre de chemin widget_id sans schéma, lu comme un texte", coverage)
            self.assertEqual(workspace.run("--check"), 0)
        finally:
            workspace.close()

    def test_list_query_refuses_a_malformed_setting(self):
        settings = SETTINGS.replace("[test]", '[inputs.list_query]\nLimit = { type = "array" }\n\n[test]')
        workspace = Workspace(copy.deepcopy(MINIMAL), settings)
        try:
            self.assertNotEqual(workspace.run(), 0)
        finally:
            workspace.close()


class LotC7Sexies(unittest.TestCase):
    def test_body_omitted_drops_named_body_properties(self):
        """[inputs.body_omitted] (lemlist) : propriété de premier niveau du corps d'une opération
        jamais reprise (adresse de rappel), ni en entrée, ni dans le corps, ni dans le cas ; le
        schéma partagé n'est pas touché ; propriété absente, exigée ou opération inconnue refusées."""
        spec = copy.deepcopy(MINIMAL)
        spec["components"]["schemas"] = {"Widget": {
            "type": "object",
            "required": ["name"],
            "properties": {"name": {"type": "string", "maxLength": 80}, "url": {"type": "string", "example": "https://rappel.example/x"}},
        }}
        media = spec["paths"]["/v1/widgets"]["post"]["requestBody"]["content"]["application/json"]
        media["schema"] = {"$ref": "#/components/schemas/Widget"}
        media["example"] = {"name": "essai", "url": "https://rappel.example/x"}
        spec["paths"]["/v1/widgets/{widget_id}"]["put"] = {
            "tags": ["Widgets"],
            "summary": "Replace a widget",
            "parameters": [{"name": "widget_id", "in": "path", "required": True, "schema": {"type": "string"}}],
            "requestBody": {"content": {"application/json": {"schema": {"$ref": "#/components/schemas/Widget"}}}},
            "responses": {"200": {"description": "ok", "content": {"application/json": {"schema": {
                "type": "object", "properties": {"id": {"type": "string"}}}}}}},
        }
        base = SETTINGS + 'widget_update = "Remplacer un widget"\n'

        def settings(table: str) -> str:
            return base.replace("[test]", f"[inputs.body_omitted]\n{table}\n\n[test]")

        workspace = Workspace(spec, settings('"POST /v1/widgets" = ["url"]'))
        try:
            self.assertEqual(workspace.run(), 0)
            operations = workspace.operations()
            created = operations["widget_create"]
            self.assertNotIn("url", created["input"]["fields"])
            self.assertIn("name", created["input"]["fields"])
            self.assertNotIn("url", created["http"]["body"]["json"])
            case = json.loads((workspace.cases / "widget_create.json").read_text(encoding="utf-8"))
            self.assertNotIn("rappel.example", json.dumps(case))
            # Schéma partagé intact : l'autre opération garde la propriété
            self.assertIn("url", operations["widget_update"]["input"]["fields"])
            self.assertIn("[inputs.body_omitted]", (workspace.directory / "coverage.md").read_text(encoding="utf-8"))
            self.assertEqual(workspace.run("--check"), 0)
        finally:
            workspace.close()
        for table in ('"POST /v1/widgets" = ["absent"]', '"POST /v1/widgets" = ["name"]',
                      '"DELETE /v1/widgets" = ["url"]', '"GET /v1/widgets" = ["url"]', '"POST /v1/widgets" = []'):
            workspace = Workspace(spec, settings(table))
            try:
                self.assertEqual(workspace.run(), 2, table)
            finally:
                workspace.close()

    def test_body_omitted_drops_a_property_of_a_nested_object(self):
        """[inputs.body_omitted] « objet/propriété » (lot C8 b, Zoom : mot de passe d'une personne
        créée) : seule la propriété de l'objet est retirée, dans l'entrée et dans le cas ;
        propriété absente, exigée ou parent sans propriétés décrites refusés."""
        spec = copy.deepcopy(MINIMAL)
        spec["components"]["schemas"] = {"Info": {
            "type": "object",
            "required": ["email"],
            "properties": {"email": {"type": "string", "example": "camille@exemple.test"}, "mot": {"type": "string", "example": "a-ne-pas-reprendre"}},
        }}
        media = spec["paths"]["/v1/widgets"]["post"]["requestBody"]["content"]["application/json"]
        media["schema"] = {"type": "object", "required": ["name", "info"], "properties": {
            "name": {"type": "string", "maxLength": 80}, "info": {"$ref": "#/components/schemas/Info"}}}
        media["example"] = {"name": "essai", "info": {"email": "camille@exemple.test", "mot": "a-ne-pas-reprendre"}}

        def settings(table: str) -> str:
            return SETTINGS.replace("[test]", f'[inputs.body_omitted]\n"POST /v1/widgets" = {table}\n\n[test]')

        workspace = Workspace(spec, settings('["info/mot"]'))
        try:
            self.assertEqual(workspace.run(), 0)
            fields = workspace.operations()["widget_create"]["input"]["fields"]["info"]["pipeline"][-1]["options"]["schema"]["fields"]
            self.assertEqual(sorted(fields), ["email"])
            case = (workspace.cases / "widget_create.json").read_text(encoding="utf-8")
            self.assertIn("camille@exemple.test", case)
            self.assertNotIn("a-ne-pas-reprendre", case)
        finally:
            workspace.close()
        for table in ('["info/absent"]', '["info/email"]', '["name/mot"]', '["info/"]'):
            workspace = Workspace(spec, settings(table))
            try:
                self.assertEqual(workspace.run(), 2, table)
            finally:
                workspace.close()

    def test_composite_key_case_carries_parts_and_headers(self):
        """Cas d'un moyen `composite_key` ([cases] auth) : parties fictives saisies
        (`credentials.parts`) et en-têtes composés attendus dans la requête de chaque cas."""
        settings = SETTINGS.replace(
            "[test]", '[auth]\nentries = [\n    { kind = "composite_key", apply = "composite_key", parts = ["application_id", "api_key"], '
            'headers = [{ name = "x-essai-application", template = "{application_id}" }, { name = "x-essai-key", template = "{api_key}" }] },\n]\n\n'
            '[cases]\nauth = "composite_key"\n\n[test]')
        workspace = Workspace(MINIMAL, settings)
        try:
            self.assertEqual(workspace.run(), 0)
            for path in sorted(workspace.cases.glob("*.json")):
                case = json.loads(path.read_text(encoding="utf-8"))
                self.assertEqual(case["connection"], "static", path.name)
                self.assertEqual(case["auth_mode"], "composite_key", path.name)
                self.assertEqual(case["credentials"], {"parts": {"application_id": "application-id-essai", "api_key": "api-key-essai"}}, path.name)
                self.assertEqual(case["request"]["headers"]["x-essai-application"], "application-id-essai", path.name)
                self.assertEqual(case["request"]["headers"]["x-essai-key"], "api-key-essai", path.name)
                self.assertNotIn("authorization", case["request"]["headers"], path.name)
            self.assertEqual(workspace.run("--check"), 0)
        finally:
            workspace.close()

    def test_body_key_fields_are_never_inputs(self):
        """Moyen `body_key` : champs secrets retirés des entrées, posés au premier niveau du corps
        attendu ; membre fixé sous la clé « * » dans l'opération qui le décrit."""
        spec = copy.deepcopy(MINIMAL)
        post = spec["paths"]["/v1/widgets"]["post"]
        spec["paths"] = {"/v1/widgets": {"post": post}}
        schema = {"type": "object", "required": ["Jeton", "name"], "properties": {
            "Jeton": {"type": "string"}, "Client": {"type": "string"}, "name": {"type": "string"}}}
        post["requestBody"] = {"content": {"application/json": {"schema": schema, "example": {
            "Jeton": "a-ne-pas-reprendre", "Client": "exemple", "name": "Vis"}}}}
        settings = SETTINGS.replace('widget_list = "Lister les widgets"\n', "").replace('widget_get = "Lire un widget"\n', "").replace(
            "widget_list", "widget_create").replace(
            "[test]", '[auth]\nentries = [\n    { kind = "body_key", apply = "body_key", parts = ["token"], '
            'body_key = { format = "json", fields = { Jeton = "token" } } },\n]\n\n'
            '[inputs.fixed."*"]\nClient = "Lyxal OS"\n\n[test]')
        workspace = Workspace(spec, settings)
        try:
            self.assertEqual(workspace.run(), 0)
            operation = workspace.operations()["widget_create"]
            self.assertEqual(sorted(operation["input"]["fields"]), ["name"])
            text = (workspace.cases / "widget_create.json").read_text(encoding="utf-8")
            self.assertNotIn("a-ne-pas-reprendre", text)
            case = json.loads(text)
            self.assertEqual(case["credentials"], {"parts": {"token": "token-essai"}})
            self.assertEqual(case["request"]["body_json"], {"Jeton": "token-essai", "Client": "Lyxal OS", "name": case["input"]["name"]})
            self.assertEqual(workspace.run("--check"), 0)
        finally:
            workspace.close()

    def test_get_login_has_no_body(self):
        """Moyen `session` connecté en `GET` et jeton posé dans un en-tête propre (Beds24)."""
        settings = SETTINGS.replace(
            "[test]", '[auth]\nentries = [\n    { kind = "session", apply = "api_key_header", header = "token", parts = ["refresh_token"], '
            'login = { method = "GET", url = "https://api.exemple.test/login", headers = [{ name = "refreshtoken", template = "{refresh_token}" }], '
            'token = "/token", ttl_seconds = 1200 } },\n]\n\n[cases]\nauth = "session"\n\n[test]')
        workspace = Workspace(MINIMAL, settings)
        try:
            self.assertEqual(workspace.run(), 0)
            for path in sorted(workspace.cases.glob("*.json")):
                case = json.loads(path.read_text(encoding="utf-8"))
                self.assertEqual(case["login"]["request"], {"method": "GET", "path": "/login", "headers": {"refreshtoken": "refresh-token-essai"}}, path.name)
                self.assertEqual(case["request"]["headers"]["token"], "jeton-session-essai", path.name)
        finally:
            workspace.close()


class LotF3(unittest.TestCase):
    """Sortie d'une réponse à une seule liste et pagination sans liste désignée."""

    def generated(self, properties: dict, parameters: list | None = None, extra: str = "", headers: dict | None = None):
        """Code de retour, déclaration de `widget_list` et rapport pour une réponse donnée."""
        spec = copy.deepcopy(MINIMAL)
        operation = spec["paths"]["/v1/widgets"]["get"]
        operation["parameters"] = [{"name": n, "in": "query", "schema": {"type": "integer"}} for n in parameters or []]
        operation["responses"]["200"]["content"]["application/json"]["schema"] = {"type": "object", "properties": properties}
        if headers:
            operation["responses"]["200"]["headers"] = headers
        workspace = Workspace(spec, SETTINGS.replace("[test]", extra + "\n[test]"))
        try:
            errors = io.StringIO()
            with contextlib.redirect_stderr(errors), contextlib.redirect_stdout(io.StringIO()):
                code = workspace.run()
            if code != 0:
                return code, None, errors.getvalue()
            with contextlib.redirect_stdout(io.StringIO()):
                self.assertEqual(workspace.run("--check"), 0)
            return code, workspace.operations()["widget_list"], (workspace.directory / "coverage.md").read_text(encoding="utf-8")
        finally:
            workspace.close()

    ROWS = {"type": "array", "items": {"type": "object", "properties": {"id": {"type": "string"}}}}
    TEXT = {"type": "string"}
    INTEGER = {"type": "integer"}
    REDUCED = {"pointer": "/data", "key": "widgets"}

    def test_single_resource_with_one_list_is_returned_whole(self):
        code, declared, report = self.generated({"id": self.TEXT, "name": self.TEXT, "data": self.ROWS})
        self.assertEqual(code, 0)
        self.assertNotIn("output", declared)
        self.assertNotIn("pagination", declared)
        self.assertIn("widget_list : réponse entière (id, name à côté de data)", report)

    def test_envelope_keeps_its_list(self):
        for beside in ({}, {"count": self.INTEGER, "total_count": self.INTEGER}, {"meta": {"type": "object", "properties": {"x": self.TEXT}}},
                       {"object": {"type": "string", "enum": ["list"]}, "url": self.TEXT}, {"success": {"type": "boolean"}},
                       {"@odata.context": self.TEXT}, {"kind": self.TEXT, "etag": self.TEXT}, {"nextPageToken": self.TEXT}):
            code, declared, _ = self.generated({**beside, "data": self.ROWS})
            self.assertEqual((code, declared.get("output")), (0, self.REDUCED), beside)
        # Même nom, autre contenu : ce n'est plus l'enveloppe
        for beside in ({"object": {"type": "string", "enum": ["balance"]}}, {"count": {"type": "object", "properties": {"x": self.TEXT}}},
                       {"status": self.TEXT}, {"success": self.TEXT}, {"type": self.TEXT}):
            code, declared, _ = self.generated({**beside, "data": self.ROWS})
            self.assertEqual((code, declared.get("output")), (0, None), beside)

    def test_envelope_setting(self):
        properties = {"echo": self.TEXT, "data": self.ROWS}
        self.assertNotIn("output", self.generated(properties)[1])
        self.assertEqual(self.generated(properties, extra='[output]\nenvelope = ["echo"]\n')[1]["output"], self.REDUCED)
        self.assertEqual(self.generated(properties, extra='[output.operations]\nwidget_list = { pointer = "/data", key = "rows" }\n')[1]["output"],
                         {"pointer": "/data", "key": "rows"})
        for wrong in ('"echo"', "[1]"):
            self.assertEqual(self.generated(properties, extra=f"[output]\nenvelope = {wrong}\n")[0], 2, wrong)

    def test_described_pagination_keeps_the_list(self):
        properties = {"team": self.TEXT, "data": self.ROWS}
        code, declared, _ = self.generated(properties, ["limit", "offset"])
        self.assertEqual((code, declared["output"], declared["pagination"]["style"]), (0, self.REDUCED, "offset_limit"))

    def test_common_pagination_proves_nothing(self):
        default = '[pagination]\ndefault = { style = "next_url", next = "/paging/next" }\n'
        code, declared, _ = self.generated({"team": self.TEXT, "data": self.ROWS}, extra=default)
        self.assertEqual((code, declared.get("output"), declared.get("pagination")), (0, None, None))
        paging = {"type": "object", "properties": {"next": self.TEXT}}
        code, declared, _ = self.generated({"team": self.TEXT, "paging": paging, "data": self.ROWS}, extra=default)
        self.assertEqual((declared["output"], declared["pagination"]["style"]), (self.REDUCED, "next_url"))
        link = '[pagination]\ndefault = { style = "link_header" }\n'
        self.assertNotIn("pagination", self.generated({"team": self.TEXT, "data": self.ROWS}, extra=link)[1])
        declared = self.generated({"team": self.TEXT, "data": self.ROWS}, extra=link, headers={"Link": {"schema": self.TEXT}})[1]
        self.assertEqual((declared["output"], declared["pagination"]["style"]), (self.REDUCED, "link_header"))

    def test_pagination_without_designated_list_stops_generation(self):
        # Deux listes : aucune n'est choisie, la page suivante ne serait jamais demandée
        properties = {"files": self.ROWS, "commits": self.ROWS}
        code, _, errors = self.generated(properties, ["limit", "offset"])
        self.assertEqual(code, 2)
        self.assertIn("pagination sans liste d'éléments désignée", errors)
        self.assertIn("widget_list (offset_limit", errors)
        code, declared, _ = self.generated(properties, ["limit", "offset"], '[output.operations]\nwidget_list = { pointer = "/files", key = "files" }\n')
        self.assertEqual((code, declared["pagination"]["style"]), (0, "offset_limit"))
        code, declared, _ = self.generated(
            properties, ["limit", "offset"],
            '[pagination.operations]\nwidget_list = { style = "offset_limit", param = "offset", size = "input.limit", items = "/files" }\n')
        self.assertEqual((code, declared.get("output"), declared["pagination"]["items"]), (0, None, "/files"))
        code, declared, _ = self.generated(properties, ["limit", "offset"], '[pagination.operations]\nwidget_list = { style = "none" }\n')
        self.assertEqual((code, declared.get("pagination")), (0, None))

    def test_array_response_needs_no_pointer(self):
        spec = copy.deepcopy(MINIMAL)
        operation = spec["paths"]["/v1/widgets"]["get"]
        operation["parameters"] = [{"name": n, "in": "query", "schema": {"type": "integer"}} for n in ("limit", "offset")]
        operation["responses"]["200"]["content"]["application/json"]["schema"] = self.ROWS
        workspace = Workspace(spec)
        try:
            self.assertEqual(workspace.run(), 0)
            self.assertEqual(workspace.operations()["widget_list"]["pagination"]["style"], "offset_limit")
        finally:
            workspace.close()


class LotC7Septies(unittest.TestCase):
    """Documents JSON:API (`application/vnd.api+json` : Livestorm, Ankorstore) : type de contenu
    déclaré, attributs et relations en entrées, enveloppe écrite par le gabarit du corps."""

    JSON_API = "application/vnd.api+json"
    NAME = {"name": {"type": "string", "maxLength": 80}, "size": {"type": "integer", "minimum": 1}}

    def generated(self, data: dict, method: str = "post", example=None, media: str = JSON_API, extra: str = "", body: dict | None = None):
        """Déclaration et cas de l'écriture d'un widget dont le corps est `{ data }`, et rapport."""
        spec = copy.deepcopy(MINIMAL)
        path = "/v1/widgets" if method == "post" else "/v1/widgets/{widget_id}"
        content = {"schema": body or {"type": "object", "required": ["data"], "properties": {"data": data}}}
        if example is not None:
            content["example"] = example
        operation = {"tags": ["Widgets"], "summary": "Write a widget", "requestBody": {"content": {media: content}},
                     "responses": {"200": {"description": "ok", "content": {media: {"schema": {"type": "object", "properties": {"data": {"type": "object"}}}}}}}}
        if method != "post":
            operation["parameters"] = copy.deepcopy(spec["paths"][path]["get"]["parameters"])
        spec["paths"][path][method] = operation
        workspace = Workspace(spec, SETTINGS + extra)
        try:
            with contextlib.redirect_stdout(io.StringIO()):
                self.assertEqual(workspace.run(), 0)
                self.assertEqual(workspace.run("--check"), 0)
            name = "widget_create" if method == "post" else "widget_update"
            case = json.loads((workspace.cases / f"{name}.json").read_text(encoding="utf-8"))
            return workspace.operations()[name], case, (workspace.directory / "coverage.md").read_text(encoding="utf-8")
        finally:
            workspace.close()

    def resource(self, **members) -> dict:
        return {"type": "object", "required": ["type", "attributes"], "properties": {
            "type": {"type": "string", "enum": ["widgets"]},
            "attributes": {"type": "object", "required": ["name"], "properties": self.NAME}, **members}}

    def test_attributes_and_relationships_become_inputs(self):
        owner = {"type": "object", "properties": {"data": {"type": "object"}}}
        declared, case, _ = self.generated(
            self.resource(relationships={"type": "object", "properties": {"owner": owner}}),
            example={"data": {"type": "widgets", "attributes": {"name": "Vis"}, "relationships": {"owner": {"data": {"id": "p1"}}}}})
        self.assertEqual(sorted(declared["input"]["fields"]), ["name", "owner", "size"])
        self.assertTrue(declared["input"]["fields"]["name"]["required"])
        self.assertEqual(declared["http"]["headers"], {"content-type": self.JSON_API})
        self.assertEqual(declared["http"]["body"], {"json": {"data": {
            "type": "widgets", "attributes": {"name": "input.name", "size": "input.size"},
            "relationships": {"$optional": {"owner": "input.owner"}}}}})
        self.assertEqual(case["input"], {"name": "Vis", "owner": {"data": {"id": "p1"}}})
        self.assertEqual(case["request"]["headers"]["content-type"], self.JSON_API)
        self.assertEqual(case["request"]["body_json"], {"data": {
            "type": "widgets", "attributes": {"name": "Vis"}, "relationships": {"owner": {"data": {"id": "p1"}}}}})
        self.assertEqual(case["response"]["headers"]["content-type"], self.JSON_API)

    def test_type_is_fixed_only_when_the_description_gives_one_value(self):
        for kind in ({"const": "widgets"}, {"enum": ["widgets"]}, {"type": "string", "default": "widgets"}):
            declared, _, _ = self.generated(self.resource(type=kind))
            self.assertEqual(declared["http"]["body"]["json"]["data"]["type"], "widgets", kind)
            self.assertNotIn("type", declared["input"]["fields"])
        for kind in ({"type": "string", "enum": ["widgets", "tools"]}, {"type": "string", "example": "widgets"}):
            declared, _, _ = self.generated(self.resource(type=kind))
            self.assertEqual(declared["http"]["body"]["json"]["data"]["type"], "input.type", kind)
            self.assertTrue(declared["input"]["fields"]["type"]["required"])

    def test_identifier_of_a_patch_is_the_one_of_the_path(self):
        declared, case, _ = self.generated(self.resource(id={"type": "string"}), method="patch",
                                           example={"data": {"type": "widgets", "id": "autre", "attributes": {"name": "Vis"}}})
        self.assertEqual(sorted(declared["input"]["fields"]), ["name", "size", "widget_id"])
        self.assertEqual(declared["http"]["body"]["json"]["data"]["id"], "input.widget_id")
        self.assertEqual(case["request"]["body_json"]["data"]["id"], case["input"]["widget_id"])
        # Identifiant choisi par l'appelant à la création : une entrée
        declared, _, _ = self.generated(self.resource(id={"type": "string"}))
        self.assertEqual(declared["http"]["body"]["json"]["data"]["id"], "input.id")

    def test_other_documents_keep_their_envelope(self):
        for data in ({"type": "array", "items": self.resource()},
                     {"anyOf": [self.resource(), self.resource(id={"type": "string"})]},
                     {"type": "object", "properties": {"items": {"type": "array", "items": {"type": "string"}}}},
                     self.resource(relationships={"type": "object", "properties": {"name": {"type": "object"}}})):
            declared, _, report = self.generated(data)
            self.assertEqual(declared["http"]["body"], {"json": {"data": "input.data"}})
            self.assertEqual(declared["http"]["headers"], {"content-type": self.JSON_API})
            self.assertIn("POST /v1/widgets : corps JSON:API gardé avec son enveloppe", report)

    def test_required_members_of_an_optional_container(self):
        parcel = {"type": "object", "properties": {"data": {"type": "object"}}}
        relationships = {"type": "object", "required": ["parcel"], "properties": {"parcel": parcel}}
        data = self.resource(relationships=relationships)
        # attributes exigé, relationships facultatif : seul l'attribut obligatoire l'est
        declared, case, report = self.generated(data)
        self.assertTrue(declared["input"]["fields"]["name"]["required"])
        self.assertNotIn("required", declared["input"]["fields"]["parcel"])
        self.assertNotIn("relationships", case["request"]["body_json"]["data"])
        self.assertIn("POST /v1/widgets : relationships facultatif ; fourni, il exige parcel", report)
        # Conteneur exigé : ses enfants obligatoires le sont, il est envoyé tel quel
        declared, _, report = self.generated({**data, "required": ["type", "attributes", "relationships"]})
        self.assertTrue(declared["input"]["fields"]["parcel"]["required"])
        self.assertEqual(declared["http"]["body"]["json"]["data"]["relationships"], {"parcel": "input.parcel"})
        self.assertNotIn("fourni, il exige", report)

    def test_required_attributes_when_the_description_forgets_the_container(self):
        data = {**self.resource(), "required": ["type"]}
        # PATCH : modification partielle, contrat gardé
        declared, case, report = self.generated(data, method="patch")
        self.assertNotIn("required", declared["input"]["fields"]["name"])
        self.assertEqual(case["request"]["body_json"], {"data": {"type": "widgets"}})
        self.assertIn("PATCH /v1/widgets/{widget_id} : attributes facultatif ; fourni, il exige name", report)
        # Création : obligation gardée et signalée
        declared, _, report = self.generated(data)
        self.assertTrue(declared["input"]["fields"]["name"]["required"])
        self.assertNotIn("$optional", json.dumps(declared["http"]["body"]))
        self.assertIn("POST /v1/widgets : attributes facultatif dans la description, attributs obligatoires gardés", report)

    def test_document_reduced_to_its_type_and_identifier(self):
        for extra in ({}, {"attributes": {"type": "object", "properties": {}}}):
            declared, case, _ = self.generated(
                {"type": "object", "required": ["type", "id"], "properties": {"type": {"enum": ["widgets"]}, "id": {"type": "string"}, **extra}},
                method="patch")
            self.assertEqual(sorted(declared["input"]["fields"]), ["widget_id"])
            self.assertEqual(declared["http"]["body"], {"json": {"data": {"type": "widgets", "id": "input.widget_id"}}})
            self.assertEqual(case["request"]["body_json"], {"data": {"type": "widgets", "id": case["input"]["widget_id"]}})

    def test_plain_json_is_untouched(self):
        declared, case, _ = self.generated(self.resource(), media="application/json")
        self.assertEqual(declared["http"]["body"], {"json": {"data": "input.data"}})
        self.assertNotIn("headers", declared["http"])
        self.assertEqual(case["request"]["headers"]["content-type"], "application/json")

    def test_omitted_attribute(self):
        declared, _, _ = self.generated(self.resource(), extra='\n[inputs.body_omitted]\n"POST /v1/widgets" = ["size"]\n')
        self.assertEqual(declared["http"]["body"]["json"]["data"]["attributes"], {"name": "input.name"})

    def test_list_with_included_resources_is_returned_whole(self):
        spec = copy.deepcopy(MINIMAL)
        operation = spec["paths"]["/v1/widgets"]["get"]
        operation["parameters"] = [{"name": n, "in": "query", "schema": {"type": "integer"}} for n in ("limit", "offset")]
        rows = {"type": "array", "items": {"type": "object", "properties": {"id": {"type": "string"}}}}
        for properties, output, items in (({"data": rows, "meta": {"type": "object"}}, {"pointer": "/data", "key": "widgets"}, None),
                                          ({"data": rows, "included": rows}, None, "/data")):
            operation["responses"]["200"]["content"] = {self.JSON_API: {"schema": {"type": "object", "properties": properties}}}
            workspace = Workspace(spec)
            try:
                with contextlib.redirect_stdout(io.StringIO()):
                    self.assertEqual(workspace.run(), 0)
                declared = workspace.operations()["widget_list"]
                self.assertEqual((declared.get("output"), declared["pagination"].get("items")), (output, items))
                refused = json.loads((workspace.cases / "widget_list.404.json").read_text(encoding="utf-8"))
                self.assertEqual(refused["response"]["body"], {"errors": [{"status": "404", "code": "not_found"}]})
            finally:
                workspace.close()

    def test_include_parameter_announces_related_resources(self):
        # Livestorm : `included` n'est pas décrit, seul le paramètre `include` l'annonce
        spec = copy.deepcopy(MINIMAL)
        operation = spec["paths"]["/v1/widgets"]["get"]
        content = operation["responses"]["200"]["content"]
        for media, whole in (("application/json", False), (self.JSON_API, True)):
            operation["parameters"] = [{"name": "cursor", "in": "query", "schema": {"type": "string"}},
                                       {"name": "include", "in": "query", "schema": {"type": "string"}}]
            operation["responses"]["200"]["content"] = {media: content["application/json"]}
            workspace = Workspace(spec)
            try:
                with contextlib.redirect_stdout(io.StringIO()):
                    self.assertEqual(workspace.run(), 0)
                declared = workspace.operations()["widget_list"]
                self.assertEqual("output" not in declared, whole, media)
                self.assertEqual(declared["pagination"]["style"], "cursor_param", media)
            finally:
                workspace.close()

    def test_bracketed_list_query_parameter(self):
        spec = copy.deepcopy(MINIMAL)
        workspace = Workspace(spec, SETTINGS + '\n[inputs.list_query]\n"page[number]" = { type = "integer", minimum = 0 }\n')
        try:
            with contextlib.redirect_stdout(io.StringIO()):
                self.assertEqual(workspace.run(), 0)
            self.assertEqual(workspace.operations()["widget_list"]["http"]["query"]["page[number]"], "input.page_number")
        finally:
            workspace.close()


class LotC9A(unittest.TestCase):
    """Lot C9 a (Zendesk, Twilio, MailerLite, WooCommerce, Freshdesk)."""

    def generated(self, spec: dict, settings: str = SETTINGS) -> tuple[dict, dict, dict]:
        """Génère, contrôle la régénération, rend l'en-tête, les opérations et les cas."""
        workspace = Workspace(spec, settings)
        try:
            with contextlib.redirect_stdout(io.StringIO()):
                self.assertEqual(workspace.run(), 0)
                self.assertEqual(workspace.run("--check"), 0)
            cases = {f.name: json.loads(f.read_text(encoding="utf-8")) for f in workspace.cases.iterdir()}
            return workspace.header(), workspace.operations(), cases
        finally:
            workspace.close()

    def refused(self, spec: dict, settings: str) -> str:
        workspace, errors = Workspace(spec, settings), io.StringIO()
        try:
            with contextlib.redirect_stdout(errors), contextlib.redirect_stderr(errors):
                self.assertEqual(workspace.run(), 2)
            return errors.getvalue()
        finally:
            workspace.close()

    def test_yaml_equal_sign_and_compressed_descriptions(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            (root / "a.yaml").write_text("operateurs:\n  - =\n  - <\n", encoding="utf-8")
            self.assertEqual(generate.load_document(root / "a.yaml"), {"operateurs": ["=", "<"]})
            (root / "b.json.gz").write_bytes(gzip.compress(json.dumps(MINIMAL).encode()))
            self.assertEqual([f.name for f in generate.spec_files(root)], ["a.yaml", "b.json.gz"])
            self.assertEqual(generate.load_document(root / "b.json.gz"), MINIMAL)

    def test_several_hosts_keep_the_address_of_each_description(self):
        """[source] several_hosts (Twilio, une API par hôte) : adresse gardée par opération."""
        other = {**copy.deepcopy(MINIMAL), "servers": [{"url": "https://verify.essai.lyxal.test"}]}
        other["paths"] = {"/v2/checks": copy.deepcopy(MINIMAL["paths"]["/v1/widgets"])}
        with tempfile.TemporaryDirectory() as temp:
            files = [Path(temp) / "a.json", Path(temp) / "b.json"]
            files[0].write_text(json.dumps({**MINIMAL, "servers": [{"url": "https://api.essai.lyxal.test"}]}), encoding="utf-8")
            files[1].write_text(json.dumps(other), encoding="utf-8")
            with self.assertRaises(generate.GenerateError):
                generate.merge_openapi(files)
            paths = generate.merge_openapi(files, several_hosts=True)["paths"]
            self.assertEqual(paths["/v1/widgets"]["get"]["servers"], [{"url": "https://api.essai.lyxal.test"}])
            self.assertEqual(paths["/v2/checks"]["get"]["servers"], [{"url": "https://verify.essai.lyxal.test"}])
            # Même chemin et même méthode sous deux hôtes : l'un des deux serait perdu
            files[1].write_text(json.dumps({**other, "paths": MINIMAL["paths"]}), encoding="utf-8")
            with self.assertRaises(generate.GenerateError):
                generate.merge_openapi(files, several_hosts=True)

    def test_user_chosen_destination(self):
        """[connector] destination (WooCommerce) : ni adresse ni hôte dans le paquet, adresse des
        cas remise par la configuration."""
        settings = SETTINGS.replace('categories = ["test"]', 'categories = ["test"]\ndestination = "user_chosen"\nbase_url = "https://boutique.example"')
        header, _, cases = self.generated(MINIMAL, settings)
        self.assertEqual(header["destination"], "user_chosen")
        self.assertFalse({"hosts", "base_url"} & set(header))
        self.assertEqual({case["config"]["base_url"] for case in cases.values()}, {"https://boutique.example"})
        self.refused(MINIMAL, settings.replace("user_chosen", "libre"))
        self.refused(MINIMAL, settings.replace("https://boutique.example", "https://{shop}.example"))
        # [paths] prefix : chemin de l'API sous l'adresse du site, noms et clés inchangés
        prefixed = settings + '\n[paths]\nprefix = "/api/v1"\n'
        names = lambda text: {o["id"]: o["http"]["path"] for o in self.generated(MINIMAL, text)[1].values()}
        self.assertEqual(names(prefixed), {name: ["api", "v1", *path] for name, path in names(settings).items()})
        path = lambda text: self.generated(MINIMAL, text)[2]["widget_list.json"]["request"]["path"]
        self.assertEqual(path(prefixed), "/api/v1" + path(settings))
        for wrong in ("api/v1", "/api/v1/", "/api/{v}", "/../v1"):
            self.refused(MINIMAL, prefixed.replace('"/api/v1"', f'"{wrong}"'))
        self.refused(MINIMAL, SETTINGS + '\n[paths]\nprefix = "/api/v1"\n')

    def test_interval_filters_and_identifier_example(self):
        """`Date<` et `Date>` (Twilio) : deux entrées ; exemple d'un identifiant à préfixe."""
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/widgets"]["get"]["parameters"] += [
            {"name": name, "in": "query", "schema": {"type": "string"}} for name in ("DateSent", "DateSent<", "DateSent>")]
        spec["paths"]["/v1/widgets/{widget_id}"]["get"]["parameters"][0]["schema"]["pattern"] = "^WI[0-9a-fA-F]{32}$"
        _, operations, cases = self.generated(spec)
        query = operations["widget_list"]["http"]["query"]
        self.assertEqual({k: query[k] for k in ("DateSent", "DateSent<", "DateSent>")},
                         {"DateSent": "input.date_sent", "DateSent<": "input.date_sent_before", "DateSent>": "input.date_sent_after"})
        self.assertRegex(cases["widget_get.json"]["input"]["widget_id"], "^WI[0-9a-f]{32}$")
        # Deux paramètres ramenés au même nom recevraient la même valeur
        spec["paths"]["/v1/widgets"]["get"]["parameters"] += [
            {"name": name, "in": "query", "schema": {"type": "string"}} for name in ("date_sent", "Date_Sent")]
        self.assertIn("date_sent", self.refused(spec, SETTINGS))

    def test_max_pages_of_one_list(self):
        """[pagination.operations] max_pages (recherches de Freshdesk) : plafond d'une seule liste."""
        table = 'widget_list = { style = "cursor_param", param = "cursor", next = "/next_cursor", max_pages = 10 }'
        _, operations, _ = self.generated(MINIMAL, SETTINGS + f"\n[pagination.operations]\n{table}\n")
        self.assertEqual(operations["widget_list"]["max_pages"], 10)
        self.assertNotIn("max_pages", operations["widget_list"]["pagination"])

    def test_body_omitted_in_a_list_of_objects_closes_the_object(self):
        """[inputs.body_omitted] « liste/propriété » (Zendesk) : retirée de chaque élément et
        refusée comme clé inconnue, même quand l'objet décrit admet des clés libres."""
        spec = copy.deepcopy(MINIMAL)
        media = spec["paths"]["/v1/widgets"]["post"]["requestBody"]["content"]["application/json"]
        item = {"type": "object", "additionalProperties": True, "properties": {"nom": {"type": "string"}, "mot": {"type": "string"}}}
        media["schema"]["properties"]["gens"] = {"type": "array", "items": item}
        media["example"] = {"name": "essai", "gens": [{"nom": "Camille", "mot": "a-ne-pas-reprendre"}]}
        _, operations, cases = self.generated(spec, SETTINGS.replace("[test]", '[inputs.body_omitted]\n"POST /v1/widgets" = ["gens/mot"]\n\n[test]'))
        rules = {step["rule"]: step for step in operations["widget_create"]["input"]["fields"]["gens"]["pipeline"]}
        schema = rules["each"]["options"]["pipeline"][-1]["options"]["schema"]
        self.assertEqual((sorted(schema["fields"]), schema["unknown_keys"]), (["nom"], "reject"))
        self.assertNotIn("a-ne-pas-reprendre", json.dumps(cases))

    def test_idempotency_header_of_named_writes_only(self):
        """[writes] idempotent (Zendesk) : l'en-tête n'est déclaré que par les écritures nommées."""
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/widgets/{widget_id}"]["delete"] = {
            **copy.deepcopy(MINIMAL["paths"]["/v1/widgets/{widget_id}"]["get"]), "summary": "Delete a widget"}
        base = SETTINGS + 'widget_delete = "Supprimer un widget"\n'
        table = '\n[writes]\nidempotency_header = "Idempotency-Key"\nidempotent = ["%s"]\n'
        _, operations, _ = self.generated(spec, base + table % "widget_create")
        self.assertEqual({k: v.get("idempotency_header") for k, v in operations.items() if v["effect"] == "write"},
                         {"widget_create": "idempotency-key", "widget_delete": None})
        self.refused(spec, base + table % "widget_get")
        self.refused(spec, base + '\n[writes]\nidempotent = ["widget_create"]\n')

    def test_merge_alternatives_all_reads_a_choice_of_objects(self):
        """[inputs] merge_alternatives = "all" (Zendesk) : schéma qui n'est qu'un choix d'objets."""
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/widgets"]["post"]["requestBody"]["content"]["application/json"]["schema"]["properties"]["person"] = {"anyOf": [
            {"type": "object", "required": ["name"], "properties": {"name": {"type": "string"}, "phone": {"type": "string"}}},
            {"type": "object", "required": ["name", "ref"], "properties": {"name": {"type": "string"}, "ref": {"type": "string"}}}]}
        _, operations, _ = self.generated(spec, SETTINGS.replace("[test]", '[inputs]\nmerge_alternatives = "all"\n\n[test]'))
        fields = operations["widget_create"]["input"]["fields"]["person"]["pipeline"][-1]["options"]["schema"]["fields"]
        # Exigé seulement ce que toutes les formes exigent
        self.assertEqual({name: bool(field.get("required")) for name, field in fields.items()}, {"name": True, "phone": False, "ref": False})

    def test_headers_fixed_writes_the_version_of_each_operation(self):
        """[inputs] headers_fixed (Cal.com, lot C12 a) : version de l'API propre à chaque opération."""
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/widgets"]["post"]["parameters"] = [
            {"name": "Api-Version", "in": "header", "required": True, "schema": {"type": "string", "default": "2026-06-12"}}]
        settings = SETTINGS.replace("[test]", '[inputs]\nheaders_fixed = ["api-version"]\n\n[test]')
        _, operations, _ = self.generated(spec, settings)
        self.assertEqual(operations["widget_create"]["http"]["headers"]["api-version"], "2026-06-12")
        self.assertNotIn("api_version", operations["widget_create"]["input"]["fields"])
        self.assertNotIn("api-version", operations["widget_get"]["http"].get("headers", {}))
        # Valeur absente de la description, en-tête jamais rencontré : génération refusée
        del spec["paths"]["/v1/widgets"]["post"]["parameters"][0]["schema"]["default"]
        for refused, given in ((spec, settings), (MINIMAL, settings)):
            workspace = Workspace(refused, given)
            try:
                self.assertEqual(workspace.run(), 2)
            finally:
                workspace.close()

    def test_mixed_items_admits_every_kind_of_element(self):
        """[inputs] mixed_items (Attio, lot C12 a) : liste d'adresses ou liste d'objets."""
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/widgets"]["post"]["requestBody"]["content"]["application/json"]["schema"]["properties"]["links"] = {"type": "array", "anyOf": [
            {"type": "array", "items": {"type": "string"}},
            {"type": "array", "items": {"anyOf": [{"type": "object", "properties": {"id": {"type": "string"}}}, {"type": "object", "properties": {"ref": {"type": "string"}}}]}}]}
        _, operations, _ = self.generated(spec, SETTINGS)
        self.assertEqual(operations["widget_create"]["input"]["fields"]["links"]["pipeline"][0]["rule"], "array_of_strings")
        _, operations, _ = self.generated(spec, SETTINGS.replace("[test]", "[inputs]\nmixed_items = true\n\n[test]"))
        steps = operations["widget_create"]["input"]["fields"]["links"]["pipeline"]
        self.assertEqual(steps[0]["rule"], "array")
        self.assertEqual(steps[2]["options"]["pipeline"], [{"rule": "allowed_types", "options": {"allowed_types": ["object", "string"]}}])

    def test_typed_texts_reads_the_typed_form_only(self):
        """[inputs] typed_texts (GoCardless, lot P3) : montant en entier, ou le même en texte."""
        spec = copy.deepcopy(MINIMAL)
        properties = spec["paths"]["/v1/widgets"]["post"]["requestBody"]["content"]["application/json"]["schema"]["properties"]
        properties["amount"] = {"oneOf": [{"type": "string"}, {"type": "integer"}], "example": "1000"}
        properties["live"] = {"anyOf": [{"type": "string", "enum": ["true", "false"]}, {"type": "boolean"}]}
        properties["kind"] = {"oneOf": [{"type": "string", "enum": ["auto"]}, {"type": "integer"}]}
        properties["states"] = {"oneOf": [{"type": "array"}, {"type": "string"}]}
        _, operations, _ = self.generated(spec, SETTINGS)
        self.assertEqual(operations["widget_create"]["input"]["fields"]["amount"]["pipeline"][0]["rule"], "allowed_types")
        _, operations, _ = self.generated(spec, SETTINGS.replace("[test]", "[inputs]\ntyped_texts = true\n\n[test]"))
        fields = operations["widget_create"]["input"]["fields"]
        self.assertEqual([fields[name]["pipeline"][0]["rule"] for name in ("amount", "live", "kind", "states")],
                         ["integer", "boolean", "allowed_types", "required_string"])
        with self.assertRaises(AssertionError):
            self.generated(spec, SETTINGS.replace("[test]", "[inputs]\ntyped_texts = 1\n\n[test]"))

    def test_merge_alternatives_all_reads_untyped_constraints(self):
        """Formes sans type qui n'exigent ou ne décrivent que des propriétés de l'objet (Intercom)."""
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/widgets"]["post"]["requestBody"]["content"]["application/json"]["schema"]["properties"]["person"] = {
            "type": "object", "properties": {"email": {"type": "string"}, "role": {"type": "string"}},
            "anyOf": [{"title": "Par adresse", "required": ["email"]}, {"required": ["role", "kind"], "properties": {"kind": {"type": "string"}}}]}
        settings = SETTINGS.replace("[test]", '[inputs]\nmerge_alternatives = "all"\n\n[test]')
        _, operations, _ = self.generated(spec, settings)
        fields = operations["widget_create"]["input"]["fields"]["person"]["pipeline"][-1]["options"]["schema"]["fields"]
        self.assertEqual({name: bool(field.get("required")) for name, field in fields.items()}, {"email": False, "role": False, "kind": False})
        # Forme sans type d'un choix à qui rien ne dit qu'il est un objet : gardée libre
        del spec["paths"]["/v1/widgets"]["post"]["requestBody"]["content"]["application/json"]["schema"]["properties"]["person"]["type"]
        del spec["paths"]["/v1/widgets"]["post"]["requestBody"]["content"]["application/json"]["schema"]["properties"]["person"]["properties"]
        _, operations, _ = self.generated(spec, settings)
        self.assertEqual(operations["widget_create"]["input"]["fields"]["person"]["pipeline"][0]["rule"], "max_serialized_length")

    def test_merge_alternatives_joins_the_values_of_every_form(self):
        """Propriété décrite autrement par deux formes : valeurs admises et bornes réunies (Intercom)."""
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/widgets"]["post"]["requestBody"]["content"]["application/json"]["schema"]["properties"]["person"] = {
            "oneOf": [
                {"type": "object", "required": ["type"], "properties": {
                    "type": {"type": "string", "enum": ["user"]}, "kind": {"type": "string", "enum": ["a"]},
                    "note": {"type": "string", "maxLength": 10, "pattern": "^a$"}, "value": {"type": "string"},
                    "tags": {"type": "array", "items": {"type": "string", "enum": ["x"]}},
                    "place": {"type": "object", "properties": {"city": {"type": "string"}}}}},
                {"type": "object", "required": ["type"], "properties": {
                    "type": {"type": "string", "enum": ["admin", "user"]}, "kind": {"enum": ["b"]},
                    "note": {"type": "string", "maxLength": 20}, "value": {"type": "integer"},
                    "tags": {"type": "array", "items": {"type": "string", "enum": ["y"]}},
                    "place": {"type": "object", "properties": {"zip": {"type": "string"}}}}}]}
        settings = SETTINGS.replace("[test]", '[inputs]\nmerge_alternatives = "all"\n\n[test]')
        _, operations, _ = self.generated(spec, settings)
        fields = operations["widget_create"]["input"]["fields"]["person"]["pipeline"][-1]["options"]["schema"]["fields"]
        self.assertTrue(fields["type"]["required"])
        self.assertEqual(fields["type"]["pipeline"][0]["options"]["allowed"], ["user", "admin"])
        self.assertEqual(fields["kind"]["pipeline"][0]["options"]["allowed"], ["a", "b"])
        self.assertEqual(fields["note"]["pipeline"], [{"rule": "required_string", "options": {"min_length": 1, "max_length": 20}}])
        self.assertEqual(fields["value"]["pipeline"][0], {"rule": "allowed_types", "options": {"allowed_types": ["int", "string"]}})
        self.assertIn('["x", "y"]', json.dumps(fields["tags"]))
        self.assertEqual(set(fields["place"]["pipeline"][-1]["options"]["schema"]["fields"]), {"city", "zip"})

    def test_fixed_path_parameter_may_be_a_label_of_the_address(self):
        """[paths.fixed] (Twilio) : `{AccountSid}` remplacé par l'étiquette de l'adresse de base."""
        spec = copy.deepcopy(MINIMAL)
        spec["servers"] = [{"url": "https://api.essai.lyxal.test"}]
        spec["paths"] = {"/v1/accounts/{AccountSid}" + path[3:]: item for path, item in spec["paths"].items()}
        for item in spec["paths"].values():
            for operation in item.values():
                operation.setdefault("parameters", []).append({"name": "AccountSid", "in": "path", "required": True, "schema": {"type": "string"}})
        settings = SETTINGS.replace('categories = ["test"]', 'categories = ["test"]\nbase_url = "https://api.essai.lyxal.test/v1/accounts/{account}"')
        fixed = '[paths.fixed]\nAccountSid = "%s"\n\n[cases]\nconfig = { account = "exemple" }\n\n[test]'
        _, operations, _ = self.generated(spec, settings.replace("[test]", fixed % "{account}"))
        self.assertEqual(operations["widget_list"]["http"]["path"], ["widgets"])
        self.assertNotIn("account_sid", operations["widget_list"]["input"]["fields"])
        self.refused(spec, settings.replace("[test]", fixed % "{autre}"))


class LotC10B(unittest.TestCase):
    """Lot C10 b (Mailgun, Chargebee, Zoho CRM)."""

    generated = LotC9A.generated
    refused = LotC9A.refused

    @staticmethod
    def with_body(content: dict) -> dict:
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/widgets"]["post"]["requestBody"] = {"content": content}
        return spec

    @staticmethod
    def with_settings(extra: str) -> str:
        return SETTINGS.replace("[test]", extra + "\n\n[test]")

    def test_multipart_of_texts_is_read_as_a_form(self):
        """[body] multipart_as_form (Mailgun) : fichier facultatif non repris, fichier exigé exclu."""
        schema = {"type": "object", "required": ["name"], "properties": {
            "name": {"type": "string"}, "piece": {"type": "array", "items": {"type": "string", "format": "binary"}}}}
        spec = self.with_body({"multipart/form-data": {"schema": schema, "example": {"name": "essai"}}})
        settings = self.with_settings("[body]\nmultipart_as_form = true")
        _, operations, cases = self.generated(spec, settings)
        self.assertEqual(operations["widget_create"]["http"]["body"], {"form": {"name": "input.name"}})
        self.assertEqual(set(operations["widget_create"]["input"]["fields"]), {"name"})
        self.assertEqual(cases["widget_create.json"]["request"]["body_form"], {"name": "essai"})
        # Sans le réglage, ou avec un fichier exigé : opération exclue
        without = SETTINGS.replace('widget_create = "Créer un widget"\n', "")
        self.assertNotIn("widget_create", self.generated(spec, without)[1])
        schema["required"].append("piece")
        self.assertNotIn("widget_create", self.generated(spec, without.replace("[test]", "[body]\nmultipart_as_form = true\n\n[test]"))[1])
        self.assertIn("multipart_as_form", self.refused(spec, self.with_settings('[body]\nmultipart_as_form = "oui"')))

    def test_single_record_form_is_preferred_to_a_json_list(self):
        """Liste JSON à côté d'un formulaire d'un élément (adresses écartées de Mailgun)."""
        one = {"type": "object", "required": ["name"], "properties": {"name": {"type": "string"}}}
        spec = self.with_body({"application/json": {"schema": {"type": "array", "items": one}}, "multipart/form-data": {"schema": one}})
        _, operations, _ = self.generated(spec, self.with_settings("[body]\nmultipart_as_form = true"))
        self.assertEqual(operations["widget_create"]["http"]["body"], {"form": {"name": "input.name"}})

    def test_lists_and_objects_of_a_form_given_as_one_text(self):
        """[inputs] form_texts : liste, objet, membre libre d'un objet et colonne d'objets."""
        properties = {
            "to": {"type": "array", "items": {"type": "string"}}, "vars": {"type": "object", "additionalProperties": True},
            "lignes": {"type": "object", "properties": {
                "prix": {"type": "array", "items": {"type": "integer"}},
                "vars": {"type": "array", "items": {"type": "object"}}}}}
        example = {"to": ["a@exemple.test", "b@exemple.test"], "vars": {"b": 2, "a": 1}}
        spec = self.with_body({"application/x-www-form-urlencoded": {"schema": {"type": "object", "properties": properties}, "example": example}})
        extra = '[body]\nform_encoder = "form_brackets"\n\n[inputs]\nform_texts = ["to", "vars"%s]'
        _, operations, cases = self.generated(spec, self.with_settings(extra % ""))
        fields = operations["widget_create"]["input"]["fields"]
        self.assertEqual([fields[n]["pipeline"][0]["rule"] for n in ("to", "vars")], ["required_string", "required_string"])
        self.assertEqual({k: cases["widget_create.json"]["input"][k] for k in ("to", "vars")},
                         {"to": "a@exemple.test, b@exemple.test", "vars": '{"a": 1, "b": 2}'})
        nested = fields["lignes"]["pipeline"][-1]["options"]["schema"]["fields"]
        self.assertEqual([nested[n]["pipeline"][0]["rule"] for n in ("prix", "vars")][1], "array_of_strings")
        self.assertIn("inconnu", self.refused(spec, self.with_settings(extra % ', "inconnu"')))

    def test_one_item_per_call(self):
        """[inputs] single_items (Zoho CRM) : l'élément est l'entrée, exigée ; le corps porte la liste."""
        item = {"type": "object", "properties": {"nom": {"type": "string"}}}
        spec = self.with_body({"application/json": {"schema": {"type": "object", "properties": {"data": {"type": "array", "items": item}, "trigger": {"type": "string"}}},
                                                    "example": {"data": [{"nom": "un"}, {"nom": "deux"}]}}})
        _, operations, cases = self.generated(spec, self.with_settings('[inputs]\nsingle_items = ["data"]'))
        create = operations["widget_create"]
        self.assertEqual(create["http"]["body"]["json"]["data"], ["input.data"])
        self.assertEqual((create["input"]["fields"]["data"]["pipeline"][0]["rule"], create["input"]["fields"]["data"]["required"]), ("is_object", True))
        case = cases["widget_create.json"]
        self.assertEqual((case["input"]["data"], case["request"]["body_json"]["data"]), ({"nom": "un"}, [{"nom": "un"}]))
        self.assertIn("lignes", self.refused(spec, self.with_settings('[inputs]\nsingle_items = ["data", "lignes"]')))

    def test_one_item_of_a_root_list(self):
        """[inputs] single_root (Beds24) : propriétés de l'élément en entrées, liste d'un élément
        dans le corps, refus de l'élément lu par success_code ; réglage sans effet refusé."""
        item = {"type": "object", "properties": {"nom": {"type": "string"}}}
        spec = self.with_body({"application/json": {"schema": {"type": "array", "items": item}, "example": [{"nom": "un"}, {"nom": "deux"}]}})
        spec["paths"]["/v1/widgets"]["post"]["responses"] = {"200": {"description": "ok", "content": {"application/json": {
            "schema": {"type": "array", "items": {"type": "object", "properties": {"success": {"type": "boolean"}}}}}}}}
        errors = '[errors.operations]\nwidget_create = { style = "success_code", code = "/0/success", success = true }\n\n'
        _, operations, cases = self.generated(spec, self.with_settings(errors + "[inputs]\nsingle_root = true"))
        create, case = operations["widget_create"], cases["widget_create.json"]
        self.assertEqual((create["http"]["body"]["json"], list(create["input"]["fields"])), ([{"nom": "input.nom"}], ["nom"]))
        self.assertEqual((case["input"], case["request"]["body_json"], case["response"]["body"]), ({"nom": "un"}, [{"nom": "un"}], [{"success": True}]))
        self.assertIn("single_root", self.refused(copy.deepcopy(MINIMAL), self.with_settings("[inputs]\nsingle_root = true")))

    def test_query_parameter_omitted_from_one_operation(self):
        """[inputs] query_omitted « opération:nom » : le nom revient à la propriété du corps ; membre
        d'un filtre deepObject ; opération inconnue refusée."""
        spec = copy.deepcopy(MINIMAL)
        name = {"name": "name", "in": "query", "schema": {"type": "string"}}
        spec["paths"]["/v1/widgets"]["post"]["parameters"] = [name]
        spec["paths"]["/v1/widgets"]["get"]["parameters"] += [name, {"name": "id", "in": "query", "style": "deepObject", "schema": {
            "type": "object", "properties": {"is": {"type": "string"}, "is_not": {"type": "string"}}}}]
        omitted = '[inputs]\ndeep_object = true\nquery_omitted = ["widget_create:name", "widget_list:id[is_not]"%s]'
        _, operations, _ = self.generated(spec, self.with_settings(omitted % ""))
        self.assertEqual(set(operations["widget_create"]["input"]["fields"]), {"name", "email"})
        self.assertNotIn("query", operations["widget_create"]["http"])
        self.assertEqual(set(operations["widget_list"]["http"]["query"]), {"cursor", "name", "id[is]"})
        self.assertIn("autre:name", self.refused(spec, self.with_settings(omitted % ', "autre:name"')))

    def test_null_example_and_empty_form(self):
        """« example: null » d'un texte (Chargebee) : aucun exemple ; formulaire sans champ : aucun corps."""
        self.assertEqual(generate.schema_example({"type": "string", "example": None}), (False, None))
        self.assertEqual(generate.schema_example({"type": "string", "nullable": True, "example": None}), (True, None))
        self.assertEqual(generate.schema_example({"type": ["string", "null"], "example": None}), (True, None))
        spec = self.with_body({"application/x-www-form-urlencoded": {"schema": {"type": "object", "properties": {}}}})
        _, operations, _ = self.generated(spec)
        self.assertNotIn("body", operations["widget_create"]["http"])

    def test_json_example_written_as_text_is_decoded(self):
        """Exemple de réponse écrit en texte JSON (Jira) : décodé quand le schéma décrit un objet ou
        une liste, synthétisé s'il est illisible, gardé quand la réponse est un texte (p8-corr)."""
        def body(schema, example):
            spec = copy.deepcopy(MINIMAL)
            spec["paths"]["/v1/widgets"]["post"]["responses"] = {"200": {"description": "ok", "content": {
                "application/json": {"schema": schema, "example": example}}}}
            _, _, cases = self.generated(spec)
            return cases["widget_create.json"]["response"]["body"]

        shape = {"type": "object", "properties": {"count": {"type": "integer"}}}
        self.assertEqual(body(shape, '{"count": 23}'), {"count": 23})
        self.assertEqual(body({"type": "array", "items": shape}, '[{"count": 1}]'), [{"count": 1}])
        self.assertEqual(set(body(shape, '{"count": 23')), {"count"})
        self.assertEqual(body({"type": "string"}, '{"count": 23}'), '{"count": 23}')

    def test_lot_f6_inputs(self):
        """Entrées exigées, ajoutées, fixées ou liées entre elles ; en-têtes que la description tait."""
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/widgets"]["get"]["parameters"] += [
            {"name": n, "in": "query", "schema": {"type": "string"}} for n in ("start", "end")]
        extra = """[inputs.requires]
start = ["end"]
end = ["start"]

[inputs.added."POST /v1/widgets"]
contenu = { type = "string", required = true, maxLength = 20 }

[inputs.fixed."POST /v1/widgets"]
"@odata.type" = "#essai.widget"

[[inputs.headers]]
header = "if-match"
operations = "widget_create"
required = true
"""
        _, operations, cases = self.generated(spec, self.with_settings(extra))
        self.assertEqual(operations["widget_list"]["input"]["requires"], {"end": ["start"], "start": ["end"]})
        create = operations["widget_create"]
        self.assertTrue(create["input"]["fields"]["contenu"]["required"])
        self.assertTrue(create["input"]["fields"]["if_match"]["required"])
        self.assertNotIn("@odata.type", create["input"]["fields"])
        self.assertEqual(create["http"]["headers"]["if-match"], "input.if_match")
        request = cases["widget_create.json"]["request"]
        self.assertEqual(request["body_json"]["@odata.type"], "#essai.widget")
        self.assertEqual(request["headers"]["if-match"], cases["widget_create.json"]["input"]["if_match"])
        for old, stale in (('"widget_create"', '"autre"'), ('added."POST /v1/widgets"', 'added."POST /v1/rien"'),
                           ("start = [", "inconnu = [")):
            self.assertIn(old, extra)
            self.assertIn("jamais rencontrés", self.refused(spec, self.with_settings(extra.replace(old, stale))))

    def test_an_omitted_required_property_may_be_redeclared(self):
        """Propriété exigée retirée puis redécrite : exigence gardée ; sans remplaçante, refus (lot P3)."""
        body = {"type": "object", "required": ["source"], "properties": {"source": {"type": "string"}, "note": {"type": "string"}}}
        spec = self.with_body({"application/json": {"schema": body}})
        omitted = '[inputs.body_omitted]\n"POST /v1/widgets" = ["source"]\n'
        added = '\n[inputs.added."POST /v1/widgets"]\nsource = { type = "string", required = true, pattern = "^carte:[a-z]+$" }\n'
        _, operations, _ = self.generated(spec, self.with_settings(omitted + added))
        source = operations["widget_create"]["input"]["fields"]["source"]
        self.assertTrue(source["required"])
        self.assertIn("^carte:[a-z]+$", str(source["pipeline"]))
        self.assertIn("propriétés exigées par la spécification", self.refused(spec, self.with_settings(omitted)))

    def test_openapi_3_2_is_read_and_its_unread_forms_are_refused(self):
        """OpenAPI 3.2 lue comme 3.1 ; une forme nouvelle que le générateur ne lit pas l'arrête (lot P3)."""
        spec = copy.deepcopy(MINIMAL)
        _, expected, _ = self.generated(spec)
        spec["openapi"] = "3.2.0"
        _, operations, _ = self.generated(spec)
        self.assertEqual(sorted(operations), sorted(expected))
        extra = copy.deepcopy(spec)
        extra["paths"]["/v1/widgets"]["query"] = {"responses": {}}
        self.assertIn("forme OpenAPI 3.2 non lue : query", self.refused(extra, self.with_settings("")))
        extra = copy.deepcopy(spec)
        extra["paths"]["/v1/widgets"]["get"]["parameters"].append({"name": "q", "in": "querystring"})
        self.assertIn("querystring", self.refused(extra, self.with_settings("")))

    def test_a_base_type_without_fields_stays_open(self):
        """Objet réduit à « @odata.type » (type abstrait de Graph) : types dérivés admis."""
        base = {"type": "object", "properties": {"@odata.type": {"type": "string"}}}
        spec = self.with_body({"application/json": {"schema": {"type": "object", "properties": {"clients": {"type": "array", "items": base}}}}})
        _, operations, _ = self.generated(spec)
        each = operations["widget_create"]["input"]["fields"]["clients"]["pipeline"][-1]["options"]["pipeline"]
        self.assertEqual([s["rule"] for s in each], ["is_object", "max_serialized_length"])

    def test_merge_patch_body_declares_its_content_type(self):
        """Corps offert en merge-patch seulement (lot P12, systeme.io) : type de contenu déclaré ; sinon JSON simple."""
        schema = {"schema": {"type": "object", "properties": {"nom": {"type": "string"}}}}
        _, operations, cases = self.generated(self.with_body({"application/merge-patch+json": schema}))
        declared = operations["widget_create"]["http"]
        self.assertEqual(declared["headers"], {"content-type": "application/merge-patch+json"})
        self.assertEqual(declared["body"], {"json": {"nom": "input.nom"}})
        self.assertEqual(cases["widget_create.json"]["request"]["headers"]["content-type"], "application/merge-patch+json")
        _, operations, _ = self.generated(self.with_body({"application/json": schema, "application/merge-patch+json": schema}))
        self.assertNotIn("headers", operations["widget_create"]["http"])

    def test_lot_f6_outputs(self):
        """Listes vides, champs gardés, en-têtes rendus, refus partiels et portées en alternatives."""
        spec = copy.deepcopy(MINIMAL)
        listing = spec["paths"]["/v1/widgets"]["get"]["responses"]["200"]["content"]["application/json"]["schema"]["properties"]
        listing["incomplet"] = {"type": "boolean"}
        created = spec["paths"]["/v1/widgets"]["post"]["responses"]["201"]["content"]["application/json"]["schema"]["properties"]
        created["refus"] = {"type": "array", "items": {"type": "object"}}
        extra = """[output]
keep = ["incomplet"]
empty_lists = true

[output.headers.widget_create]
adresse = "location"

[errors]
partial = ["refus"]
"""
        _, operations, cases = self.generated(spec, self.with_settings(extra))
        output = operations["widget_list"]["output"]
        self.assertEqual((output["empty"], output["keep"]), ([], {"incomplet": "/incomplet"}))
        self.assertEqual(cases["widget_list.empty.json"]["output"], {output["key"]: []})
        create = operations["widget_create"]
        self.assertEqual((create["output"]["headers"], create["errors"]["partial"]), ({"adresse": "location"}, "/refus"))
        self.assertNotIn("refus", cases["widget_create.json"]["response"]["body"])
        self.assertEqual(cases["widget_create.partial.json"]["error"], "CONNECT_REMOTE_REJECTED")
        self.assertIn("jamais rencontrés", self.refused(spec, self.with_settings(extra.replace('["refus"]', '["refus", "perdu"]'))))

    def test_lot_f6_redirect(self):
        """Contenu rendu par une redirection : suffixes déclarés, seconde requête sans le jeton."""
        spec = copy.deepcopy(MINIMAL)
        spec["paths"]["/v1/widgets/{widget_id}"]["get"]["responses"] = {"200": {"description": "ok", "content": {
            "application/octet-stream": {"schema": {"type": "string", "format": "binary"}}}}}
        extra = '[redirect]\noperations = ["widget_get"]\nsuffixes = ["contenu.lyxal.test"]'
        _, operations, cases = self.generated(spec, self.with_settings(extra))
        self.assertEqual(operations["widget_get"]["http"]["redirect"], {"suffixes": ["contenu.lyxal.test"]})
        case = cases["widget_get.json"]
        self.assertEqual(case["response"]["status"], 302)
        self.assertNotIn("authorization", case["redirect"]["request"].get("headers", {}))
        self.assertIn("jamais rencontrés", self.refused(spec, self.with_settings(extra.replace('"widget_get"', '"widget_get", "autre"'))))

    def test_lot_f6_resume(self):
        """Adresse gardée d'une lecture delta : motif lié au chemin de l'opération et à ses variantes."""
        generator = generate.Generator.__new__(generate.Generator)
        generator.base, generator.extras_used = "https://api.lyxal.test", set()
        generator.resume = {"aliases": {"v1": ["v2/{id}"]}, "paths": {"/v1/me/widgets/delta()": ["v1/me/folders/{id}/widgets"]}}
        pattern = generator.resume_pattern(types.SimpleNamespace(path="/v1/me/widgets/delta()"))
        base = "https://api.lyxal.test/"
        for path in ("v1/me/widgets/delta", "v1/me/widgets/delta()?t=1", "v1/me/Folders/a%3D/widgets/delta(token='x')", "v1/me/folders('a')/widgets/delta", "v2/7/me/widgets/delta?t=/x"):
            self.assertRegex(base + path, pattern)
        for path in ("v1/me/widgets", "v1/me/gadgets/delta", "v1/me/folders/../widgets/delta", "v1/me/folders/%2e%2e/widgets/delta", "v1/me/folders/a%2Fb/widgets/delta",
                     "v1/me\\widgets/delta", "v1/me/widgets/delta/x", "v1/me/widgets/delta#x", "beta/me/widgets/delta"):
            self.assertNotRegex(base + path, pattern)
        self.assertEqual(len(generator.extras_used), 2)


if __name__ == "__main__":
    unittest.main()

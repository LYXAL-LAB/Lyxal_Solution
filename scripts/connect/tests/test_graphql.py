"""Essais de l'entrée GraphQL du générateur de connecteurs (scripts/connect/generate.py, PR G2).

Lancement : python3 -I scripts/connect/tests/test_graphql.py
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

TEST_GRAPHQL = ROOT / "crates" / "lyxal_connect" / "connectors" / "test_graphql"

SDL = '''
"Racine des lectures."
type Query {
  "Read the shop."
  shop: Shop!
  "List items."
  items(first: Int = 10, after: String, kind: Kind): ItemConnection!
  "Get an item."
  item(id: ID!): Item
  "Old list."
  oldItems: [Item!]! @deprecated(reason: "Use items")
  "Find anything."
  find(term: String!): [Found!]!
}

type Mutation {
  "Create an item."
  itemCreate(input: ItemInput!): ItemCreatePayload!
  "Ping the shop."
  ping: Boolean
}

type Subscription { itemAdded: Item! }

extend type Query {
  "Count items."
  itemCount: Int!
}

scalar Stamp
scalar DateTime

enum Kind { BOOK, TOOL OLD @deprecated }

type Shop { id: ID! name: String! owner: Person tagline(language: String!): String }
type Person { id: ID! name: String! address: Address }
type Address { id: ID! city: String! }
type Item { id: ID! title: String! kind: Kind! at: DateTime! shop: Shop! }
type PageInfo { hasNextPage: Boolean! endCursor: String }
type ItemConnection { nodes: [Item!]! pageInfo: PageInfo! }
union Found = Item | Shop
type UserError { field: [String!] message: String! code: String }
type ItemCreatePayload { item: Item userErrors: [UserError!]! }

input ItemInput {
  title: String!
  kind: Kind = BOOK
  stamp: Stamp
  tags: [String!]
}
'''

SETTINGS = """[connector]
id = "essai"
version = "0.1.0"
stability = "beta"
categories = ["test"]
base_url = "https://api.essai.lyxal.test"

[source]
path = "schema.graphql"
license = "écrit pour les essais"

[services]
default = "api"

[services.labels.api]
fr = "API"
en = "API"

[test]
operation = "shop_get"
"""


class Workspace:
    def __init__(self, sdl: str = SDL, settings: str = SETTINGS, name: str = "schema.graphql"):
        self.temp = tempfile.TemporaryDirectory()
        self.root = Path(self.temp.name)
        self.directory = self.root / "connectors" / "essai"
        self.directory.mkdir(parents=True)
        self.cases = self.root / "tests" / "fixtures" / "recorded" / "essai"
        (self.directory / "generate.toml").write_text(settings.replace("schema.graphql", name), encoding="utf-8")
        (self.directory / name).write_text(sdl, encoding="utf-8")

    def run(self, *extra: str) -> int:
        return generate.main([str(self.directory), *extra])

    def operations(self) -> dict:
        content = json.loads((self.directory / "services" / "api.json").read_text(encoding="utf-8"))
        return {op["id"]: op for op in content["operations"]}

    def case(self, name: str) -> dict:
        return json.loads((self.cases / f"{name}.json").read_text(encoding="utf-8"))

    def coverage(self) -> str:
        return (self.directory / "coverage.md").read_text(encoding="utf-8")

    def close(self) -> None:
        self.temp.cleanup()


class Sdl(unittest.TestCase):
    def test_types_roots_and_extensions(self):
        schema = generate.graphql_sdl(SDL)
        self.assertEqual((schema["query"], schema["mutation"], schema["subscription"]), ("Query", "Mutation", "Subscription"))
        query = [f["name"] for f in schema["types"]["Query"]["fields"]]
        self.assertEqual(query[-1], "itemCount")
        self.assertEqual(schema["types"]["Kind"]["enumValues"], ["BOOK", "TOOL"])
        old = next(f for f in schema["types"]["Query"]["fields"] if f["name"] == "oldItems")
        self.assertTrue(old["deprecated"])
        items = next(f for f in schema["types"]["Query"]["fields"] if f["name"] == "items")
        self.assertEqual(generate.graphql_text(items["type"]), "ItemConnection!")
        self.assertTrue(next(a for a in items["args"] if a["name"] == "first")["default"])

    def test_schema_block_and_errors(self):
        schema = generate.graphql_sdl('schema { query: Racine }\ntype Racine { a: String }\n"""Bloc\n"""\ndirective @x(n: Int = 1) repeatable on FIELD | OBJECT')
        self.assertEqual(schema["query"], "Racine")
        with self.assertRaises(generate.GenerateError):
            generate.graphql_sdl("query { a }")
        with self.assertRaises(generate.GenerateError):
            generate.graphql_sdl("type A { a: String ")

    def test_introspection_is_read(self):
        def named(name, kind="SCALAR"):
            return {"kind": kind, "name": name, "ofType": None}

        def non_null(inner):
            return {"kind": "NON_NULL", "name": None, "ofType": inner}

        document = {"data": {"__schema": {
            "queryType": {"name": "Query"}, "mutationType": None, "subscriptionType": None,
            "types": [
                {"kind": "OBJECT", "name": "Query", "fields": [
                    {"name": "thing", "description": "Get a thing.", "isDeprecated": False,
                     "args": [{"name": "id", "type": non_null(named("ID")), "defaultValue": None}],
                     "type": named("Thing", "OBJECT")}]},
                {"kind": "OBJECT", "name": "Thing", "fields": [
                    {"name": "id", "args": [], "type": non_null(named("ID")), "isDeprecated": False},
                    {"name": "label", "args": [], "type": named("String"), "isDeprecated": False}]},
                {"kind": "OBJECT", "name": "__Type", "fields": []},
            ]}}}
        schema = generate.graphql_introspection(document)
        self.assertNotIn("__Type", schema["types"])
        converted = generate.graphql_to_openapi(schema, {})
        operation = converted["paths"]["/graphql#query.thing"]["post"]
        self.assertEqual(operation["operationId"], "thing_get")
        self.assertEqual(operation["x-lyxal-graphql"]["document"], "query Thing($id: ID!) {\n  thing(id: $id) {\n    id\n    label\n  }\n}")
        with self.assertRaises(generate.GenerateError):
            generate.graphql_introspection({"data": {}})


class Review(unittest.TestCase):
    """Corrections de la relecture de la PR G2."""

    SCHEMA = """
type Query { items(first: Int! = 20, note: String): [Item!]! }
type Mutation {
  customerUpdate(input: UpdateInput): Customer!
  customerSave(input: UpdateInput!): CustomerSavePayload!
}
type Item { id: ID! }
type Address { id: ID! city: String! }
type Customer { id: ID! name: String! address: Address }
type CustomerSavePayload { customer: Customer }
input UpdateInput { note: String name: String! }
"""

    def setUp(self):
        self.converted = generate.graphql_to_openapi(generate.graphql_sdl(self.SCHEMA), {})

    def operation(self, root: str, name: str) -> dict:
        return self.converted["paths"][f"/graphql#{root}.{name}"]["post"]

    def test_nullable_inputs_accept_null(self):
        update = self.converted["components"]["schemas"]["UpdateInput"]["properties"]
        self.assertTrue(update["note"]["nullable"])
        self.assertNotIn("nullable", update["name"])
        items = self.operation("query", "items")
        properties = items["requestBody"]["content"]["application/json"]["schema"]["properties"]
        self.assertTrue(properties["note"]["nullable"])
        argument = self.operation("mutation", "customerUpdate")["requestBody"]["content"]["application/json"]["schema"]["properties"]["input"]
        self.assertEqual(argument, {"allOf": [{"$ref": "#/components/schemas/UpdateInput"}], "nullable": True})

    def test_defaulted_argument_may_be_omitted(self):
        document = self.operation("query", "items")["x-lyxal-graphql"]["document"]
        self.assertIn("$first: Int,", document)
        self.assertNotIn("$first: Int!", document)

    def test_mutation_object_is_kept_without_payload_evidence(self):
        self.assertEqual(self.operation("mutation", "customerUpdate")["x-lyxal-graphql"]["output"]["pointer"], "/data/customerUpdate")
        self.assertEqual(self.operation("mutation", "customerSave")["x-lyxal-graphql"]["output"]["pointer"], "/data/customerSave/customer")


class Generation(unittest.TestCase):
    def setUp(self):
        self.workspace = Workspace()
        self.assertEqual(self.workspace.run(), 0)
        self.operations = self.workspace.operations()

    def tearDown(self):
        self.workspace.close()

    def test_one_operation_per_root_field(self):
        self.assertEqual(sorted(self.operations), ["find_list", "item_count_get", "item_create", "item_get", "item_list", "ping", "shop_get"])
        coverage = self.workspace.coverage()
        self.assertIn("| `query oldItems` | dépréciée par la spécification | automatique |", coverage)
        self.assertIn("`subscription itemAdded` | abonnement GraphQL", coverage)
        self.assertEqual(self.operations["shop_get"]["effect"], "read")
        self.assertEqual(self.operations["item_create"]["effect"], "write")
        for operation in self.operations.values():
            self.assertEqual(operation["http"]["method"], "POST")
            self.assertEqual(operation["http"]["path"], ["graphql"])
            kind = operation["http"]["body"]["graphql"]["query"].split(" ", 1)[0]
            self.assertEqual(kind, "query" if operation["effect"] == "read" else "mutation")

    def test_minimal_document_depth_two(self):
        query = self.operations["shop_get"]["http"]["body"]["graphql"]["query"]
        # Profondeur 2 : objets du premier niveau développés, au-delà leur seul identifiant
        self.assertIn("owner { id name address { id } }", query)
        # Champ à argument obligatoire omis
        self.assertNotIn("tagline", query)
        self.assertNotIn("variables", self.operations["shop_get"]["http"]["body"]["graphql"])

    def test_connection_is_paginated_by_cursor(self):
        operation = self.operations["item_list"]
        self.assertEqual(operation["pagination"], {"style": "graphql_cursor", "field": "after",
                                                   "next": "/data/items/pageInfo/endCursor", "has_more": "/data/items/pageInfo/hasNextPage"})
        self.assertEqual(operation["output"], {"pointer": "/data/items/nodes", "key": "items"})
        self.assertEqual(sorted(operation["input"]["fields"]), ["first", "kind"])
        self.assertEqual(operation["input"]["fields"]["kind"]["pipeline"], [{"rule": "enum", "options": {"allowed": ["BOOK", "TOOL"], "case_sensitive": True}}])
        self.assertEqual(operation["input"]["fields"]["first"]["pipeline"][0]["options"], {"min_value": -2147483648, "max_value": 2147483647})
        graphql = operation["http"]["body"]["graphql"]
        self.assertIn("$after: String", graphql["query"])
        self.assertEqual(graphql["variables"], {"first": "input.first", "kind": "input.kind"})
        case = self.workspace.case("item_list")
        self.assertEqual(case["next"], {"after": case["response"]["body"]["data"]["items"]["pageInfo"]["endCursor"]})
        self.assertTrue(case["response"]["body"]["data"]["items"]["pageInfo"]["hasNextPage"])

    def test_mutation_user_errors_and_output(self):
        operation = self.operations["item_create"]
        self.assertEqual(operation["errors"], {"style": "graphql_errors", "user_errors": "/data/itemCreate/userErrors"})
        self.assertEqual(operation["output"], {"pointer": "/data/itemCreate/item", "key": "item"})
        fields = operation["input"]["fields"]["input"]
        self.assertTrue(fields["required"])
        schema = fields["pipeline"][1]["options"]["schema"]["fields"]
        self.assertEqual(schema["stamp"]["pipeline"], [{"rule": "max_serialized_length", "options": {"max_length": 65536}}])
        self.assertIn("scalaires GraphQL sans règle connue (taille sérialisée bornée) : Stamp", self.workspace.coverage())
        case = self.workspace.case("item_create")
        self.assertEqual(case["response"]["body"]["data"]["itemCreate"]["userErrors"], [])
        self.assertEqual(case["request"]["body_json"]["operationName"], "ItemCreate")
        self.assertEqual(case["request"]["body_json"]["variables"], {"input": case["input"]["input"]})
        self.assertEqual(case["output"], {"item": case["response"]["body"]["data"]["itemCreate"]["item"]})
        # Scalaire de résultat, mutation sans argument
        ping = self.operations["ping"]
        self.assertEqual(ping["http"]["body"]["graphql"]["query"], "mutation Ping {\n  ping\n}")
        self.assertEqual(ping["errors"], {"style": "graphql_errors"})

    def test_union_and_error_cases(self):
        query = self.operations["find_list"]["http"]["body"]["graphql"]["query"]
        self.assertEqual(query, "query Find($term: String!) {\n  find(term: $term) {\n    __typename\n  }\n}")
        self.assertIn("unions GraphQL non développées", self.workspace.coverage())
        # Cas 404 et 429 : première opération du service
        self.first = next(p.name.split(".")[0] for p in sorted(self.workspace.cases.glob("*.404.json")))
        refused = self.workspace.case(self.first + ".404")
        self.assertEqual(refused["error"], "CONNECT_REMOTE_REJECTED")
        self.assertEqual(refused["response"]["body"]["errors"][0]["extensions"]["code"], "NOT_FOUND")
        limited = self.workspace.case(self.first + ".429")
        self.assertEqual((limited["error"], limited["requests"]), ("CONNECT_REMOTE_RATE_LIMITED", 3))

    def test_absent_variables_are_omitted_in_expected_request(self):
        case = self.workspace.case("item_list")
        self.assertEqual(case["input"], {})
        self.assertEqual(case["request"]["body_json"]["variables"], {})
        self.assertEqual(case["request"]["headers"]["content-type"], "application/json")

    def test_regeneration_keeps_names_and_versions(self):
        self.assertEqual(self.workspace.run("--check"), 0)
        settings = (self.workspace.directory / "generate.toml").read_text(encoding="utf-8")
        self.assertIn('"query items" = "item_list"', settings)
        sdl = SDL.replace('  "Count items."\n  itemCount: Int!', '  "Count items."\n  itemCount: Int!\n  "Read the time."\n  now: DateTime!')
        (self.workspace.directory / "schema.graphql").write_text(sdl, encoding="utf-8")
        self.assertEqual(self.workspace.run(), 0)
        header = json.loads((self.workspace.directory / "connector.json").read_text(encoding="utf-8"))
        self.assertEqual(header["version"], "0.1.1")
        self.assertIn("now_get", self.workspace.operations())


class NestedConnections(unittest.TestCase):
    """Réglages de la PR B3 (Shopify) : connexions imbriquées écartées, taille de page par défaut."""

    def test_skip_connections_and_page_size(self):
        sdl = SDL.replace("type Shop { id: ID! name: String!", "type Shop { id: ID! name: String! items(first: Int, after: String): ItemConnection!")
        sdl = sdl.replace("  items(first: Int = 10, after: String, kind: Kind): ItemConnection!",
                          "  items(first: Int, after: String, kind: Kind): ItemConnection!")
        settings = SETTINGS.replace("[services]", "[graphql]\nskip_connections = true\npage_size = 25\n\n[services]")
        workspace = Workspace(sdl, settings)
        try:
            self.assertEqual(workspace.run(), 0)
            operations = workspace.operations()
            self.assertNotIn("items", operations["shop_get"]["http"]["body"]["graphql"]["query"])
            self.assertEqual(operations["item_list"]["input"]["fields"]["first"]["default"], 25)
            self.assertEqual(workspace.case("item_list")["request"]["body_json"]["variables"]["first"], 25)
            coverage = workspace.coverage()
            self.assertIn("connexions imbriquées non sélectionnées ([graphql] skip_connections) : 1 types", coverage)
            self.assertIn("taille de page par défaut des connexions : first = 25 ([graphql] page_size)", coverage)
        finally:
            workspace.close()
        # Sans les réglages : connexion imbriquée sélectionnée, aucune valeur par défaut
        workspace = Workspace(sdl)
        try:
            self.assertEqual(workspace.run(), 0)
            operations = workspace.operations()
            self.assertIn("items {", operations["shop_get"]["http"]["body"]["graphql"]["query"])
            self.assertNotIn("default", operations["item_list"]["input"]["fields"]["first"])
        finally:
            workspace.close()


class TestGraphql(unittest.TestCase):
    def test_test_graphql_is_reproduced(self):
        self.assertEqual(generate.main([str(TEST_GRAPHQL), "--check"]), 0)


if __name__ == "__main__":
    unittest.main()

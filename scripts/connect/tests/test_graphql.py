"""Essais de l'entrée GraphQL du générateur de connecteurs (scripts/connect/generate.py, PR G2).

Lancement : python3 -I scripts/connect/tests/test_graphql.py
(CI : job « test » de .github/workflows/ci.yml et scripts/ci/ci_local.sh).
"""

import contextlib
import importlib.util
import io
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


class TemporaryAddress(unittest.TestCase):
    """Adresse que seule la description de son champ dit temporaire (lot F4)."""

    SDL = SDL.replace("type Shop { id: ID! name: String!", 'type Shop { id: ID! name: String! "temporary public url of the file" url: String')

    def test_the_description_of_a_field_reaches_the_guard(self):
        errors = io.StringIO()
        with contextlib.redirect_stderr(errors):
            self.assertNotEqual(Workspace(self.SDL).run(), 0)
        self.assertIn("url : ", errors.getvalue())
        self.assertIn("shop_get", errors.getvalue())
        self.assertEqual(Workspace(self.SDL, SETTINGS + '\n[secrets]\nredact = ["url"]\n').run(), 0)


class SuccessField(unittest.TestCase):
    """Champ booléen de réussite d'une mutation (`[graphql] success_field`, Linear, lot C10 a)."""

    SDL = SDL.replace("  ping: Boolean", "  thingDelete(id: ID!): DeletePayload!\n  thingMaybe(id: ID!): MaybePayload!\n  ping: Boolean", 1) + """
type DeletePayload { success: Boolean! entityId: String! }
type MaybePayload { success: Boolean entityId: String! }
"""

    def operations(self, line: str) -> dict:
        workspace = Workspace(self.SDL, SETTINGS.replace("[services]", f"[graphql]\n{line}\n[services]"))
        self.assertEqual(workspace.run(), 0)
        self.cases, self.report = workspace.case, workspace.coverage()
        return workspace.operations()

    def test_success_field_is_read_as_a_success_code(self):
        operations = self.operations('success_field = "success"')
        self.assertEqual(operations["thing_delete"]["errors"], {"style": "success_code", "code": "/data/thingDelete/success", "success": True})
        self.assertIs(self.cases("thing_delete")["response"]["body"]["data"]["thingDelete"]["success"], True)
        # Champ facultatif, résultat sans le champ, requête : style GraphQL gardé ; userErrors garde sa lecture
        self.assertEqual(operations["thing_maybe"]["errors"], {"style": "graphql_errors"})
        self.assertEqual(operations["ping"]["errors"], {"style": "graphql_errors"})
        self.assertEqual(operations["shop_get"]["errors"], {"style": "graphql_errors"})
        self.assertEqual(operations["item_create"]["errors"]["style"], "graphql_errors")
        self.assertIn("mutations dont la réussite est lue dans success ([graphql] success_field, style success_code) : 1", self.report)

    def test_without_the_setting_nothing_changes(self):
        self.assertEqual(self.operations("")["thing_delete"]["errors"], {"style": "graphql_errors"})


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


class UnionResults(unittest.TestCase):
    """Réglages du lot C6 bis (Swan) : résultats en union, arêtes, implémentations, scalaires."""

    SDL = """
type Query {
  "List accounts."
  accounts(first: Int! = 50, after: String): AccountConnection!
  "Check an IBAN."
  ibanCheck(iban: Iban!): IbanCheck!
}
type Mutation {
  "Close an account."
  closeAccount(input: CloseInput!): ClosePayload!
  "Send money."
  sendMoney(input: CloseInput!): SendPayload!
  "Open an account."
  openAccount(input: CloseInput!): OpenPayload!
  "Rename an account."
  renameAccount(input: CloseInput!): RenamePayload!
}
scalar Iban
scalar Amount
type PageInfo { hasNextPage: Boolean! endCursor: String }
type AccountConnection { totalCount: Int! pageInfo: PageInfo! edges: [AccountEdge!]! }
type AccountEdge { cursor: String! node: Account! }
type Account { id: ID! name: String! secret: String! holder: Holder statusInfo: StatusInfo! }
type Holder { id: ID! name: String! owner: Owner consent: Consent }
type Owner { id: ID! name: String! consent: Consent }
interface StatusInfo { status: String! }
type Opened implements StatusInfo { status: String! }
type ConsentPendingInfo implements StatusInfo { status: String! consent: Consent! }
type Consent { id: ID! consentUrl: String! }
interface Rejection { message: String! }
type NotFoundRejection implements Rejection { message: String! id: ID! }
type ForbiddenRejection implements Rejection { message: String! }
union ClosePayload = CloseSuccess | NotFoundRejection | ForbiddenRejection
type CloseSuccess { consent: Consent! }
union SendPayload = SendSuccess | ForbiddenRejection
type SendSuccess { payment: Account! consent: Consent }
union OpenPayload = OpenSuccess | OpenPending | NotFoundRejection
type OpenSuccess { account: Account! }
type OpenPending { consent: Consent! }
union RenamePayload = RenameSuccess
type RenameSuccess { account: Account! }
union IbanCheck = ValidIban | InvalidIban
type ValidIban { iban: String! bank: String detail: Int place: Place }
type InvalidIban { iban: String! code: String! detail: String place: [Place!] }
type Place { id: ID! }
input CloseInput { accountId: ID! amount: Amount iban: Iban }
"""

    GRAPHQL = """
[graphql]
union_results = true
rejections = "Rejection$"
edge_nodes = true
implementations = "ConsentPending"
expand = ["Consent"]
omit_fields = ["Account.secret"]

[graphql.scalars]
Amount = "string"

[graphql.results]
"mutation sendMoney" = "payment"

[exclude]
"mutation openAccount" = "deux succès sans champ commun"
"""

    def workspace(self, graphql: str | None = None) -> Workspace:
        return Workspace(self.SDL, SETTINGS.replace('operation = "shop_get"', 'operation = "account_list"') + (self.GRAPHQL if graphql is None else graphql))

    def test_union_members_are_read(self):
        schema = generate.graphql_sdl(self.SDL)
        self.assertEqual(schema["types"]["ClosePayload"]["possibleTypes"], ["CloseSuccess", "NotFoundRejection", "ForbiddenRejection"])
        self.assertEqual(schema["types"]["ConsentPendingInfo"]["interfaces"], ["StatusInfo"])

    def test_mutation_output_points_the_success_field(self):
        workspace = self.workspace()
        try:
            self.assertEqual(workspace.run(), 0)
            operations = workspace.operations()
            close = operations["close_account"]
            document = close["http"]["body"]["graphql"]["query"]
            # Le succès seul est sélectionné avec __typename : le membre rendu est lu par
            # errors.rejection, rien d'un rejet (libellé) n'est demandé
            self.assertIn("__typename\n    ... on CloseSuccess { consent { id consentUrl } }", document)
            self.assertNotIn("Rejection", document)
            self.assertEqual(close["output"]["pointer"], "/data/closeAccount/consent")
            self.assertEqual(close["errors"], {"style": "graphql_errors",
                                               "rejection": {"pointer": "/data/closeAccount", "success": ["CloseSuccess"]}})
            case = workspace.case("close_account")
            self.assertEqual(case["response"]["body"]["data"]["closeAccount"]["__typename"], "CloseSuccess")
            self.assertEqual(case["output"], {"consent": {"id": "id-1", "consentUrl": "exemple"}})
            # Succès à plusieurs champs : champ nommé par [graphql.results]
            send = operations["send_money"]
            self.assertEqual(send["output"]["pointer"], "/data/sendMoney/payment")
            self.assertIn("... on SendSuccess { payment {", send["http"]["body"]["graphql"]["query"])
            self.assertEqual(send["errors"]["rejection"], {"pointer": "/data/sendMoney", "success": ["SendSuccess"]})
            # Union sans rejet : même sortie, aucun membre à lire
            self.assertEqual(operations["rename_account"]["output"]["pointer"], "/data/renameAccount/account")
            self.assertEqual(operations["rename_account"]["errors"], {"style": "graphql_errors"})
            # Requête à résultat en union : jamais de rejet déclaré
            self.assertEqual(operations["iban_check_get"]["errors"], {"style": "graphql_errors"})
            self.assertNotIn("open_account", operations)
            coverage = workspace.coverage()
            self.assertIn("mutations à résultat en union ([graphql] union_results) : 2 dont les rejets typés sont lus par errors.rejection", coverage)
            self.assertIn("nom du type en provider_code ; rien d'un rejet n'est sélectionné) ; 2 dont la sortie pointe le champ du succès", coverage)
            self.assertNotIn("sans champ de succès unique", coverage)
        finally:
            workspace.close()

    def test_success_without_single_field_is_rendered_whole(self):
        workspace = self.workspace(self.GRAPHQL.split("[graphql.results]")[0])
        try:
            self.assertEqual(workspace.run(), 0)
            operations = workspace.operations()
            # Succès à plusieurs champs, ou plusieurs succès : le membre de succès rendu sort
            # entier ; les rejets sont lus par leur type, jamais sélectionnés
            send = operations["send_money"]
            self.assertEqual(send["output"]["pointer"], "/data/sendMoney")
            self.assertEqual(send["errors"]["rejection"], {"pointer": "/data/sendMoney", "success": ["SendSuccess"]})
            opened = operations["open_account"]
            document = opened["http"]["body"]["graphql"]["query"]
            self.assertEqual(opened["output"]["pointer"], "/data/openAccount")
            self.assertEqual(opened["errors"]["rejection"], {"pointer": "/data/openAccount", "success": ["OpenSuccess", "OpenPending"]})
            self.assertIn("... on OpenPending { consent { id consentUrl } }", document)
            self.assertNotIn("Rejection", document)
            self.assertNotIn("message", document)
            case = workspace.case("open_account")
            self.assertEqual(case["output"]["open_account"]["__typename"], "OpenSuccess")
            coverage = workspace.coverage()
            self.assertIn("mutations à résultat en union ([graphql] union_results) : 3 dont les rejets typés sont lus par errors.rejection", coverage)
            self.assertIn("sans champ de succès unique (membre de succès rendu entier, avec __typename ; "
                          "un champ se choisit par [graphql.results]) : openAccount, sendMoney", coverage)
        finally:
            workspace.close()

    def test_edges_interfaces_expand_and_omitted_fields(self):
        workspace = self.workspace()
        try:
            self.assertEqual(workspace.run(), 0)
            operations = workspace.operations()
            listing = operations["account_list"]
            document = listing["http"]["body"]["graphql"]["query"]
            self.assertIn("edges { cursor node { id name holder { id name owner { id } consent { id consentUrl } } "
                          "statusInfo { status __typename ... on ConsentPendingInfo { consent { id consentUrl } } } } }", document)
            self.assertNotIn("secret", document)
            self.assertEqual(listing["output"]["pointer"], "/data/accounts/edges")
            self.assertEqual(listing["pagination"]["next"], "/data/accounts/pageInfo/endCursor")
            case = workspace.case("account_list")
            node = case["output"]["accounts"][0]["node"]
            self.assertEqual(node["statusInfo"]["__typename"], "ConsentPendingInfo")
            self.assertEqual(node["statusInfo"]["consent"], {"id": "id-1", "consentUrl": "exemple"})
            # Requête à résultat en union : un fragment par membre, union rendue entière
            check = operations["iban_check_get"]
            # Champ de même nom et d'autre forme dans un second fragment (GraphQL le refuse) : écarté
            self.assertIn("__typename\n    ... on ValidIban { iban bank detail place { id } }\n    ... on InvalidIban { iban code }", check["http"]["body"]["graphql"]["query"])
            self.assertEqual(check["output"]["pointer"], "/data/ibanCheck")
            coverage = workspace.coverage()
            self.assertIn("champs écartés d'un fragment (même nom et autre forme que dans un fragment de la même sélection, que GraphQL refuse) : "
                          "InvalidIban.detail, InvalidIban.place", coverage)
            for note in ("implémentations d'interface sélectionnées par fragment ([graphql] implementations) : ConsentPendingInfo",
                         "types toujours développés ([graphql] expand) : Consent",
                         "champs jamais sélectionnés ([graphql] omit_fields) : Account.secret",
                         "nœuds des arêtes des connexions sélectionnés comme des objets de premier niveau ([graphql] edge_nodes)"):
                self.assertIn(note, coverage)
        finally:
            workspace.close()

    def test_omitted_identifier_of_a_deep_object(self):
        workspace = self.workspace(self.GRAPHQL.replace('omit_fields = ["Account.secret"]', 'omit_fields = ["Account.secret", "Owner.id"]'))
        try:
            self.assertEqual(workspace.run(), 0)
            document = workspace.operations()["account_list"]["http"]["body"]["graphql"]["query"]
            self.assertIn("holder { id name consent { id consentUrl } }", document)
            self.assertNotIn("owner", document)
        finally:
            workspace.close()

    def test_case_path_resolves_an_address_label(self):
        # Étiquette d'adresse dans le chemin de l'adresse de base : le cas porte le chemin réel
        settings = SETTINGS.replace("https://api.essai.lyxal.test", "https://api.essai.lyxal.test/{environment}")
        workspace = Workspace(self.SDL, settings.replace('operation = "shop_get"', 'operation = "account_list"')
                              + '\n[cases]\nconfig = { environment = "bac-a-sable" }\n' + self.GRAPHQL)
        try:
            self.assertEqual(workspace.run(), 0)
            case = workspace.case("account_list")
            self.assertEqual(case["request"]["path"], "/bac-a-sable/graphql")
            self.assertEqual(case["config"], {"environment": "bac-a-sable"})
        finally:
            workspace.close()

    def test_scalars_are_typed(self):
        workspace = self.workspace()
        try:
            self.assertEqual(workspace.run(), 0)
            fields = workspace.operations()["close_account"]["input"]["fields"]["input"]["pipeline"][1]["options"]["schema"]["fields"]
            self.assertEqual(fields["amount"]["pipeline"][0]["rule"], "required_string")
            coverage = workspace.coverage()
            self.assertIn("scalaires propres au schéma typés par [graphql.scalars] : Amount (string)", coverage)
            self.assertIn("scalaires GraphQL sans règle connue (taille sérialisée bornée) : Iban", coverage)
        finally:
            workspace.close()

    def test_settings_are_checked(self):
        for graphql in ('[graphql]\nunion_results = true\n[graphql.results]\n"mutation absent" = "x"\n',
                        '[graphql]\nunion_results = true\n[graphql.results]\n"mutation closeAccount" = "absent"\n',
                        '[graphql]\nrejections = "("\n',
                        '[graphql]\nexpand = "Consent"\n',
                        '[graphql.scalars]\nAmount = "text"\n',
                        '[graphql.scalars]\nString = "string"\n',
                        '[graphql.scalars]\nAccount = "string"\n'):
            workspace = self.workspace(graphql)
            try:
                self.assertEqual(workspace.run(), 2, graphql)
            finally:
                workspace.close()

    def test_without_the_settings_nothing_changes(self):
        workspace = self.workspace("")
        try:
            self.assertEqual(workspace.run(), 0)
            operations = workspace.operations()
            # Union non développée (signalée), arêtes en identifiants, aucun fragment
            self.assertEqual(operations["close_account"]["http"]["body"]["graphql"]["query"],
                             "mutation CloseAccount($input: CloseInput!) {\n  closeAccount(input: $input) {\n    __typename\n  }\n}")
            self.assertEqual(operations["close_account"]["output"]["pointer"], "/data/closeAccount")
            self.assertNotIn("... on", operations["account_list"]["http"]["body"]["graphql"]["query"])
            self.assertIn("edges { cursor node { id } }", operations["account_list"]["http"]["body"]["graphql"]["query"])
        finally:
            workspace.close()


class TestGraphql(unittest.TestCase):
    def test_test_graphql_is_reproduced(self):
        self.assertEqual(generate.main([str(TEST_GRAPHQL), "--check"]), 0)


if __name__ == "__main__":
    unittest.main()

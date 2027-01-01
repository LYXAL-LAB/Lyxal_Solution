#!/usr/bin/env python3
"""Essais des secrets rendus dans les réponses (lot F4 de lyxal_connect) ou demandés en entrée (lot P5) : reconnaissance
(`secret_names.py`), choix exigé par le générateur (`[secrets]` de `generate.toml`) et contrôle
des cas enregistrés par la CI (`check_connectors.recorded_secrets`).

    python3 -I scripts/connect/tests/test_secrets.py
"""

from __future__ import annotations

import contextlib
import copy
import importlib.util
import io
import json
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]


def load(name: str, path: Path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


base = load("test_generate_base", HERE / "test_generate.py")
check = load("check_connectors", ROOT / "scripts" / "ci" / "check_connectors.py")
names = check.secret_names
SIGNED = "https://fichiers.essai.lyxal.test/a.pdf?X-Amz-Signature=jeton-exemple"


class PagedLists(unittest.TestCase):
    """Contrôles de la CI sur les listes suivies page par page (lot C9 a)."""

    def failures(self, operation: dict) -> tuple[list[str], list[str]]:
        with tempfile.TemporaryDirectory() as place:
            directory = Path(place) / "essai"
            (directory / "services").mkdir(parents=True)
            (directory / "services" / "a.json").write_text(json.dumps({"operations": [operation]}), encoding="utf-8")
            return check.contrary_filters(directory), check.missing_max_pages(directory)

    def test_contrary_filter_and_missing_max_pages_are_refused(self):
        paged = {"id": "widget_list", "http": {"query": {"after": "input.after", "before": "input.before"}},
                 "pagination": {"style": "cursor_param", "param": "after", "next": "/next"}}
        self.assertEqual([len(f) for f in self.failures(paged)], [1, 1])
        paged["http"]["query"].pop("before")
        self.assertEqual(self.failures({**paged, "max_pages": 50}), ([], []))

    def test_a_received_date_is_checked_beyond_its_shape(self):
        """Défaut de treize connecteurs (lot F7) : « 2026-13-01 » a la bonne forme et n'est pas une date."""
        shape = 'fn::validation_regex($r.at, "^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}Z$").valid'
        for body, found in ((shape, 1), (shape + " AND fn::validation_iso8601($r.at, true).valid", 0),
                            ('fn::validation_regex($id, "^[0-9]{4}$").valid', 0)):
            with self.subTest(body=body), tempfile.TemporaryDirectory() as place:
                (Path(place) / "functions").mkdir()
                (Path(place) / "functions" / "a.surql").write_text(
                    f"DEFINE FUNCTION OVERWRITE fn::connect_op_a_v0_b_response($p: object) {{ RETURN {body}; }};", encoding="utf-8")
                self.assertEqual(len(check.unchecked_dates(Path(place))), found)

    def test_a_declared_list_is_a_list_in_the_recorded_answer(self):
        """Défaut de Lightspeed Retail et d'Edusign (lot P12) : pointeur d'une autre forme, passe finie sans erreur."""
        def failures(pagination: dict, body, settings: str = "", output: dict | None = None) -> int:
            with tempfile.TemporaryDirectory() as place:
                directory, cases = Path(place) / "essai", Path(place) / "cas"
                (directory / "services").mkdir(parents=True)
                cases.mkdir()
                (directory / "services" / "a.json").write_text(json.dumps({"operations": [
                    {"id": "widget_list", "pagination": pagination, "output": output}]}), encoding="utf-8")
                (cases / "widget_list.json").write_text(json.dumps({"response": {"status": 200, "body": body}}), encoding="utf-8")
                (directory / "generate.toml").write_text(settings, encoding="utf-8")
                return len(check.unlisted_pages(directory, cases))

        pages = {"style": "page_number", "param": "page"}
        cursor = {"style": "cursor_param", "param": "after", "next": "/version", "items": "/data", "stop_on_empty": True}
        self.assertEqual(failures(cursor, {"Quotes": [], "version": 3}), 1)
        self.assertEqual(failures(cursor, {"data": [], "version": 3}), 0)
        self.assertEqual(failures({**pages, "items": "/result"}, {"result": {"data": []}}), 1)
        self.assertEqual(failures({**pages, "items": "/result/data"}, {"result": {"data": []}}), 0)
        self.assertEqual((failures(pages, []), failures(pages, {"data": []})), (0, 1))
        self.assertEqual(failures(pages, {"data": []}, output={"pointer": "/data"}), 0)
        accepted = '[pagination.exceptions]\nwidget_list = "exemple du service incomplet"\n'
        self.assertEqual(failures(pages, {"data": {}}, accepted, {"pointer": "/data"}), 0)
        self.assertEqual(failures(pages, [], accepted), 1)
        self.assertEqual(failures(pages, [], '[pagination.exceptions]\nwidget_list = ""\n'), 1)

    def test_a_page_input_is_followed_or_explained(self):
        """Défaut de Lightspeed Retail (lot P12) : `after` offert sans suite déclarée, première page rendue comme la liste."""
        def failures(query: dict, settings: str = "", **more) -> int:
            with tempfile.TemporaryDirectory() as place:
                directory = Path(place) / "essai"
                (directory / "services").mkdir(parents=True)
                (directory / "services" / "a.json").write_text(json.dumps({"operations": [
                    {"id": "widget_list", "http": {"query": query}, **more}]}), encoding="utf-8")
                (directory / "generate.toml").write_text(settings, encoding="utf-8")
                return len(check.unlisted_pages(directory, directory))

        for name in ("after", "pageNumber", "page[after]", "startIndex", "continuation_token"):
            self.assertEqual(failures({name: "input.x"}), 1, name)
        self.assertEqual(failures({"limit": "input.x", "status": "input.y", "page": "1"}), 0)
        # Bornes d'un intervalle : une raison écrite, pas une règle générale
        self.assertEqual(failures({"range[start]": "input.x", "range[end]": "input.y"}), 1)
        self.assertEqual(failures({"after": "input.x"}, id="widget_get"), 0)
        self.assertEqual(failures({"after": "input.x"}, functions={"response": "fn::x"}), 0)
        self.assertEqual(failures({"after": "input.x"}, pagination={"style": "none"}), 1)
        accepted = '[pagination.exceptions]\nwidget_list = "after est une date, pas une page"\n'
        self.assertEqual(failures({"after": "input.x"}, accepted), 0)
        self.assertEqual(failures({"limit": "input.x"}, accepted), 1)

    def test_a_package_names_the_hosts_of_all_its_addresses(self):
        def failures(header: dict) -> list[str]:
            with tempfile.TemporaryDirectory() as place:
                directory = Path(place) / "essai"
                directory.mkdir()
                (directory / "connector.json").write_text(json.dumps(header), encoding="utf-8")
                return check.undeclared_hosts(directory)

        region = {"source": "config", "hosts": {"eu": {"api": "eu.essai.test"}, "us": {"api": "us.essai.test"}}}
        chosen = {"base_url": "https://{region.api}/v1", "address_labels": {"region": region}}
        # Défaut de Dashdoc et Samsara (lot P6) : aucun hôte
        self.assertEqual(failures({**chosen, "hosts": {"exact": [], "suffixes": []}}), ["essai : aucun hôte déclaré (hosts)"])
        # Un hôte du choix oublié, puis une adresse de jeton ailleurs
        self.assertEqual(len(failures({**chosen, "hosts": {"exact": ["eu.essai.test"]}})), 1)
        both = {**chosen, "hosts": {"exact": ["eu.essai.test", "us.essai.test"]}}
        self.assertEqual(failures(both), [])
        self.assertEqual(len(failures({**both, "auth": [{"kind": "oauth2_code", "token_url": "https://autre.test/token"}]})), 1)
        # Étiquette libre : un suffixe la couvre, un nom exact non
        shop = {"base_url": "https://{shop}.essai.test"}
        self.assertEqual(failures({**shop, "hosts": {"suffixes": ["essai.test"]}}), [])
        self.assertEqual(len(failures({**shop, "hosts": {"exact": ["essai.test"]}})), 1)
        # Adresse choisie par la personne : aucun hôte à déclarer
        self.assertEqual(failures({"destination": "user_chosen"}), [])

    def test_own_response_function_of_a_list_declares_max_pages(self):
        own = {"id": "widget_list", "functions": {"request": True, "response": True}}
        self.assertEqual([len(f) for f in self.failures(own)], [0, 1])
        self.assertEqual(self.failures({**own, "max_pages": 1}), ([], []))
        self.assertEqual(self.failures({**own, "id": "user_whoami"}), ([], []))

    def test_graphql_and_date_bounds(self):
        graphql = {"id": "a_list", "max_pages": 50, "pagination": {"style": "graphql_cursor", "field": "after"},
                   "http": {"body": {"graphql": {"variables": {"first": "input.first", "last": "input.last"}}}}}
        self.assertEqual(len(self.failures(graphql)[0]), 1)
        dates = {"id": "a_list", "max_pages": 50, "pagination": {"style": "page_number", "param": "page"},
                 "http": {"query": {"page": "input.page", "before": "input.before", "per_page": "input.per_page"}}}
        self.assertEqual(self.failures(dates), ([], []))


class Recognition(unittest.TestCase):
    """À quoi un secret se reconnaît."""

    def test_names(self):
        for name in ("password", "clientSecret", "temp_clone_token", "apiKey", "private_key", "verificationCode",
                     "signed_url", "uploadUrl", "Card-Code", "encoded_jit_config"):
            self.assertTrue(names.secret_name(name), name)
        for name in ("next_page_token", "nextSyncToken", "token_type", "password_updated_at", "secret_id", "expires_at",
                     "keyword", "country_code", "url", "pinned", ""):
            self.assertFalse(names.secret_name(name), name)

    def test_values(self):
        self.assertEqual(names.in_value({"lien": SIGNED}), {"lien": "/lien"})
        self.assertEqual(names.in_value({"a": [{"token": "jeton-exemple"}]}), {"token": "/a/*/token"})
        self.assertEqual(names.in_value({"adresse": "https://nom:jeton-exemple@essai.lyxal.test/"}), {"adresse": "/adresse"})
        # Compte de jetons, booléen, valeur vide, adresse sans signature : aucun secret
        self.assertEqual(names.in_value({"token": 12, "password": True, "secret": "", "url": "https://essai.lyxal.test/a?page=2"}), {})
        self.assertEqual(names.in_value({"pin": 1234}), {"pin": "/pin"})
        # Paire nom / valeur (en-tête d'un webhook)
        self.assertEqual(names.in_value({"headers": [{"key": "X-Secret", "value": "jeton-exemple"}, {"key": "Accept", "value": "a"}]}),
                         {"value": "/headers/*/value"})
        # Petit objet qui ne porte guère que son échéance
        self.assertEqual(names.in_value({"file": {"url": "https://essai.lyxal.test/a", "expiry_time": "2026-01-01"}}), {"url": "/file/url"})

    def test_redaction(self):
        value = {"url": "u", "token": "t", "items": [{"token": "t", "file": {"url": "u", "name": "n"}}], "self": {"url": "u"}}
        self.assertEqual(names.redacted(value, ["token"]),
                         {"url": "u", "items": [{"file": {"url": "u", "name": "n"}}], "self": {"url": "u"}})
        self.assertEqual(names.redacted(value, ["/items/*/file/url", "/url"]),
                         {"token": "t", "items": [{"token": "t", "file": {"name": "n"}}], "self": {"url": "u"}})
        self.assertEqual(names.redacted(value, ["/**/file/url"])["items"], [{"token": "t", "file": {"name": "n"}}])
        self.assertEqual(names.redacted(value, ["/**/file/url"])["url"], "u")


class Generator(unittest.TestCase):
    """Un champ secret de la description arrête la génération tant qu'aucun choix n'est fait."""

    def generated(self, settings: str = "", properties: dict | None = None, example: dict | None = None):
        spec = copy.deepcopy(base.MINIMAL)
        media = spec["paths"]["/v1/widgets/{widget_id}"]["get"]["responses"]["200"]["content"]["application/json"]
        media["schema"]["properties"].update({"token": {"type": "string"}} if properties is None else properties)
        if example is not None:
            media["example"] = example
        workspace = base.Workspace(spec, base.SETTINGS.replace("[test]", settings + "\n[test]", 1))
        errors = io.StringIO()
        try:
            with contextlib.redirect_stderr(errors), contextlib.redirect_stdout(io.StringIO()):
                code = workspace.run()
                if code == 0:
                    self.assertEqual(workspace.run("--check"), 0, errors.getvalue())
            if code != 0:
                return code, errors.getvalue(), None, None
            case = json.loads((workspace.cases / "widget_get.json").read_text(encoding="utf-8"))
            return code, (workspace.directory / "coverage.md").read_text(encoding="utf-8"), workspace.operations().get("widget_get"), case
        finally:
            workspace.close()

    def test_an_undecided_secret_stops_the_generation(self):
        code, errors, _, _ = self.generated()
        self.assertNotEqual(code, 0)
        self.assertIn("champs secrets rendus par une réponse, sans choix", errors)
        self.assertIn("token : 1 opération(s), widget_get", errors)

    def test_a_secret_found_only_in_the_example_stops_the_generation(self):
        code, errors, _, _ = self.generated(properties={"lien": {"type": "string"}}, example={"id": "w1", "lien": SIGNED})
        self.assertNotEqual(code, 0)
        self.assertIn("lien : 1 opération(s), widget_get", errors)

    def test_a_removed_secret_stays_in_the_recorded_response(self):
        for settings in ('[secrets]\nredact = ["token"]\n', '[secrets.operations]\nwidget_get = ["token"]\n'):
            code, report, operation, case = self.generated(settings, example={"id": "w1", "token": "jeton-exemple"})
            self.assertEqual(code, 0, report)
            self.assertEqual(operation["output"]["redact"], ["token"])
            self.assertEqual(case["response"]["body"], {"id": "w1", "token": "jeton-exemple"})
            self.assertEqual(case["output"], {"id": "w1"})
            self.assertIn("champs secrets retirés des réponses (output.redact) : token (1)", report)

    def test_a_pointer_only_treats_its_own_place(self):
        """Même nom à deux endroits, l'un absent de l'exemple : un seul pointeur ne suffit pas."""
        side = {"type": "object", "properties": {"token": {"type": "string"}, "id": {"type": "string"}}}
        properties = {"left": side, "right": {"type": "array", "items": copy.deepcopy(side)}}
        example = {"id": "w1", "left": {"token": "jeton-exemple", "id": "l1"}}
        code, errors, _, _ = self.generated('[secrets.operations]\nwidget_get = ["/left/token"]\n', properties, example)
        self.assertNotEqual(code, 0)
        self.assertIn("token : 1 opération(s), widget_get", errors)
        for entries in ('"/left/token", "/right/*/token"', '"/**/token"', '"token"'):
            code, report, _, _ = self.generated(f'[secrets.operations]\nwidget_get = [{entries}]\n', properties, example)
            self.assertEqual(code, 0, report)

    def test_a_reasoned_exception_keeps_the_field(self):
        for key in ("token", "widget_get:token", "widget_*:tok*"):
            code, report, operation, _ = self.generated(f'[secrets.exceptions]\n"{key}" = "identifiant public, sans effet"\n')
            self.assertEqual(code, 0, report)
            self.assertNotIn("output", operation)
            self.assertIn("acceptés avec leur raison", report)
        code, errors, _, _ = self.generated('[secrets.exceptions]\ntoken = ""\n')
        self.assertNotEqual(code, 0)
        self.assertIn("raison de 10 caractères au moins", errors)

    def test_an_undeclared_secret_follows_its_witness(self):
        """Champ que la description ne dit pas ([secrets.undeclared]) : retiré là où le témoin est."""
        code, report, operation, _ = self.generated('[secrets.undeclared]\n"@adresse.signee" = "taille"\n', {"taille": {"type": "integer"}})
        self.assertEqual(code, 0, report)
        self.assertEqual(operation["output"]["redact"], ["@adresse.signee"])

    def test_useless_settings_are_refused(self):
        for settings in ('[secrets]\nredact = ["token", "password"]\n',
                         '[secrets]\nredact = ["token"]\n[secrets.exceptions]\npassword = "jamais rencontré ici"\n',
                         '[secrets]\nredact = ["token"]\n[secrets.operations]\nwidget_inconnu = ["token"]\n'):
            code, errors, _, _ = self.generated(settings)
            self.assertNotEqual(code, 0, settings)
            self.assertIn("jamais rencontrés", errors)
        code, errors, _, _ = self.generated('[secrets]\nretirer = ["token"]\n')
        self.assertNotEqual(code, 0)
        self.assertIn("clés inconnues", errors)


class InputNames(unittest.TestCase):
    """Entrées qui portent un secret (lot P5)."""

    @staticmethod
    def operation(name: str, rule: str = "string", body: dict | None = None) -> dict:
        return {"id": "ecriture", "input": {"fields": {name: {"pipeline": [{"rule": rule}]}}},
                "http": {"body": {"json": body or {name: f"input.{name}"}}}}

    def test_names_rules_and_sent_names(self):
        for name in ("approval_password", "job_token", "import_url", "mirrorUrl", "otp"):
            self.assertEqual(names.in_inputs(self.operation(name)), [name])
        for name in ("page_token", "token_type", "web_url", "import_status"):
            self.assertEqual(names.in_inputs(self.operation(name)), [], name)
        # Drapeau et choix : jamais un secret ; nombre : seulement s'il est un code
        self.assertEqual(names.in_inputs(self.operation("secret", "boolean")), [])
        self.assertEqual(names.in_inputs(self.operation("token", "integer")), [])
        self.assertEqual(names.in_inputs(self.operation("pin", "integer")), ["pin"])
        # Jeton de la page suivante, dit par la pagination de l'opération
        paged = self.operation("token")
        paged["pagination"] = {"style": "cursor_param", "param": "token", "next": "/token"}
        self.assertEqual(names.in_inputs(paged), [])
        # Nom anodin d'une entrée envoyée sous un nom secret
        self.assertEqual(names.in_inputs(self.operation("valeur", body={"password": "input.valeur"})), ["valeur"])

    def test_nested_objects_and_lists(self):
        hook = {"schema": {"fields": {"secret": {"pipeline": [{"rule": "string"}]}, "name": {}}}}
        operation = {"id": "ecriture", "input": {"fields": {"hooks": {"pipeline": [{"rule": "array", "options": {"items": hook}}]}}}}
        self.assertEqual(names.in_inputs(operation), ["hooks.secret"])


class GeneratorInputs(unittest.TestCase):
    """Une entrée au nom secret arrête la génération tant qu'aucun choix n'est fait."""

    def generated(self, settings: str = "", required: bool = False, only: bool = False):
        spec = copy.deepcopy(base.MINIMAL)
        schema = spec["paths"]["/v1/widgets"]["post"]["requestBody"]["content"]["application/json"]["schema"]
        if only:
            schema.update(properties={}, required=[])
        schema["properties"]["password"] = {"type": "string", "maxLength": 80}
        if required:
            schema["required"] = [*schema["required"], "password"]
        workspace = base.Workspace(spec, base.SETTINGS.replace("[test]", settings + "\n[test]", 1))
        errors = io.StringIO()
        try:
            with contextlib.redirect_stderr(errors), contextlib.redirect_stdout(io.StringIO()):
                code = workspace.run()
            if code != 0:
                return code, errors.getvalue(), None
            return code, (workspace.directory / "coverage.md").read_text(encoding="utf-8"), workspace.operations().get("widget_create")
        finally:
            workspace.close()

    def test_an_undecided_input_stops_the_generation(self):
        code, errors, _ = self.generated()
        self.assertNotEqual(code, 0)
        self.assertIn("entrées au nom secret, sans choix", errors)
        self.assertIn("password : 1 opération(s), widget_create", errors)

    def test_a_secret_input_is_removed_even_when_required(self):
        for required in (False, True):
            code, report, operation = self.generated('[inputs.body_omitted]\n"POST /v1/widgets" = ["password"]\n', required)
            self.assertEqual(code, 0, report)
            self.assertNotIn("password", json.dumps(operation))

    def test_a_reason_accepts_the_input(self):
        for key in ("password", '"widget_create:password"'):
            code, report, operation = self.generated(f'[secrets.inputs]\n{key} = "nom d\'un champ libre, jamais un accès"\n')
            self.assertEqual(code, 0, report)
            self.assertIn("password", operation["input"]["fields"])
            self.assertIn("entrées au nom secret acceptées avec leur raison", report)

    def test_short_or_useless_reasons_are_refused(self):
        self.assertIn("raison de 10 caractères au moins", self.generated('[secrets.inputs]\npassword = "non"\n')[1])
        self.assertIn("jamais rencontrées : otp", self.generated(
            '[secrets.inputs]\npassword = "nom d\'un champ libre"\notp = "jamais rencontré ici"\n')[1])

    def test_a_body_made_only_of_removed_properties_disappears(self):
        code, report, operation = self.generated('[inputs.body_omitted]\n"POST /v1/widgets" = ["password"]\n', only=True)
        self.assertEqual(code, 0, report)
        self.assertEqual(operation["input"]["fields"], {})
        self.assertNotIn("body", operation["http"])


class DeliveredInputs(unittest.TestCase):
    """La CI lit les entrées de tous les paquets, opérations écrites à la main comprises."""

    def failures(self, field: str, settings: str | None = None, header: dict | None = None) -> list[str]:
        with tempfile.TemporaryDirectory() as temp:
            directory = Path(temp) / "essai"
            (directory / "services").mkdir(parents=True)
            (directory / "connector.json").write_text(json.dumps(header or {}), encoding="utf-8")
            (directory / "services" / "s.json").write_text(json.dumps({"operations": [InputNames.operation(field)]}), encoding="utf-8")
            if settings is not None:
                (directory / "generate.toml").write_text(settings, encoding="utf-8")
            return check.secret_inputs(directory)

    def test_refused_then_accepted_with_a_reason(self):
        [failure] = self.failures("access_token")
        self.assertIn("essai : entrée secrète sans choix, access_token (ecriture)", failure)
        self.assertEqual(self.failures("access_token", '[secrets.inputs]\naccess_token = "référence sans effet seule"\n'), [])
        self.assertIn("raison", self.failures("access_token", '[secrets.inputs]\naccess_token = "non"\n')[0])
        self.assertIn("jamais rencontrée (otp)", self.failures("name", '[secrets.inputs]\notp = "jamais rencontré ici"\n')[0])

    def test_connection_and_trigger_settings_are_read(self):
        field = {"api_key": {"pipeline": [{"rule": "string"}]}}
        self.assertIn("(connexion)", self.failures("name", header={"address_labels": field})[0])
        self.assertIn("(déclencheur a)", self.failures("name", header={"triggers": [{"id": "a", "config": {"fields": field}}]})[0])

    def test_delivered_connectors_have_no_secret_input(self):
        for directory in sorted((ROOT / "crates" / "lyxal_connect" / "connectors").iterdir()):
            if directory.is_dir():
                self.assertEqual(check.secret_inputs(directory), [], directory.name)


class RecordedCases(unittest.TestCase):
    """La CI relit les cas enregistrés, connecteurs écrits à la main compris."""

    def failures(self, operation: dict, case: dict, settings: str | None = None) -> list[str]:
        with tempfile.TemporaryDirectory() as temp:
            directory, cases = Path(temp) / "essai", Path(temp) / "cas"
            (directory / "services").mkdir(parents=True)
            cases.mkdir()
            (directory / "services" / "s.json").write_text(json.dumps({"operations": [{"id": "lecture", **operation}]}), encoding="utf-8")
            (cases / "lecture.json").write_text(json.dumps(case), encoding="utf-8")
            if settings is not None:
                (directory / "generate.toml").write_text(settings, encoding="utf-8")
            return check.recorded_secrets(directory, cases=cases)

    CASE = {"response": {"status": 200, "body": {"id": "1", "client_secret": "jeton-exemple"}}, "output": {"id": "1"}}

    def test_an_untreated_secret_fails(self):
        [failure] = self.failures({}, self.CASE)
        self.assertIn("essai/lecture.json : secret rendu sans choix, client_secret (/client_secret)", failure)
        # Adresse signée rendue par une fonction propre, sous un nom quelconque
        [failure] = self.failures({}, {"response": {"body": {"id": "1"}}, "output": {"fichier": SIGNED}})
        self.assertIn("fichier (/fichier)", failure)

    def test_a_removed_secret_passes_but_never_in_the_output(self):
        operation = {"output": {"redact": ["client_secret"]}}
        self.assertEqual(self.failures(operation, self.CASE), [])
        self.assertEqual(len(self.failures(operation, {**self.CASE, "output": {"client_secret": "jeton-exemple"}})), 1)

    def test_exceptions_need_a_reason_and_a_use(self):
        self.assertEqual(self.failures({}, self.CASE, '[secrets.exceptions]\nclient_secret = "valeur masquée par le service"\n'), [])
        self.assertIn("raison", self.failures({}, self.CASE, '[secrets.exceptions]\nclient_secret = "non"\n')[0])
        check.SECRET_EXCEPTIONS["essai"] = {"client_secret": "valeur masquée", "password": "jamais rendu"}
        try:
            self.assertEqual(self.failures({}, self.CASE), ["essai : exception de SECRET_EXCEPTIONS jamais rencontrée (password)"])
        finally:
            del check.SECRET_EXCEPTIONS["essai"]

    def test_delivered_connectors_have_no_untreated_secret(self):
        for directory in sorted((ROOT / "crates" / "lyxal_connect" / "connectors").iterdir()):
            if directory.is_dir():
                self.assertEqual(check.recorded_secrets(directory), [], directory.name)


if __name__ == "__main__":
    unittest.main()

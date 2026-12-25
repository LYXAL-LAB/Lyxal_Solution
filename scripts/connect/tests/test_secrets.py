#!/usr/bin/env python3
"""Essais des secrets rendus dans les réponses (lot F4 de lyxal_connect) : reconnaissance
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

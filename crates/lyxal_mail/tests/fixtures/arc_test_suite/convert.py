#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Convertit la suite de validation ARC de ValiMail en JSON pour `tests/it/arc_suite.rs`.

Source : https://github.com/ValiMail/arc_test_suite, commit
f137dcb9d6d5baeef1310024ce9ccca94a9a92c8, fichier `tests/arc-draft-validation-tests.yml`,
licence MIT (« Copyright <2017> ValiMail Inc. », avis : `LICENSE.txt` de ce dossier).

Usage (PyYAML exigé, à la main ; le JSON produit est versé dans le dépôt) :

    python3 -I convert.py <arc-draft-validation-tests.yml> > validation.json

Seules les données utiles à l'essai sont gardées, sans autre changement : par scénario, les
enregistrements TXT ; par cas, le nom, la référence (`spec`), la description, le message et le
résultat attendu (`cv`).
"""
import json
import sys

import yaml


def main():
    with open(sys.argv[1], encoding="utf-8") as source:
        scenarios = list(yaml.safe_load_all(source))
    out = []
    for scenario in scenarios:
        out.append(
            {
                "description": scenario.get("description", ""),
                "txt_records": {
                    name: str(value) for name, value in scenario.get("txt-records", {}).items()
                },
                "tests": [
                    {
                        "name": name,
                        "spec": str(test.get("spec", "")),
                        "description": str(test.get("description", "")),
                        "message": test["message"],
                        "cv": str(test["cv"]),
                    }
                    for name, test in scenario["tests"].items()
                ],
            }
        )
    json.dump(out, sys.stdout, ensure_ascii=False, indent=1)
    sys.stdout.write("\n")


if __name__ == "__main__":
    main()

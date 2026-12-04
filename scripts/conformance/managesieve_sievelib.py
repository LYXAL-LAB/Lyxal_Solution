#!/usr/bin/env python3
"""Dialogue ManageSieve (RFC 5804) de `sievelib` avec l'hôte lyxal-groupware (sous-lot 10e).

`sievelib` est un OUTIL EXTÉRIEUR (client ManageSieve de Python, licence MPL-2.0), installé par
`scripts/conformance/managesieve.sh` dans un environnement virtuel du dossier de travail ; il
n'est jamais lié à notre code, ni distribué avec lui, ni ajouté au workspace.

Usage (le script `managesieve.sh` le lance avec les valeurs de la ligne `MANAGESIEVETEST`) :
    managesieve_sievelib.py --host H --port P --user U --password W --ca CA --name N

Chaque étape est vérifiée ; un écart est écrit `ÉCART : …` et le code de sortie vaut 1.
"""
import argparse
import os
import sys

from sievelib.managesieve import Client

SCRIPT = (
    'require ["fileinto", "imap4flags"];\n'
    'if header :contains "subject" "facture" {\n'
    '  fileinto :flags "\\\\Flagged" "Factures";\n'
    "  stop;\n"
    "}\n"
)
VACATION = (
    'require ["vacation"];\n'
    'vacation :days 3 :subject "Absent" "Je suis absent jusqu\'au 5.";\n'
)
INVALID = "if true { stop;"

failures = []


def check(condition, label):
    print(("ok     " if condition else "ÉCART : ") + label)
    if not condition:
        failures.append(label)


def main():
    parser = argparse.ArgumentParser()
    for name in ("host", "port", "user", "password", "ca", "name"):
        parser.add_argument(f"--{name}", required=True)
    args = parser.parse_args()
    # Autorité d'essai : lue par ssl.create_default_context de sievelib
    os.environ["SSL_CERT_FILE"] = args.ca

    client = Client(args.host, int(args.port), srvhostname=args.name)
    check(client.connect(args.user, args.password, starttls=True, authmech="PLAIN"),
          "STARTTLS (certificat vérifié) puis AUTHENTICATE PLAIN")
    check(client.get_implementation() == "Lyxal", "IMPLEMENTATION « Lyxal »")
    sieve = client.get_sieve_capabilities()
    for extension in ("fileinto", "imap4flags", "vacation", "variables", "envelope"):
        check(extension in sieve, f"extension « {extension} » annoncée")
    for refused in ("enotify", "envelope-dsn", "redirect-deliverby"):
        check(refused not in sieve, f"extension « {refused} » non annoncée")
    check(client.listscripts() == (None, []), "LISTSCRIPTS vide")
    check(client.havespace("Tri", len(SCRIPT)), "HAVESPACE")
    check(client.checkscript(SCRIPT), "CHECKSCRIPT d'un script valide")
    check(not client.checkscript(INVALID), "CHECKSCRIPT d'un script invalide refusé")
    check(client.errmsg.startswith(b"line "), "erreur de compilation rendue par sa ligne")
    check(client.putscript("Tri", SCRIPT), "PUTSCRIPT (littéral {n+})")
    check(client.putscript("Absence", VACATION), "PUTSCRIPT d'une réponse d'absence")
    check(not client.putscript("vacation", SCRIPT), "nom « vacation » réservé")
    check(client.setactive("Tri"), "SETACTIVE")
    check(client.listscripts() == ("Tri", ["Absence"]), "LISTSCRIPTS : actif et inactif")
    got = client.getscript("Tri")
    check(got is not None and got.replace("\r\n", "\n").rstrip("\n") == SCRIPT.rstrip("\n"),
          "GETSCRIPT rend le texte rangé")
    check(client.getscript("Absent") is None and client.errcode == b"NONEXISTENT",
          "GETSCRIPT d'un script absent : NONEXISTENT")
    check(client.renamescript("Tri", "Filtres"), "RENAMESCRIPT (commande de la version 1.0)")
    check(client.listscripts() == ("Filtres", ["Absence"]), "le script renommé reste actif")
    check(not client.renamescript("Absence", "filtres"), "RENAMESCRIPT vers un nom pris")
    check(client.errcode == b"ALREADYEXISTS", "nom pris : ALREADYEXISTS")
    check(not client.deletescript("Filtres"), "DELETESCRIPT du script actif refusé")
    check(client.errcode == b"ACTIVE", "script actif : ACTIVE")
    check(client.setactive("Absence"), "SETACTIVE d'un autre script")
    check(client.setactive(""), "SETACTIVE \"\" désactive")
    check(client.listscripts() == (None, ["Absence", "Filtres"]), "aucun script actif")
    check(client.deletescript("Filtres") and client.deletescript("Absence"), "DELETESCRIPT")
    check(client.listscripts() == (None, []), "LISTSCRIPTS vide à la fin")
    client.logout()

    # Mauvais mot de passe : refusé sans fermer la session
    other = Client(args.host, int(args.port), srvhostname=args.name)
    check(not other.connect(args.user, "faux-mot-de-passe", starttls=True, authmech="PLAIN"),
          "mot de passe faux refusé")
    print(f"sievelib : {'conforme' if not failures else f'{len(failures)} écart(s)'}")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())

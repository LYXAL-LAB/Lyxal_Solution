#!/usr/bin/env python3
"""Dialogue POP3 avec `poplib` de la bibliothèque standard de Python (client indépendant de
Lyxal ; plan du lot 9 du courrier, §9.3 ; sous-lot 9f), lancé par `scripts/conformance/pop3.sh`
contre l'essai `pop3test_server` de lyxal-groupware.

Mode `check` : trois sessions.

  A. TLS implicite (certificat vérifié par l'autorité d'essai, nom `mail.example.test`) : `CAPA`,
     `USER` / `PASS`, `STAT`, `LIST`, `UIDL`, `RETR` de chaque message comparé octet pour octet
     au message remis (`<dir>/<n>.eml`, bourrage des points retiré par `poplib`), `TOP n 0` et
     `TOP n 2`, `RETR` d'un numéro absent (`-ERR`), `DELE 1`, `STAT`, `RSET`, `STAT`, `NOOP`,
     `QUIT` (rien d'effacé après `RSET`) ;
  B. port en clair puis `STLS` : `CAPA` avant et après, `AUTH PLAIN` (réponse initiale), `UIDL`
     identique à celui de A, `DELE 1`, `QUIT` (message effacé) ;
  C. TLS implicite : `STAT` et `UIDL` sans le premier message ; ligne terminée par LF seul
     refusée (`-ERR`, `CRLF` exigé, décision 5 du sous-lot 9e).

Mode `empty` : la boîte est vide (après le passage de `fetchmail` sans `keep`).

Code de sortie 0 si tout est conforme ; chaque écart est écrit sur la sortie d'erreur.
"""

import argparse
import base64
import poplib
import socket
import ssl
import sys
from pathlib import Path

FAILURES = []


def check(condition, message):
    if not condition:
        FAILURES.append(message)
        print(f"ÉCART : {message}", file=sys.stderr)


class NamedContext(ssl.SSLContext):
    """Contexte TLS qui vérifie le certificat pour un nom fixe (connexion à une adresse IP)."""

    server_name = "mail.example.test"

    def wrap_socket(self, sock, *args, **kwargs):
        kwargs["server_hostname"] = self.server_name
        return super().wrap_socket(sock, *args, **kwargs)


def context(ca, name):
    ctx = NamedContext(ssl.PROTOCOL_TLS_CLIENT)
    ctx.load_verify_locations(ca)
    ctx.minimum_version = ssl.TLSVersion.TLSv1_2
    ctx.server_name = name
    return ctx


def expected(directory):
    return [path.read_bytes() for path in sorted(Path(directory).glob("*.eml"), key=lambda p: int(p.stem))]


def joined(lines):
    return b"".join(line + b"\r\n" for line in lines)


def session_a(args, messages):
    pop = poplib.POP3_SSL(args.host, args.tls, context=context(args.ca, args.name), timeout=60)
    check(pop.getwelcome().startswith(b"+OK"), f"bannière : {pop.getwelcome()!r}")
    capabilities = pop.capa()
    for name in ("USER", "UIDL", "TOP", "RESP-CODES", "AUTH-RESP-CODE", "PIPELINING", "UTF8"):
        check(name in capabilities, f"CAPA sans {name} : {sorted(capabilities)}")
    check("SASL" in capabilities and "PLAIN" in capabilities.get("SASL", []), f"CAPA SASL : {capabilities.get('SASL')}")
    check("STLS" not in capabilities, "STLS annoncé sous TLS implicite")
    check(pop.user(args.user).startswith(b"+OK"), "USER")
    check(pop.pass_(args.password).startswith(b"+OK"), "PASS")
    count, size = pop.stat()
    check(count == len(messages), f"STAT : {count} messages, {len(messages)} remis")
    check(size == sum(len(raw) for raw in messages), f"STAT : {size} octets, {sum(len(raw) for raw in messages)} remis")
    _, listing, _ = pop.list()
    sizes = [int(line.split()[1]) for line in listing]
    check(sizes == [len(raw) for raw in messages], f"LIST : {sizes}")
    _, uidl, _ = pop.uidl()
    uids = [line.split()[1] for line in uidl]
    check(len(set(uids)) == len(messages), f"UIDL non uniques : {uids}")
    for number, raw in enumerate(messages, start=1):
        status, lines, octets = pop.retr(number)
        check(status.startswith(b"+OK"), f"RETR {number} : {status!r}")
        check(joined(lines) == raw, f"RETR {number} : contenu différent du message remis ({len(joined(lines))} octets lus, {len(raw)} remis)")
        headers = raw.split(b"\r\n\r\n", 1)[0] + b"\r\n\r\n"
        _, top, _ = pop.top(number, 0)
        check(joined(top) == headers, f"TOP {number} 0 : en-têtes différents")
        _, top, _ = pop.top(number, 2)
        body = raw.split(b"\r\n\r\n", 1)[1].split(b"\r\n")
        check(joined(top) == headers + joined(body[:2]) if len(body) > 2 else True, f"TOP {number} 2 : différent")
    try:
        pop.retr(len(messages) + 1)
        check(False, "RETR d'un numéro absent accepté")
    except poplib.error_proto as error:
        check(str(error).startswith("b'-ERR"), f"RETR absent : {error}")
    check(pop.dele(1).startswith(b"+OK"), "DELE 1")
    check(pop.stat()[0] == len(messages) - 1, "STAT après DELE")
    try:
        pop.retr(1)
        check(False, "RETR d'un message marqué accepté")
    except poplib.error_proto:
        pass
    check(pop.rset().startswith(b"+OK"), "RSET")
    check(pop.stat()[0] == len(messages), "STAT après RSET")
    check(pop.noop().startswith(b"+OK"), "NOOP")
    check(pop.quit().startswith(b"+OK"), "QUIT")
    return uids


def session_b(args, messages, uids):
    pop = poplib.POP3(args.host, args.stls, timeout=60)
    capabilities = pop.capa()
    check("STLS" in capabilities, f"CAPA avant TLS sans STLS : {sorted(capabilities)}")
    check("USER" not in capabilities and "SASL" not in capabilities, "USER ou SASL annoncés avant TLS")
    try:
        pop.user(args.user)
        check(False, "USER accepté avant TLS")
    except poplib.error_proto as error:
        check("[SYS/PERM]" in str(error), f"USER avant TLS : {error}")
    check(pop.stls(context(args.ca, args.name)).startswith(b"+OK"), "STLS")
    capabilities = pop.capa()
    check("USER" in capabilities and "STLS" not in capabilities, f"CAPA après STLS : {sorted(capabilities)}")
    initial = base64.b64encode(b"\0" + args.user.encode() + b"\0" + args.password.encode()).decode()
    check(pop._shortcmd(f"AUTH PLAIN {initial}").startswith(b"+OK"), "AUTH PLAIN")
    _, uidl, _ = pop.uidl()
    check([line.split()[1] for line in uidl] == uids, "UIDL différent d'une session à l'autre")
    check(pop.dele(1).startswith(b"+OK"), "DELE 1")
    check(b"1 messages deleted" in pop.quit(), "QUIT sans effacement annoncé")


def session_c(args, messages, uids):
    pop = poplib.POP3_SSL(args.host, args.tls, context=context(args.ca, args.name), timeout=60)
    pop.user(args.user)
    pop.pass_(args.password)
    count, _ = pop.stat()
    check(count == len(messages) - 1, f"STAT après effacement : {count}")
    _, uidl, _ = pop.uidl()
    check([line.split()[1] for line in uidl] == uids[1:], "UIDL après effacement")
    # Ligne terminée par LF seul : refusée, CRLF exigé
    pop.sock.sendall(b"NOOP\n")
    pop.sock.sendall(b"NOOP\r\n")
    first = pop._getline()[0]
    check(first.startswith(b"-ERR"), f"ligne terminée par LF seul : {first!r}")
    pop.quit()


def empty(args):
    pop = poplib.POP3_SSL(args.host, args.tls, context=context(args.ca, args.name), timeout=60)
    pop.user(args.user)
    pop.pass_(args.password)
    count, size = pop.stat()
    check((count, size) == (0, 0), f"boîte non vide : {count} messages")
    pop.quit()


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("mode", choices=["check", "empty"])
    parser.add_argument("--host", required=True)
    parser.add_argument("--stls", type=int, required=True)
    parser.add_argument("--tls", type=int, required=True)
    parser.add_argument("--user", required=True)
    parser.add_argument("--password", required=True)
    parser.add_argument("--ca", required=True)
    parser.add_argument("--name", default="mail.example.test")
    parser.add_argument("--dir", required=True)
    args = parser.parse_args()
    socket.setdefaulttimeout(60)
    if args.mode == "check":
        messages = expected(args.dir)
        check(len(messages) > 0, "aucun message attendu")
        uids = session_a(args, messages)
        session_b(args, messages, uids)
        session_c(args, messages, uids)
    else:
        empty(args)
    print(f"poplib ({args.mode}) : {len(FAILURES)} écart(s)")
    return 1 if FAILURES else 0


if __name__ == "__main__":
    sys.exit(main())

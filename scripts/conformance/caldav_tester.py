"""Lance `caldav-server-tester` sur le serveur d'essai, dont le nom n'est dans aucun DNS.

Usage : caldav_tester.py <nom> <adresse> <arguments de caldav-server-tester…>
"""

import socket
import sys

name, address, *arguments = sys.argv[1:]
resolve = socket.getaddrinfo


def to_the_test_server(host, *rest, **named):
    return resolve(address if host == name else host, *rest, **named)


socket.getaddrinfo = to_the_test_server
sys.argv = ["caldav-server-tester", *arguments]

from caldav_server_tester.caldav_server_tester import check_server_compatibility  # noqa: E402

check_server_compatibility()

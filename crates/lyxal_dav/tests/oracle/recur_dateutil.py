# SPDX-License-Identifier: AGPL-3.0-only
"""Règles tirées au sort et dates qu'en donne `python-dateutil`, pour `tests/recur_oracle.rs`.

Hors CI (décision FA12). Environnement jetable :

    python3 -m venv /tmp/oracle && /tmp/oracle/bin/pip install python-dateutil
    /tmp/oracle/bin/python tests/oracle/recur_dateutil.py 100000 1 > /tmp/oracle/regles.txt
    LYXAL_RECUR_ORACLE=/tmp/oracle/regles.txt \
        cargo test -p lyxal_dav --release --test recur_oracle -- --ignored --nocapture

Une ligne par règle : début, règle, dates séparées par des virgules.
"""

import itertools
import random
import signal
import sys
from datetime import datetime, timedelta

from dateutil.rrule import rrulestr

DAYS = ["MO", "TU", "WE", "TH", "FR", "SA", "SU"]
FORMAT = "%Y%m%dT%H%M%S"
KEPT = 60


def some(draw, values, most=3):
    picked = draw.sample(values, draw.randint(1, min(most, len(values))))
    return ",".join(str(value) for value in picked)


def signed(draw, top):
    return [n for n in range(1, top + 1)] + [-n for n in range(1, top + 1)]


def rule(draw, start):
    freq = draw.choice(
        ["YEARLY"] * 4 + ["MONTHLY"] * 4 + ["WEEKLY"] * 3 + ["DAILY"] * 2
        + ["HOURLY", "MINUTELY", "SECONDLY"]
    )
    parts = [f"FREQ={freq}"]
    sub_daily = freq in ("HOURLY", "MINUTELY", "SECONDLY")

    def maybe(chance, name, values, most=3):
        if draw.random() < chance:
            parts.append(f"{name}={some(draw, values, most)}")

    if draw.random() < 0.4:
        parts.append(f"INTERVAL={draw.choice([2, 3, 4, 5, 7, 12, 18])}")
    maybe(0.3, "BYMONTH", range(1, 13), 4)
    if freq != "WEEKLY":
        maybe(0.3, "BYMONTHDAY", signed(draw, 31), 6)
    if freq == "YEARLY" or sub_daily:
        maybe(0.15, "BYYEARDAY", signed(draw, 366), 6)
    week = freq == "YEARLY" and draw.random() < 0.2
    if week:
        parts.append(f"BYWEEKNO={some(draw, signed(draw, 53), 4)}")
    if draw.random() < 0.4:
        ranks = {"YEARLY": 53, "MONTHLY": 5}.get(freq, 0)
        if week:
            ranks = 0
        # Jours avec et sans rang mêlés : rares, `dateutil` n'en rend jamais rien.
        mixed = draw.random() < 0.05
        ranked = ranks and draw.random() < 0.5
        days = []
        for day in draw.sample(DAYS, draw.randint(1, 4)):
            rank = draw.choice(signed(draw, ranks)) if ranked else 0
            if mixed and ranks:
                ranked = not ranked
            days.append((str(rank) if rank else "") + day)
        parts.append("BYDAY=" + ",".join(days))
    maybe(0.2, "BYHOUR", range(24))
    maybe(0.15, "BYMINUTE", range(60))
    maybe(0.1, "BYSECOND", range(60))
    if len(parts) > 1 and any(part.startswith("BY") for part in parts):
        maybe(0.2, "BYSETPOS", [1, 2, 3, 4, 10, -1, -2, -3], 2)
    maybe(0.3, "WKST", DAYS, 1)
    # Fin : `COUNT`, ou une date qui borne le calcul de l'oracle.
    if draw.random() < 0.4:
        parts.append(f"COUNT={draw.randint(1, 40)}")
    span = {"HOURLY": 400, "MINUTELY": 30, "SECONDLY": 2}.get(freq, 12_000)
    until = start + timedelta(days=draw.randint(0, span), seconds=draw.randint(0, 86_399))
    parts.append(f"UNTIL={until.strftime(FORMAT)}")
    head, tail = parts[0], parts[1:]
    draw.shuffle(tail)
    return ";".join([head] + tail)


def stop(*_):
    raise TimeoutError


def main():
    wanted, seed = int(sys.argv[1]), int(sys.argv[2])
    draw = random.Random(seed)
    signal.signal(signal.SIGALRM, stop)
    late = refused = 0
    for _ in range(wanted):
        start = datetime(1960, 1, 1) + timedelta(
            days=draw.randint(0, 25_000),
            seconds=draw.choice([0, 32_400, draw.randint(0, 86_399)]),
        )
        text = rule(draw, start)
        try:
            signal.setitimer(signal.ITIMER_REAL, 0.15)
            dates = list(itertools.islice(rrulestr(text, dtstart=start), KEPT))
        except TimeoutError:
            late += 1
            continue
        except (ValueError, IndexError):
            # `ValueError` : des heures jamais atteintes. `IndexError` : défaut de `dateutil` sur
            # un rang de jour qui sort de l'année (`-53MO`).
            refused += 1
            continue
        finally:
            signal.setitimer(signal.ITIMER_REAL, 0)
        written = ",".join(date.strftime(FORMAT) for date in dates)
        print(f"{start.strftime(FORMAT)} {text} {written}")
    print(f"{late} abandonnées après 0,15 s, {refused} refusées", file=sys.stderr)


main()

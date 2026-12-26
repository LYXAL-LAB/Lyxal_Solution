# SPDX-License-Identifier: AGPL-3.0-only
"""Second oracle : les mêmes règles, calculées jour par jour selon la seule RFC 5545.

Lent, sans aucune avance ni optimisation ; il départage le moteur et `python-dateutil`. Lit la sortie
de `recur_dateutil.py` et écrit le même format, pour les fréquences d'un jour ou plus :

    python3 tests/oracle/recur_direct.py < regles.txt > directes.txt
"""

import itertools
import sys
from datetime import date, datetime, timedelta

DAYS = ["MO", "TU", "WE", "TH", "FR", "SA", "SU"]
FORMAT = "%Y%m%dT%H%M%S"
KEPT = 60
LAST_YEAR = 2110


def week_of_year(day, first):
    """Rang de la semaine et nombre de semaines de son année : celle de son quatrième jour."""

    def opening(year):
        fourth = date(year, 1, 4)
        return fourth - timedelta((fourth.weekday() - first) % 7)

    monday = day - timedelta((day.weekday() - first) % 7)
    year = (monday + timedelta(3)).year
    total = (opening(year + 1) - opening(year)).days // 7
    return (monday - opening(year)).days // 7 + 1, total


def either(values, rank, total):
    """Rang compté depuis le début (1…) ou depuis la fin (-1…)."""
    return values is None or rank in values or rank - total - 1 in values


def month_start(months):
    return date(months // 12, months % 12 + 1, 1)


def dates(start, rule):
    freq, interval = rule["FREQ"], int(rule.get("INTERVAL", 1))
    first = DAYS.index(rule.get("WKST", "MO"))
    numbers = {
        name: [int(value) for value in values.split(",")]
        for name, values in rule.items()
        if name.startswith("BY") and name != "BYDAY"
    }
    days = None
    if "BYDAY" in rule:
        days = [(int(day[:-2] or 0), DAYS.index(day[-2:])) for day in rule["BYDAY"].split(",")]
    opening = start.date()
    # Ce que la règle ne dit pas vient du début.
    chosen = days or "BYMONTHDAY" in numbers or "BYYEARDAY" in numbers
    if freq == "WEEKLY" or "BYWEEKNO" in numbers:
        if not chosen:
            days = [(0, opening.weekday())]
    elif freq in ("MONTHLY", "YEARLY") and not chosen:
        numbers["BYMONTHDAY"] = [opening.day]
        if freq == "YEARLY":
            numbers.setdefault("BYMONTH", [opening.month])
    times = sorted(
        set(
            itertools.product(
                numbers.get("BYHOUR", [start.hour]),
                numbers.get("BYMINUTE", [start.minute]),
                numbers.get("BYSECOND", [start.second]),
            )
        )
    )

    def kept(day):
        months = day.year * 12 + day.month - 1
        in_month = (month_start(months + 1) - month_start(months)).days
        in_year = (date(day.year + 1, 1, 1) - date(day.year, 1, 1)).days
        rank = (day - date(day.year, 1, 1)).days + 1
        if day.month not in numbers.get("BYMONTH", [day.month]):
            return False
        if not either(numbers.get("BYMONTHDAY"), day.day, in_month):
            return False
        if not either(numbers.get("BYYEARDAY"), rank, in_year):
            return False
        if "BYWEEKNO" in numbers and not either(numbers["BYWEEKNO"], *week_of_year(day, first)):
            return False
        if days is None:
            return True
        if freq == "YEARLY" and "BYMONTH" not in numbers:
            ranks = (0, (rank - 1) // 7 + 1, -((in_year - rank) // 7 + 1))
        else:
            ranks = (0, (day.day - 1) // 7 + 1, -((in_month - day.day) // 7 + 1))
        return any(week == day.weekday() and number in ranks for number, week in days)

    for step in itertools.count(0, interval):
        if freq == "YEARLY":
            low, high = date(opening.year + step, 1, 1), date(opening.year + step + 1, 1, 1)
        elif freq == "MONTHLY":
            months = opening.year * 12 + opening.month - 1 + step
            low, high = month_start(months), month_start(months + 1)
        elif freq == "WEEKLY":
            low = opening - timedelta((opening.weekday() - first) % 7) + timedelta(7 * step)
            high = low + timedelta(7)
        else:
            low = opening + timedelta(step)
            high = low + timedelta(1)
        if low.year > LAST_YEAR:
            return
        found = [
            datetime(day.year, day.month, day.day, *time)
            for day in (low + timedelta(index) for index in range((high - low).days))
            if kept(day)
            for time in times
        ]
        if "BYSETPOS" in numbers:
            size = len(found)
            wanted = {p - 1 if p > 0 else size + p for p in numbers["BYSETPOS"]}
            found = [found[index] for index in sorted(wanted) if 0 <= index < size]
        yield from (moment for moment in found if moment >= start)


def main():
    for line in sys.stdin:
        written, text = line.split(" ")[:2]
        rule = dict(part.split("=") for part in text.split(";"))
        if rule["FREQ"] not in ("YEARLY", "MONTHLY", "WEEKLY", "DAILY"):
            continue
        start = datetime.strptime(written, FORMAT)
        until = datetime.strptime(rule["UNTIL"], FORMAT)
        most = min(KEPT, int(rule.get("COUNT", KEPT)))
        found = itertools.takewhile(lambda moment: moment <= until, dates(start, rule))
        kept = [moment.strftime(FORMAT) for moment in itertools.islice(found, most)]
        print(written, text, ",".join(kept))


main()

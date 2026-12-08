#!/usr/bin/env python3
"""Den Korpus für die Browser-Karte bereitstellen: crates/rzapp/public/data/.

Liest die laufende SurrealDB (db/ronzheimer.db, Container ronzheimer-surrealdb) über HTTP und
schreibt daraus SurrealQL-Dateien, die der Web-Worker beim Seitenaufruf lädt:

    schema.surql            das Schema aus ../schema.surql (nur SELECT-Rechte für Gäste)
    data/person.surql       307 Personen
    data/episode.surql      714 Folgen
    data/appeared_in.surql  588 Auftritte
    data/assessment.surql   614 Bewertungen (Runde 1 & 2)
    data/stance.surql       belegte Einzelpositionen (Runde 2)
    manifest.json           Ladereihenfolge, Größen, Inhaltsversion

    python3 web/export.py            # Datensatz schreiben
    python3 web/export.py --check    # Exit 1, wenn der Datensatz veraltet ist
"""
import hashlib
import json
import os
import shutil
import sys

WEB = os.path.dirname(os.path.abspath(__file__))
CORPUS = os.path.dirname(WEB)
OUT = os.path.join(WEB, "crates", "rzapp", "public", "data")
sys.path.insert(0, CORPUS)

import sdb  # noqa: E402

DATETIME_FIELDS = {("episode", "date"), ("person", "updated_at"), ("assessment", "created_at")}
LINK_FIELDS = {"person", "in", "out"}

TABLES = [
    ("person", "data/person.surql"),
    ("episode", "data/episode.surql"),
    ("appeared_in", "data/appeared_in.surql"),
    ("assessment", "data/assessment.surql"),
    ("stance", "data/stance.surql"),
]


def query(sql):
    return sdb.query(sql)[0]


def rid(value):
    """'person:ahmad_mansour' -> person:`ahmad_mansour` (sicher als Record-ID)."""
    table, key = value.split(":", 1)
    key = key.strip("`")
    return f"{table}:`{key}`"


def value_literal(table, key, value):
    if (table, key) in DATETIME_FIELDS and isinstance(value, str):
        return f"d{json.dumps(value, ensure_ascii=False)}"
    if key in LINK_FIELDS and isinstance(value, str):
        return rid(value)
    return json.dumps(value, ensure_ascii=False)


def rows_to_surql(table):
    rows = query(f"SELECT * FROM {table};")
    lines = []
    for row in sorted(rows, key=lambda r: r["id"]):
        parts = []
        for key in sorted(row):
            if key == "id" or row[key] is None:
                continue
            parts.append(f"{json.dumps(key, ensure_ascii=False)}: {value_literal(table, key, row[key])}")
        if "in" in row and "out" in row:
            # Relationen entstehen nur mit RELATE; CREATE ... CONTENT verweigert in/out.
            extra = [p for p in parts if not p.startswith(('"in":', '"out":'))]
            stmt = f"RELATE {rid(row['in'])}->{rid(row['id'])}->{rid(row['out'])}"
            if extra:
                stmt += f" CONTENT {{{', '.join(extra)}}}"
            lines.append(stmt + ";")
        else:
            lines.append(f"CREATE {rid(row['id'])} CONTENT {{{', '.join(parts)}}};")
    return "\n".join(lines) + ("\n" if lines else "")


def files():
    schema = open(os.path.join(CORPUS, "schema.surql"), encoding="utf-8").read()
    out = [("schema.surql", schema)]
    for table, relpath in TABLES:
        out.append((relpath, rows_to_surql(table)))
    return out


def manifest(entries):
    h = hashlib.sha256()
    files = []
    for rel, text in entries:
        data = text.encode("utf-8")
        h.update(rel.encode() + b"\0" + data)
        files.append({"path": rel, "bytes": len(data)})
    return {
        "format": 1,
        "version": h.hexdigest()[:16],
        "load": [f["path"] for f in files],
        "files": files,
        "attribution": (
            "Gäste und Einordnungen: Recherche zur Ronzheimer-Gästekarte (Runde 2), Stand 7. Dezember 2026. "
            "Folgen: offizieller RSS-Feed. Läuft mit SurrealDB (Business Source License 1.1)."
        ),
    }


def main():
    try:
        entries = files()
    except Exception as e:  # noqa: BLE001
        sys.exit(
            f"SurrealDB nicht erreichbar ({e}).\n"
            "Starte den Container: docker start ronzheimer-surrealdb\n"
            "oder prüfe ../.surreal-credentials."
        )
    m = manifest(entries)
    mpath = os.path.join(OUT, "manifest.json")
    if "--check" in sys.argv:
        try:
            cur = json.load(open(mpath, encoding="utf-8"))
        except FileNotFoundError:
            sys.exit("kein Datensatz ausgestellt")
        sys.exit(0 if cur.get("version") == m["version"] else "Datensatz ist veraltet")

    if os.path.isdir(OUT):
        shutil.rmtree(OUT)
    for rel, text in entries:
        dst = os.path.join(OUT, rel)
        os.makedirs(os.path.dirname(dst), exist_ok=True)
        with open(dst, "w", encoding="utf-8") as f:
            f.write(text)
    with open(mpath, "w", encoding="utf-8") as f:
        json.dump(m, f, indent=1, ensure_ascii=False)
        f.write("\n")

    counts = ", ".join(
        f"{rel.split('/')[-1][:-6]} {query(f'SELECT count() FROM {table} GROUP ALL;')[0]['count']}"
        for table, rel in TABLES
    )
    print(
        f"{len(entries)} Dateien, {sum(f['bytes'] for f in m['files']) // 1024} KiB, "
        f"Version {m['version']} -> {os.path.relpath(OUT)}\n{counts}"
    )


if __name__ == "__main__":
    main()

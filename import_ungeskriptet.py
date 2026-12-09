"""Importiert den {ungeskriptet}-Korpus (Folgen, Auftritte, neue Gäste, Assessments & Stances)
in dieselbe SurrealDB wie RONZHEIMER., damit das Notizbuch beide Podcasts gemeinsam abfragen kann.

Idempotent: Kann mehrfach ausgeführt werden.
"""
import hashlib
import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from import_r1_helpers import slug
from sdb import query

HERE = os.path.dirname(os.path.abspath(__file__))
UG = os.path.join(HERE, "ungeskriptet")

ALIASES = {
    "Joachim Nikolaus Steinhöfel": "Joachim Steinhöfel",
    "Norbert Klein": "Gopal Norbert Klein",
}
TOPICS = {
    "ukraine_russland", "usa_trump", "nato_bundeswehr", "israel_nahost", "china", "eu_integration",
    "migration", "innere_sicherheit", "buergerrechte", "sozialstaat", "steuern_finanzen",
    "wirtschaft_markt", "klima_energie", "gesellschaft_identitaet", "afd_brandmauer", "sonstiges",
}
AXES = ("lr", "ki", "la")
CONF = {"hoch", "mittel", "niedrig"}


def nn(d):
    return {k: v for k, v in d.items() if v is not None and v != ""}


def axis_ok(v):
    return v is None or (isinstance(v, (int, float)) and not isinstance(v, bool) and -2.0 <= float(v) <= 2.0)


def norm_axis(v):
    return None if v is None else round(float(v), 2)


def ep_id(guid):
    h = hashlib.sha256(guid.encode("utf-8")).hexdigest()[:24]
    return f"ug_{h}"


# 1. Ensure podcast field exists on episode and tag existing Ronzheimer episodes
query("""
DEFINE FIELD IF NOT EXISTS podcast ON episode TYPE string DEFAULT 'ronzheimer';
DEFINE INDEX IF NOT EXISTS episode_podcast ON episode FIELDS podcast;
UPDATE episode SET podcast = 'ronzheimer' WHERE podcast = NONE;
""")

# 2. Import 249 {ungeskriptet} episodes
eps = json.load(open(os.path.join(UG, "extracted_episodes.json"), encoding="utf-8"))
inp = json.load(open(os.path.join(UG, "guests_input.json"), encoding="utf-8"))
overlap_slugs = {g["slug"] for g in inp["guests"] if g["in_ronzheimer_r3"]}

stmts = []
for ep in eps:
    eid = ep_id(ep["guid"])
    erec = f"type::record('episode', {json.dumps(eid)})"
    data = nn({
        "guid": ep["guid"],
        "podcast": "ungeskriptet",
        "title": ep["title"],
        "url": ep.get("url"),
        "description": ep.get("description"),
    })
    # date needs d"..." datetime literal
    body = json.dumps(data, ensure_ascii=False)[:-1] + f', "date": d{json.dumps(ep["date"])}}}'
    stmts.append(f"UPSERT {erec} CONTENT {body};")

# 3. Import the 186 new {ungeskriptet} guests (12 overlap guests already exist from Ronzheimer R3)
rows = [json.loads(l) for l in open(os.path.join(UG, "research", "guests_all.jsonl"), encoding="utf-8") if l.strip()]
n_new, n_stances = 0, 0
for r in rows:
    pid = slug(r["name"])
    if pid in overlap_slugs:
        continue
    n_new += 1
    rec = f"type::record('person', {json.dumps(pid)})"
    for a in AXES:
        r[a] = norm_axis(r.get(a)) if axis_ok(r.get(a)) else None
    conf = r.get("confidence") if r.get("confidence") in CONF else None
    sources = [s for s in (r.get("sources") or []) if isinstance(s, str) and s.startswith("http")]
    nvals = sum(r.get(a) is not None for a in AXES)
    status = "eingeordnet" if nvals == 3 else ("teilweise" if nvals else "n.e.")
    person = nn({
        "name": r["name"], "identity": r.get("identity"), "identity_uncertain": bool(r.get("identity_uncertain")),
        "affiliation": r.get("affiliation"), "status": status, "confidence": conf,
        "current_round": "web_r3", "researched": bool(sources),
        **{a: r.get(a) for a in AXES},
    })
    assess = nn({
        "round": "web_r3", "status": status, "confidence": conf, "identity": r.get("identity"),
        "identity_uncertain": bool(r.get("identity_uncertain")), "affiliation": r.get("affiliation"),
        "evidence": r.get("evidence"), "note": r.get("note") or "", "sources": sources,
        **{a: r.get(a) for a in AXES},
    })
    unset = ", ".join(f"{a} = NONE" for a in AXES if r.get(a) is None)
    stmts.append(f"UPSERT {rec} MERGE {json.dumps(person, ensure_ascii=False)};")
    if unset:
        stmts.append(f"UPDATE {rec} SET {unset};")
    stmts.append(f"DELETE assessment WHERE person = {rec} AND round = 'web_r3';")
    stmts.append(f"CREATE assessment CONTENT {json.dumps(assess, ensure_ascii=False)[:-1]}, person: {rec}}};")
    stmts.append(f"DELETE stance WHERE person = {rec} AND round = 'web_r3';")
    for s in r.get("stances") or []:
        if not isinstance(s, dict) or not s.get("position"):
            continue
        topic = s.get("topic") if s.get("topic") in TOPICS else "sonstiges"
        axis = s.get("axis") if s.get("axis") in AXES else None
        val = norm_axis(s.get("value")) if axis and axis_ok(s.get("value")) else None
        st = nn({
            "round": "web_r3", "topic": topic, "axis": axis, "value": val,
            "position": s.get("position"), "quote": s.get("quote"),
            "date": str(s["date"]) if s.get("date") else None,
            "source": s.get("source") if isinstance(s.get("source"), str) else None,
        })
        stmts.append(f"CREATE stance CONTENT {json.dumps(st, ensure_ascii=False)[:-1]}, person: {rec}}};")
        n_stances += 1

# 4. Import appeared_in edges for all 249 {ungeskriptet} episodes
n_edges = 0
for ep in eps:
    eid = ep_id(ep["guid"])
    erec = f"episode:`{eid}`"
    seen = set()
    for g in ep["guests"]:
        nm = re.sub(r"^(Prof\.\s*Dr\.\s*|Dr\.\s*|Prof\.\s*)", "", g["name"].strip()).strip()
        nm = ALIASES.get(nm, nm)
        if not nm or nm.lower() in ("ben berndt", "benjamin berndt", "ben"):
            continue
        pid = slug(nm)
        if pid in seen:
            continue
        seen.add(pid)
        prec = f"person:`{pid}`"
        stmts.append(f"DELETE appeared_in WHERE in = {prec} AND out = {erec};")
        stmts.append(f"RELATE {prec}->appeared_in->{erec};")
        n_edges += 1

for k in range(0, len(stmts), 150):
    query("\n".join(stmts[k : k + 150]))

print(f"Importiert: {len(eps)} Folgen, {n_new} neue Gäste, {n_stances} Stances, {n_edges} Auftritte.")
print(query("""RETURN {
  personen: count(SELECT id FROM person),
  folgen: (SELECT podcast, count() AS n FROM episode GROUP BY podcast),
  auftritte: count(SELECT id FROM appeared_in),
  assessments: count(SELECT id FROM assessment),
  stances: count(SELECT id FROM stance)
};"""))

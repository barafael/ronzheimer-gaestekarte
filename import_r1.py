"""Importiert Folgen, Gäste, Auftritte und die Recherche-Runde 1 in SurrealDB."""
import json, os, re, sys, unicodedata, html, xml.etree.ElementTree as ET
from email.utils import parsedate_to_datetime
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from sdb import query

HERE = os.path.dirname(os.path.abspath(__file__))

# --- Gast-Erkennung (wie in build.py) ---
src = open(os.path.join(HERE, 'build.py')).read()
ns = {}
exec(src.split('years={')[0].replace("r=ET.parse(sys.argv[1]).getroot()", "r=None"), ns)
extra, norm, HOST = ns['extra'], ns['norm'], ns['HOST']


def guests_of(title):
    g = []
    m = re.search(r'[.?!:]\s*[Mm]it ([^.?!]+?)\s*$', title)
    if m:
        g = norm(m.group(1))
    for k, v in extra.items():
        if title.startswith(k):
            g = v
    return [x for x in g if x not in HOST]


def slug(name):
    s = re.sub(r'\s*\(.*\)', '', name)
    for a, b in (('ä', 'ae'), ('ö', 'oe'), ('ü', 'ue'), ('Ä', 'Ae'), ('Ö', 'Oe'), ('Ü', 'Ue'), ('ß', 'ss')):
        s = s.replace(a, b)
    s = unicodedata.normalize('NFKD', s).encode('ascii', 'ignore').decode()
    return re.sub(r'[^a-z0-9]+', '_', s.lower()).strip('_')


def clean_name(n):
    return re.sub(r'\s*\(Wiederholung.*\)', '', n)


C = '{http://purl.org/rss/1.0/modules/content/}encoded'
root = ET.parse(os.path.join(HERE, 'feed', 'feed.xml')).getroot()
episodes, appearances = [], []
for it in root.findall('./channel/item'):
    d = parsedate_to_datetime(it.findtext('pubDate'))
    if d.year < 2025:
        continue
    t = it.findtext('title').strip()
    guid = (it.findtext('guid') or it.findtext('link') or t).strip()
    eid = 'e_' + re.sub(r'[^A-Za-z0-9]+', '_', guid)[-60:]
    desc = re.sub(r'\s+', ' ', html.unescape(re.sub('<[^>]+>', ' ', it.findtext(C) or it.findtext('description') or ''))).strip()
    episodes.append({'id': eid, 'guid': guid, 'date': d.isoformat(), 'title': t, 'url': it.findtext('link'), 'description': desc[:4000]})
    for g in guests_of(t):
        appearances.append((slug(clean_name(g)), eid))

# --- Recherche-Runde 1 ---
r1 = []
for i in range(1, 11):
    for line in open(os.path.join(HERE, 'research', f'batch_{i:02d}.jsonl')):
        if line.strip():
            r1.append(json.loads(line))


def status_of(g):
    n = sum(g.get(k) is not None for k in ('lr', 'ki', 'la', 'ap'))
    return 'eingeordnet' if n == 4 else ('teilweise' if n else 'n.e.')


def nn(d):
    return {k: v for k, v in d.items() if v is not None}


def opt(v):
    return v if v not in ('', None) else None


stmts = []
for e in episodes:
    stmts.append(f"UPSERT type::record('episode', {json.dumps(e['id'])}) CONTENT {{guid: {json.dumps(e['guid'])}, date: <datetime>{json.dumps(e['date'])}, title: {json.dumps(e['title'], ensure_ascii=False)}, url: {json.dumps(e['url'])}, description: {json.dumps(e['description'], ensure_ascii=False)}}};")

persons = {}
for g in r1:
    name = clean_name(g['name'])
    pid = slug(name)
    if pid in persons:
        print('Doppelter Slug:', pid, file=sys.stderr)
    persons[pid] = g
    p = {
        'name': name, 'identity': opt(g.get('identity')), 'identity_uncertain': bool(g.get('identity_uncertain')),
        'affiliation': opt(g.get('affiliation')), 'lr': g.get('lr'), 'ki': g.get('ki'), 'la': g.get('la'), 'ap': None,
        'confidence': opt(g.get('confidence')), 'current_round': 'web_r1', 'researched': bool(g.get('sources')),
    }
    # Runde 1 hatte noch drei Achsen: Status bezieht sich auf die vier Achsen von jetzt an
    p['status'] = status_of(p)
    stmts.append(f"UPSERT type::record('person', {json.dumps(pid)}) CONTENT {json.dumps(nn(p), ensure_ascii=False)};")
    a = {k: p[k] for k in ('lr', 'ki', 'la', 'ap', 'confidence', 'identity', 'identity_uncertain', 'affiliation')}
    a.update({'round': 'web_r1', 'status': g.get('status') or p['status'], 'evidence': opt(g.get('evidence')),
              'note': opt(g.get('note')), 'sources': g.get('sources') or []})
    rec = f"type::record('person', {json.dumps(pid)})"
    stmts.append(f"DELETE assessment WHERE person = {rec} AND round = 'web_r1';")
    stmts.append(f"CREATE assessment CONTENT {json.dumps(nn(a), ensure_ascii=False)[:-1]}, person: {rec}}};")

missing = sorted({p for p, _ in appearances} - set(persons))
if missing:
    print('Gäste ohne Recherche-Datensatz:', missing, file=sys.stderr)
for pid, eid in appearances:
    if pid in persons:
        stmts.append(f"IF (SELECT * FROM appeared_in WHERE in = person:⟨{pid}⟩ AND out = episode:⟨{eid}⟩) = [] {{ RELATE person:⟨{pid}⟩->appeared_in->episode:⟨{eid}⟩; }};")

for k in range(0, len(stmts), 200):
    query('\n'.join(stmts[k:k + 200]))
print(query("""
  RETURN {
    episoden: count(SELECT id FROM episode),
    personen: count(SELECT id FROM person),
    auftritte: count(SELECT id FROM appeared_in),
    assessments: count(SELECT id FROM assessment)
  };"""))

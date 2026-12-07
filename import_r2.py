"""Importiert die Ergebnisse von Recherche-Runde 2 (research/r2/batch_XX_r2.jsonl) in SurrealDB.

Kann mehrfach laufen (idempotent): Runde-2-Assessments und -Stances einer Person werden ersetzt.
Fehlende Batches werden übersprungen und gemeldet.
"""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from sdb import query
from import_r1_helpers import slug, clean_name

HERE = os.path.dirname(os.path.abspath(__file__))
R = os.path.join(HERE, 'research')
TOPICS = {'ukraine_russland', 'usa_trump', 'nato_bundeswehr', 'israel_nahost', 'china', 'eu_integration', 'migration',
          'innere_sicherheit', 'buergerrechte', 'sozialstaat', 'steuern_finanzen', 'wirtschaft_markt', 'klima_energie',
          'gesellschaft_identitaet', 'afd_brandmauer', 'sonstiges'}
# Außen- und Sicherheitspolitik ist keine eigene Achse, sondern fließt als Faktor in diese
# drei Achsen ein. Stances zu Außenpolitik bleiben ohne Achsenwert, wenn sie sich nicht zuordnen lassen.
AXES = ('lr', 'ki', 'la')
CONF = {'hoch', 'mittel', 'niedrig'}


def nn(d):
    return {k: v for k, v in d.items() if v is not None and v != ''}


def axis_ok(v):
    return v is None or (isinstance(v, int) and not isinstance(v, bool) and -2 <= v <= 2)


problems, done, stmts = [], [], []
n_stances = 0
for i in range(1, 11):
    path = os.path.join(R, 'r2', f'batch_{i:02d}_r2.jsonl')
    if not os.path.exists(path):
        problems.append(f'batch {i:02d}: noch nicht da'); continue
    expected = [json.loads(l)['name'] for l in open(os.path.join(R, f'batch_{i:02d}.jsonl')) if l.strip()]
    rows = []
    for n, line in enumerate(open(path), 1):
        if line.strip():
            try:
                rows.append(json.loads(line))
            except Exception as e:
                problems.append(f'batch {i:02d} Zeile {n}: ungültiges JSON ({e})')
    got = [r.get('name') for r in rows]
    for x in expected:
        if x not in got:
            problems.append(f'batch {i:02d}: fehlt {x}')
    for r in rows:
        name = clean_name(r['name'])
        pid = slug(name)
        rec = f"type::record('person', {json.dumps(pid)})"
        for a in AXES:
            if not axis_ok(r.get(a)):
                problems.append(f'{name}: {a}={r.get(a)!r} ungültig, verworfen'); r[a] = None
        if r.get('confidence') not in CONF:
            r['confidence'] = None
        sources = [s for s in (r.get('sources') or []) if isinstance(s, str) and s.startswith('http')]
        if any(r.get(a) is not None for a in AXES) and not sources:
            problems.append(f'{name}: Achsenwerte ohne Quelle')
        nvals = sum(r.get(a) is not None for a in AXES)
        status = 'eingeordnet' if nvals == len(AXES) else ('teilweise' if nvals else 'n.e.')
        note = r.get('note') or ''
        if r.get('verified'):
            note = (note + ' | Geprüft: ' + '; '.join(map(str, r['verified']))).strip(' |')
        person = nn({
            'name': name, 'identity': r.get('identity'), 'identity_uncertain': bool(r.get('identity_uncertain')),
            'affiliation': r.get('affiliation'), 'status': status, 'confidence': r.get('confidence'),
            'current_round': 'web_r2', 'researched': bool(sources),
            **{a: r.get(a) for a in AXES}})
        assess = nn({
            'round': 'web_r2', 'status': status, 'confidence': r.get('confidence'), 'identity': r.get('identity'),
            'identity_uncertain': bool(r.get('identity_uncertain')), 'affiliation': r.get('affiliation'),
            'evidence': r.get('evidence'), 'note': note, 'sources': sources,
            **{a: r.get(a) for a in AXES}})
        # Achsen, die jetzt NONE sind, müssen am Personen-Datensatz explizit entfernt werden
        unset = ', '.join(f'{a} = NONE' for a in AXES if r.get(a) is None)
        stmts.append(f"UPSERT {rec} MERGE {json.dumps(person, ensure_ascii=False)};")
        if unset:
            stmts.append(f"UPDATE {rec} SET {unset};")
        stmts.append(f"DELETE assessment WHERE person = {rec} AND round = 'web_r2';")
        stmts.append(f"CREATE assessment CONTENT {json.dumps(assess, ensure_ascii=False)[:-1]}, person: {rec}}};")
        stmts.append(f"DELETE stance WHERE person = {rec} AND round = 'web_r2';")
        for s in r.get('stances') or []:
            if not isinstance(s, dict) or not s.get('position'):
                continue
            topic = s.get('topic') if s.get('topic') in TOPICS else 'sonstiges'
            axis = s.get('axis') if s.get('axis') in AXES else None
            val = s.get('value') if axis and axis_ok(s.get('value')) else None
            st = nn({'round': 'web_r2', 'topic': topic, 'axis': axis, 'value': val, 'position': s.get('position'),
                     'quote': s.get('quote'), 'date': str(s['date']) if s.get('date') else None,
                     'source': s.get('source') if isinstance(s.get('source'), str) else None})
            stmts.append(f"CREATE stance CONTENT {json.dumps(st, ensure_ascii=False)[:-1]}, person: {rec}}};")
            n_stances += 1
    done.append(i)

for k in range(0, len(stmts), 150):
    query('\n'.join(stmts[k:k + 150]))

print('Importiert: Batches', done, '| Stances:', n_stances)
print(query("""RETURN {
  status: (SELECT status, count() AS n FROM person GROUP BY status),
  runde: (SELECT current_round, count() AS n FROM person GROUP BY current_round),
  mit_achsen: count(SELECT id FROM person WHERE lr != NONE OR ki != NONE OR la != NONE),
  stances: count(SELECT id FROM stance)
};"""))
print('Probleme:', problems or 'keine')

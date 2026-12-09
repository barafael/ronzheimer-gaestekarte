import json, glob, re, sys, collections, os
base = os.path.dirname(os.path.abspath(__file__))
R = os.path.join(base, '..', '..', 'research')
rows, problems = [], []
for i in range(1, 11):
    inp = [l.split(' :: ')[0] for l in open(f'{R}/batch_{i:02d}_input.txt') if ' :: ' in l]
    path = f'{R}/batch_{i:02d}.jsonl'
    if not os.path.exists(path):
        problems.append(f'batch {i:02d}: Datei fehlt'); continue
    got = []
    for n, line in enumerate(open(path), 1):
        if not line.strip(): continue
        try: got.append(json.loads(line))
        except Exception as e: problems.append(f'batch {i:02d} Zeile {n}: {e}')
    names = [g.get('name') for g in got]
    for x in inp:
        if x not in names: problems.append(f'batch {i:02d}: fehlt {x}')
    for g in got:
        for k in ('lr', 'ki', 'la'):
            v = g.get(k)
            if v is not None and v not in (-2, -1, 0, 1, 2): problems.append(f"{g.get('name')}: {k}={v}")
        if any(g.get(k) is not None for k in ('lr', 'ki', 'la')) and not g.get('sources'):
            problems.append(f"{g.get('name')}: Werte ohne Quellen")
        g['_batch'] = i
        nv=sum(g.get(k) is not None for k in ('lr','ki','la'))
        g['status']='eingeordnet' if nv==3 else ('teilweise' if nv else 'n.e.')
        g['_unrecherchiert']=not g.get('sources')
    rows += got

def sk(n):
    n = re.sub(r'\s*\(.*\)', '', n).replace('„Monchi“ ', '')
    w = n.split()
    for p in ('zu', 'von', 'van', 'di', 'der'):
        if p in w[:-1]: return ' '.join(w[w.index(p) + 1:]).lower()
    return w[-1].lower()

def f(v): return '?' if v is None else (f'+{v}' if v > 0 else str(v))
def cell(s): return (s or '').replace('|', '/').replace('\n', ' ')

rows.sort(key=lambda g: sk(g['name']))
cnt = collections.Counter(g.get('status') for g in rows)
out = [
 '# RONZHEIMER.-Gäste 2025/2026 – politische Einordnung (Web-Recherche)', '',
 'Stand: 6. Dezember 2026. Gästeliste: offizieller RSS-Feed https://ronzheimer.podigee.io/feed/mp3.',
 'Recherche: 10 Recherche-Agenten mit Websuche, einheitliche Kriterien (siehe research/INSTRUCTIONS.md). Werte sind Einschätzungen auf Basis der angegebenen Quellen.', '',
 'Achsen je −2 … +2: **L–R** links–rechts · **K–I** kollektivistisch–individualistisch (Wirtschaft/Soziales) · **L–A** liberal–autoritär (Gesellschaft; +1 = ordnungsorientiert, nicht demokratiefeindlich). „?“ = nicht belegbar. Außen-/Verteidigungspolitik zählt nicht.', '',
 f"Status: {cnt.get('eingeordnet',0)} eingeordnet · {cnt.get('teilweise',0)} teilweise · {cnt.get('n.e.',0)} nicht einordenbar (n. e.)", '',
 '## Eingeordnet / teilweise eingeordnet', '',
 '| Name | Wer | Zugehörigkeit | L–R | K–I | L–A | Konf. | Belege | Quellen |', '|---|---|---|---|---|---|---|---|---|']
for g in rows:
    if g.get('status') == 'n.e.': continue
    src = ' '.join(f'[{j+1}]({u})' for j, u in enumerate(g.get('sources') or []))
    flag = (' ⚠︎ Identität unsicher' if g.get('identity_uncertain') else '') + (' ⚠︎ nicht recherchiert' if g.get('_unrecherchiert') else '')
    out.append(f"| {g['name']}{flag} | {cell(g.get('identity'))} | {cell(g.get('affiliation'))} | {f(g.get('lr'))} | {f(g.get('ki'))} | {f(g.get('la'))} | {g.get('confidence') or '–'} | {cell(g.get('evidence'))}{(' — ' + cell(g.get('note'))) if g.get('note') else ''} | {src} |")
out += ['', '## Nicht einordenbar (keine öffentliche politische Positionierung gefunden)', '', '| Name | Wer | Hinweis | Quellen |', '|---|---|---|---|']
for g in rows:
    if g.get('status') != 'n.e.': continue
    src = ' '.join(f'[{j+1}]({u})' for j, u in enumerate(g.get('sources') or []))
    flag = (' ⚠︎ Identität unsicher' if g.get('identity_uncertain') else '') + (' ⚠︎ nicht recherchiert' if g.get('_unrecherchiert') else '')
    out.append(f"| {g['name']}{flag} | {cell(g.get('identity'))} | {cell(g.get('note') or g.get('evidence'))} | {src} |")
open(os.path.join(base, 'ronzheimer_gaeste_einordnung_recherchiert.md'), 'w').write('\n'.join(out) + '\n')
json.dump(rows, open(os.path.join(base, 'ronzheimer_gaeste_einordnung_recherchiert.json'), 'w'), ensure_ascii=False, indent=1)
print(len(rows), dict(cnt)); print('ohne Quellen:', [g['name'] for g in rows if g['_unrecherchiert']]); print('Identität unsicher:', [g['name'] for g in rows if g.get('identity_uncertain')])
print('Probleme:', problems or 'keine')

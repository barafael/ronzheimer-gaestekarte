"""Kleiner SurrealDB-HTTP-Client (nur Standardbibliothek).

Nutzung:
  python3 -I sdb.py 'SELECT count() FROM person GROUP ALL;'
  python3 -I sdb.py -f schema.surql
Als Modul: from sdb import query
"""
import base64, json, os, sys, urllib.request

HERE = os.path.dirname(os.path.abspath(__file__))


def _cfg():
    cfg = {}
    for line in open(os.path.join(HERE, '.surreal-credentials')):
        if '=' in line:
            k, v = line.strip().split('=', 1)
            cfg[k] = v
    return cfg


def query(sql, vars=None):
    c = _cfg()
    url = c['SURREAL_URL'] + '/sql'
    if vars:
        # Variablen als URL-Parameter werden nicht für komplexe Werte genutzt;
        # stattdessen LET-Statements voranstellen.
        sql = ''.join(f'LET ${k} = {json.dumps(v, ensure_ascii=False)};\n' for k, v in vars.items()) + sql
    req = urllib.request.Request(url, data=sql.encode('utf-8'), method='POST')
    auth = base64.b64encode(f"{c['SURREAL_USER']}:{c['SURREAL_PASS']}".encode()).decode()
    req.add_header('Authorization', 'Basic ' + auth)
    req.add_header('Accept', 'application/json')
    req.add_header('Surreal-NS', c['SURREAL_NS'])
    req.add_header('Surreal-DB', c['SURREAL_DB'])
    try:
        with urllib.request.urlopen(req, timeout=120) as r:
            res = json.loads(r.read())
    except urllib.error.HTTPError as e:
        raise RuntimeError(f'HTTP {e.code}: {e.read().decode(errors="replace")}') from None
    errs = [x for x in res if x.get('status') != 'OK']
    if errs:
        raise RuntimeError(json.dumps(errs, ensure_ascii=False, indent=1))
    return [x.get('result') for x in res]


if __name__ == '__main__':
    if sys.argv[1] == '-f':
        sql = open(sys.argv[2]).read()
    else:
        sql = sys.argv[1]
    print(json.dumps(query(sql), ensure_ascii=False, indent=1))

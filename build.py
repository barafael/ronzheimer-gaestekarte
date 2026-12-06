import sys, re, collections, xml.etree.ElementTree as ET
from email.utils import parsedate_to_datetime
r=ET.parse(sys.argv[1]).getroot()
extra={ # title-prefix -> guests (from title / official description)
 'WAHLSPEZIAL: Düzen Tekkal':['Düzen Tekkal'],
 'Trump stellt sich plötzlich gegen Netanjahu. Gaza-Folge 1':['Daniel Gerlach'],
 'Geht Israels Hamas-Krieg ewig weiter? Gaza-Folge 2':['Philipp Peyman Engel'],
 'Bonus-Folge: Was ist Ihr Kriegs-Ziel':["Gideon Sa'ar"],
 'Paul trifft Tucker Carlson':['Tucker Carlson'],
 'STREIT: Sozialstaat am Ende':['Ulf Poschardt','Wolfgang Schmidt'],
 'STREIT: Würdest Du für Deutschland kämpfen':['David Matei','Ole Nymoen'],
 'STREIT: War die Ukraine-Strategie falsch':['Johannes Varwick','Marie-Agnes Strack-Zimmermann'],
 'STREIT: Trumps Militärschlag':['Jürgen Trittin','Jochen Bittner'],
 'STREIT: Ist Trump wirklich so gefährlich':['Rudi Bachmann','Armin Petschner-Multari'],
 'Wie konnte es mit Deutschland soweit kommen? Jan':['Jan „Monchi“ Gorkow'],
 'STREIT: Was, wenn die AfD regiert':['Jan Fleischhauer','Johannes Hillje'],
 'STREIT: War die Brandmauer':['Andreas Rödder','Justus Bender'],
 'STREIT: Braucht Deutschland die AfD-Wende':['Andreas Rödder','Justus Bender'],
 'Zum Tod von F.J. Wagner':['Franz Josef Wagner (Wiederholung von 2023)'],
}
alias={'KT Guttenberg':'Karl-Theodor zu Guttenberg','Bela Anda':'Béla Anda','Ex-BND-Chef Gerhard Schindler':'Gerhard Schindler',
 'Kanzleramtschef Wolfgang Schmidt':'Wolfgang Schmidt','Polens Präsident Karol Nawrocki':'Karol Nawrocki','General Christoph Huber':'Christoph Huber'}
HOST={'Paul Ronzheimer','Filipp Piatov'}
def norm(s):
    s=re.sub(r'\s*\((?:\d/\d\)?|[^)]*)\)?\s*$','',s).strip()  # (1/2), (WSJ), (dm-Chef)
    s=re.sub(r'\s*\((?:\d/\d)\)','',s).strip()
    parts=re.split(r'\s*(?:,| & | und )\s*',s)
    return [alias.get(p.strip(),p.strip()) for p in parts if p.strip()]
years={2025:collections.Counter(),2026:collections.Counter()}
rows=[]
for i in reversed(r.findall("./channel/item")):
    d=parsedate_to_datetime(i.findtext("pubDate"))
    if d.year not in years: continue
    t=i.findtext("title").strip()
    g=[]
    m=re.search(r'[.?!:]\s*[Mm]it ([^.?!]+?)\s*$',t)
    if m: g=norm(m.group(1))
    for k,v in extra.items():
        if t.startswith(k): g=v
    g=[x for x in g if x not in HOST]
    for x in g: years[d.year][x]+=1
    rows.append((d.date().isoformat(),t,', '.join(g) if g else '– (Paul Ronzheimer solo / mit Filipp Piatov)'))
with open('ronzheimer_folgen_2025_2026.md','w') as f:
    f.write('# RONZHEIMER. – alle Folgen 2025/2026 (Quelle: offizieller RSS-Feed https://ronzheimer.podigee.io/feed/mp3)\n\n| Datum | Titel | Gast/Gäste |\n|---|---|---|\n')
    for a,b,c in rows: f.write(f'| {a} | {b.replace("|","/")} | {c} |\n')
def sk(n):
    ov={'Hans von der Burchard':'burchard','Julius van de Laar':'laar','Martin Schulze Wessel':'schulze','Cathryn Clüver Ashbrook':'clüver','Sarah Cohen Fantl':'cohen','Giovanni di Lorenzo':'lorenzo','Arndt Freytag von Loringhoven':'freytag','Alexander Graf Lambsdorff':'lambsdorff','Philipp Peyman Engel':'engel','Gregor Peter Schmitz':'schmitz','Jan Philipp Burgard':'burgard'}
    if n in ov: return ov[n]
    import unicodedata
    n2=re.sub(r'\s*\(.*\)','',n); w=n2.replace('„Monchi“ ','').split()
    for p in ('zu','von','van','de','di','vom'):
        if p in w[:-1]: return unicodedata.normalize('NFD',' '.join(w[w.index(p)+1:]).lower())
    return unicodedata.normalize('NFD',w[-1].lower())
for y,c in years.items():
    print(f'### {y}: {len(c)} Gäste, {sum(1 for r in rows if r[0].startswith(str(y)))} Folgen')
    print(', '.join(f'{n}' + (f' ({k}×)' if k>1 else '') for n,k in sorted(c.items(), key=lambda x:sk(x[0]))))
    print()

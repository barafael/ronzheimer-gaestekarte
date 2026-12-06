import sys, re, html, collections, xml.etree.ElementTree as ET
from email.utils import parsedate_to_datetime
exec(open('build.py').read().split('years={')[0].split('r=ET.parse')[0])  # imports only
src=open('build.py').read()
ns={}
exec(src.split("years={")[0].replace("r=ET.parse(sys.argv[1]).getroot()","r=ET.parse('feed/feed.xml').getroot()"), ns)
r=ns['r']; extra=ns['extra']; norm=ns['norm']; HOST=ns['HOST']
C='{http://purl.org/rss/1.0/modules/content/}encoded'
roles=collections.OrderedDict()
for i in reversed(r.findall("./channel/item")):
    d=parsedate_to_datetime(i.findtext("pubDate"))
    if d.year<2025: continue
    t=i.findtext("title").strip(); g=[]
    m=re.search(r'[.?!:]\s*[Mm]it ([^.?!]+?)\s*$',t)
    if m: g=norm(m.group(1))
    for k,v in extra.items():
        if t.startswith(k): g=v
    g=[x for x in g if x not in HOST]
    desc=re.sub(r'\s+',' ',html.unescape(re.sub('<[^>]+>',' ',i.findtext(C) or i.findtext('description') or '')))
    for x in g:
        last=re.sub(r'\s*\(.*','',x).split()[-1]
        sn=[s for s in re.split(r'(?<=[.!?])\s+',desc) if last in s]
        roles.setdefault(x,[]).append(sn[0][:220] if sn else '')
for x,v in roles.items():
    best=max(v,key=len)
    print(f'{x} :: {best}')

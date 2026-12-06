import sys, re, html, xml.etree.ElementTree as ET
from email.utils import parsedate_to_datetime
r=ET.parse(sys.argv[1]).getroot()
items=r.findall("./channel/item")
withg=nog=0
for i in reversed(items):
    d=parsedate_to_datetime(i.findtext("pubDate"))
    if d.year<2025: continue
    t=i.findtext("title").strip()
    m=re.search(r'\b[Mm]it ([^.?!]+?)\s*$', t)
    if m and re.search(r'[.?!:]\s*[Mm]it ', t):
        withg+=1
        print(d.date(),"|G|",m.group(1),"|",t)
    else:
        nog+=1
        desc=html.unescape(re.sub('<[^>]+>',' ',i.findtext("description") or ""))
        desc=re.sub(r'\s+',' ',desc)[:300]
        print(d.date(),"|N|",t,"||",desc)
print(withg,nog,file=sys.stderr)

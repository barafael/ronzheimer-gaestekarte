import sys, re, html, xml.etree.ElementTree as ET
from email.utils import parsedate_to_datetime
r=ET.parse(sys.argv[1]).getroot()
for i in reversed(r.findall("./channel/item")):
    d=parsedate_to_datetime(i.findtext("pubDate"))
    if d.year<2025: continue
    t=i.findtext("title").strip()
    if re.search(r'[.?!:]\s*[Mm]it ', t): continue
    desc=html.unescape(re.sub('<[^>]+>',' ',i.findtext("description") or ""))
    desc=re.sub(r'\s+',' ',desc)
    sents=re.split(r'(?<=[.!?])\s+',desc)
    hits=[s for s in sents if re.search(r'(spricht|sprechen|diskutier|analysier|Gast|Gäst|gemeinsam mit|mit (dem|der|den) |Interview|zugeschaltet|Experte|Expertin|Kollege|Kollegin|Reporter|Korrespondent|Chefredakteur)',s) and not re.search(r'(Werbepartner|Datenschutz|Abonn|Instagram|podigee|Feedback|Mail|E-Mail)',s,re.I)]
    print(d.date(),"|",t,"||"," ## ".join(hits)[:400])

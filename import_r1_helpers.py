"""Gemeinsame Hilfsfunktionen für die Importskripte (gleiche Logik wie in import_r1.py)."""
import re, unicodedata


def slug(name):
    s = re.sub(r'\s*\(.*\)', '', name)
    for a, b in (('ä', 'ae'), ('ö', 'oe'), ('ü', 'ue'), ('Ä', 'Ae'), ('Ö', 'Oe'), ('Ü', 'Ue'), ('ß', 'ss')):
        s = s.replace(a, b)
    s = unicodedata.normalize('NFKD', s).encode('ascii', 'ignore').decode()
    return re.sub(r'[^a-z0-9]+', '_', s.lower()).strip('_')


def clean_name(n):
    return re.sub(r'\s*\(Wiederholung.*\)', '', n)

-- Schema für die RONZHEIMER.-Gästerecherche (SurrealDB 3.x)
-- Achsen jeweils -2 … +2 (NONE = nicht belegbar)
--   lr  links (-2) … rechts (+2)
--   ki  kollektivistisch (-2) … individualistisch (+2)          (Wirtschaft/Soziales)
--   la  liberal (-2) … autoritär/ordnungsorientiert (+2)         (Gesellschaft; Außenpolitik fließt ein, wo sie passt)
--   ap  zurückhaltend/entspannungsorientiert (-2) … wehrhaft/abschreckungsorientiert (+2)  (Außen-/Sicherheitspolitik)

DEFINE TABLE IF NOT EXISTS person SCHEMAFULL
  PERMISSIONS FOR select FULL
  COMMENT 'Ein Podcast-Gast mit aktuellem Einordnungsstand';
DEFINE FIELD IF NOT EXISTS name               ON person TYPE string;
DEFINE FIELD IF NOT EXISTS identity           ON person TYPE option<string>;
DEFINE FIELD IF NOT EXISTS identity_uncertain ON person TYPE bool DEFAULT false;
DEFINE FIELD IF NOT EXISTS affiliation        ON person TYPE option<string>;
DEFINE FIELD IF NOT EXISTS status             ON person TYPE string
  ASSERT $value IN ['eingeordnet', 'teilweise', 'n.e.'];
DEFINE FIELD IF NOT EXISTS lr ON person TYPE option<int> ASSERT $value = NONE OR ($value >= -2 AND $value <= 2);
DEFINE FIELD IF NOT EXISTS ki ON person TYPE option<int> ASSERT $value = NONE OR ($value >= -2 AND $value <= 2);
DEFINE FIELD IF NOT EXISTS la ON person TYPE option<int> ASSERT $value = NONE OR ($value >= -2 AND $value <= 2);
DEFINE FIELD IF NOT EXISTS ap ON person TYPE option<int> ASSERT $value = NONE OR ($value >= -2 AND $value <= 2);
DEFINE FIELD IF NOT EXISTS confidence         ON person TYPE option<string>
  ASSERT $value = NONE OR $value IN ['hoch', 'mittel', 'niedrig'];
DEFINE FIELD IF NOT EXISTS current_round      ON person TYPE option<string>;
DEFINE FIELD IF NOT EXISTS researched         ON person TYPE bool DEFAULT false
  COMMENT 'true, sobald mindestens eine Quelle vorliegt';
DEFINE FIELD IF NOT EXISTS updated_at         ON person TYPE datetime VALUE time::now();
DEFINE INDEX IF NOT EXISTS person_name ON person FIELDS name UNIQUE;

DEFINE TABLE IF NOT EXISTS episode SCHEMAFULL
  PERMISSIONS FOR select FULL
  COMMENT 'Eine Folge aus dem offiziellen RSS-Feed';
DEFINE FIELD IF NOT EXISTS guid        ON episode TYPE string;
DEFINE FIELD IF NOT EXISTS date        ON episode TYPE datetime;
DEFINE FIELD IF NOT EXISTS title       ON episode TYPE string;
DEFINE FIELD IF NOT EXISTS url         ON episode TYPE option<string>;
DEFINE FIELD IF NOT EXISTS description ON episode TYPE option<string>;
DEFINE INDEX IF NOT EXISTS episode_guid ON episode FIELDS guid UNIQUE;
DEFINE INDEX IF NOT EXISTS episode_date ON episode FIELDS date;

DEFINE TABLE IF NOT EXISTS appeared_in TYPE RELATION IN person OUT episode SCHEMAFULL
  PERMISSIONS FOR select FULL
  COMMENT 'person -> appeared_in -> episode';
DEFINE INDEX IF NOT EXISTS appeared_unique ON appeared_in FIELDS in, out UNIQUE;

DEFINE TABLE IF NOT EXISTS assessment SCHEMAFULL
  PERMISSIONS FOR select FULL
  COMMENT 'Eine Bewertungsrunde für eine Person (Historie bleibt erhalten)';
DEFINE FIELD IF NOT EXISTS person      ON assessment TYPE record<person>;
DEFINE FIELD IF NOT EXISTS round       ON assessment TYPE string
  COMMENT 'web_r1 = 1. Web-Recherche (Außenpolitik ausgeklammert); web_r2 = 2. Runde inkl. Außenpolitik';
DEFINE FIELD IF NOT EXISTS lr ON assessment TYPE option<int> ASSERT $value = NONE OR ($value >= -2 AND $value <= 2);
DEFINE FIELD IF NOT EXISTS ki ON assessment TYPE option<int> ASSERT $value = NONE OR ($value >= -2 AND $value <= 2);
DEFINE FIELD IF NOT EXISTS la ON assessment TYPE option<int> ASSERT $value = NONE OR ($value >= -2 AND $value <= 2);
DEFINE FIELD IF NOT EXISTS ap ON assessment TYPE option<int> ASSERT $value = NONE OR ($value >= -2 AND $value <= 2);
DEFINE FIELD IF NOT EXISTS status      ON assessment TYPE string;
DEFINE FIELD IF NOT EXISTS confidence  ON assessment TYPE option<string>;
DEFINE FIELD IF NOT EXISTS identity    ON assessment TYPE option<string>;
DEFINE FIELD IF NOT EXISTS identity_uncertain ON assessment TYPE bool DEFAULT false;
DEFINE FIELD IF NOT EXISTS affiliation ON assessment TYPE option<string>;
DEFINE FIELD IF NOT EXISTS evidence    ON assessment TYPE option<string>;
DEFINE FIELD IF NOT EXISTS note        ON assessment TYPE option<string>;
DEFINE FIELD IF NOT EXISTS sources     ON assessment TYPE array<string> DEFAULT [];
DEFINE FIELD IF NOT EXISTS created_at  ON assessment TYPE datetime DEFAULT time::now();
DEFINE INDEX IF NOT EXISTS assessment_person_round ON assessment FIELDS person, round UNIQUE;

DEFINE TABLE IF NOT EXISTS stance SCHEMAFULL
  PERMISSIONS FOR select FULL
  COMMENT 'Eine einzelne, belegte Position einer Person zu einem Thema';
DEFINE FIELD IF NOT EXISTS person   ON stance TYPE record<person>;
DEFINE FIELD IF NOT EXISTS round    ON stance TYPE string;
DEFINE FIELD IF NOT EXISTS topic    ON stance TYPE string
  ASSERT $value IN ['ukraine_russland', 'usa_trump', 'nato_bundeswehr', 'israel_nahost', 'china', 'eu_integration',
                    'migration', 'innere_sicherheit', 'buergerrechte', 'sozialstaat', 'steuern_finanzen',
                    'wirtschaft_markt', 'klima_energie', 'gesellschaft_identitaet', 'afd_brandmauer', 'sonstiges'];
DEFINE FIELD IF NOT EXISTS axis     ON stance TYPE option<string> ASSERT $value = NONE OR $value IN ['lr', 'ki', 'la', 'ap'];
DEFINE FIELD IF NOT EXISTS value    ON stance TYPE option<int> ASSERT $value = NONE OR ($value >= -2 AND $value <= 2);
DEFINE FIELD IF NOT EXISTS position ON stance TYPE string;
DEFINE FIELD IF NOT EXISTS quote    ON stance TYPE option<string>;
DEFINE FIELD IF NOT EXISTS date     ON stance TYPE option<string>;
DEFINE FIELD IF NOT EXISTS source   ON stance TYPE option<string>;
DEFINE INDEX IF NOT EXISTS stance_person ON stance FIELDS person;
DEFINE INDEX IF NOT EXISTS stance_topic  ON stance FIELDS topic;

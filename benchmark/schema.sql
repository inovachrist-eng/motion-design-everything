-- La base du benchmark. Un essai = un film fait par un agent neuf.
-- Chaque mesure dit d'où elle vient : mesure, estimation ou indisponible.
PRAGMA journal_mode = WAL;
PRAGMA foreign_keys = ON;
CREATE TABLE IF NOT EXISTS essais (
  id TEXT PRIMARY KEY, phase TEXT NOT NULL, scenario TEXT NOT NULL, version TEXT NOT NULL,
  modele TEXT, conditions TEXT, prompt_sha TEXT NOT NULL,
  debut TEXT, fin TEXT, etat TEXT NOT NULL DEFAULT 'prevu', resultat TEXT);
-- Une ligne par réponse du modèle : les quatre compteurs du fournisseur, jamais additionnés à l'aveugle.
CREATE TABLE IF NOT EXISTS tokens (
  essai TEXT NOT NULL REFERENCES essais(id), reponse TEXT NOT NULL, moment TEXT,
  entree INTEGER, cache_ecrit INTEGER, cache_lu INTEGER, sortie INTEGER, PRIMARY KEY (essai, reponse));
CREATE TABLE IF NOT EXISTS outils (
  essai TEXT NOT NULL REFERENCES essais(id), appel TEXT NOT NULL, moment TEXT, outil TEXT NOT NULL,
  cible TEXT, secondes REAL, taille INTEGER, images INTEGER, erreur INTEGER NOT NULL DEFAULT 0, PRIMARY KEY (essai, appel));
CREATE TABLE IF NOT EXISTS compactions (
  essai TEXT NOT NULL REFERENCES essais(id), moment TEXT NOT NULL, avant INTEGER, apres INTEGER, PRIMARY KEY (essai, moment));
CREATE TABLE IF NOT EXISTS machine (
  essai TEXT NOT NULL REFERENCES essais(id), moment TEXT NOT NULL, cpu REAL, ram_mo INTEGER, gpu REAL, PRIMARY KEY (essai, moment));
-- Rendu, images par seconde, taille du fichier, code repris, et tout ce qui n'a qu'une valeur.
CREATE TABLE IF NOT EXISTS mesures (
  essai TEXT NOT NULL REFERENCES essais(id), nom TEXT NOT NULL, valeur REAL, unite TEXT,
  origine TEXT NOT NULL CHECK (origine IN ('mesure','estimation','indisponible')), preuve TEXT, PRIMARY KEY (essai, nom));
CREATE TABLE IF NOT EXISTS notes (
  essai TEXT NOT NULL REFERENCES essais(id), famille TEXT NOT NULL CHECK (famille IN ('artistique','technique')),
  critere TEXT NOT NULL, juge TEXT NOT NULL, note REAL NOT NULL CHECK (note BETWEEN 0 AND 10), preuve TEXT NOT NULL,
  PRIMARY KEY (essai, famille, critere, juge));
CREATE TABLE IF NOT EXISTS problemes (
  id INTEGER PRIMARY KEY, essai TEXT REFERENCES essais(id), categorie TEXT NOT NULL, constat TEXT NOT NULL UNIQUE, preuve TEXT NOT NULL,
  cause TEXT, gravite TEXT, solution TEXT, validation TEXT, etat TEXT NOT NULL DEFAULT 'ouvert');
-- Le fil du travail : ce qu'une session neuve doit savoir pour reprendre.
CREATE TABLE IF NOT EXISTS journal (
  id INTEGER PRIMARY KEY, moment TEXT NOT NULL,
  genre TEXT NOT NULL CHECK (genre IN ('demande','decision','constat','fait','reste')), texte TEXT NOT NULL UNIQUE,
  clos INTEGER NOT NULL DEFAULT 0);

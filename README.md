# FreeSynergy module survey

FreeSynergy module `survey`: ask and collect. A survey is a list of questions; ActivityStreams 2 `Question` is the standard it
follows.

**Status: 0.0.1, first package (design only), not released.** What is here: the survey in typed tables, eight kinds of question as
objects, five answer conditions, the design commands (create, update, classify, questions, publish, close, reopen, archive, trash).
What is NOT here yet: the ways in, the ballot box and answering; invitations; conditions on a stored question (`logic.set`);
summaries and export as forms; the service; texts. Until the ways in exist only `named` surveys can be published.

**What does NOT belong here:** counting procedures (`fs-lib-tally`), decisions (`fs-module-decision`), windows, group logic.

## About the AI help

This repository is written with the help of Claude (Anthropic), an AI (Claude Sonnet 5.5). The commits say so (`Co-Authored-By`).
Every change is meant to be checked by tests and by a second review before it lands on `main`.

Licence: Apache-2.0.

## Auf Deutsch

FreeSynergy-Modul `survey`: fragen und sammeln. Eine Umfrage ist eine Liste von Fragen; der Standard dafür ist `Question` aus
ActivityStreams 2.

**Stand: 0.0.1, erstes Paket (nur Gestaltung), nicht veröffentlicht.** Hier ist: die Umfrage in typisierten Tabellen, acht
Frage-Arten als Objekte, fünf Antwort-Bedingungen, die Gestaltungs-Befehle. NOCH NICHT hier: Teilnahmewege, Urne und Antworten,
Einladungen, Bedingungen an gespeicherten Fragen (`logic.set`), Auswertung und Export als Forms, der Dienst, Texte. Bis die
Teilnahmewege da sind, lassen sich nur namentliche Umfragen veröffentlichen.

Mit Hilfe von Claude (KI, Anthropic; Claude Sonnet 5.5) gebaut. Lizenz Apache-2.0.

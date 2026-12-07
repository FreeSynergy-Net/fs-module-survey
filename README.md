# FreeSynergy module survey

FreeSynergy module `survey`: ask and collect. A survey is a list of questions; ActivityStreams 2 `Question` is the standard it
follows.

**Status: 0.0.1, not released, no service yet.** What is here: the survey in typed tables, eight kinds of question as
objects, five answer conditions, the design commands, three ways in (named, anonymous-open, anonymous-once), the ballot box,
answering, invitations, conditions on a stored question (`logic.set`: ONE comparison per question for now) and the rights
rules. What is NOT here yet: a public link; voluntary details; several comparisons joined by and / or / not; summaries and export
as forms; the service; texts. Without a service that knows who is a person and brings tokens to people, everybody counts as an AI
and no token is issued.

**The ballot box:** an anonymous survey releases its answers once, at the close, and is not opened again. The smallest group
protects against reading ONE sheet, not against a creator who fills an open survey with sheets of their own; `anonymous-once`
is the way for that.

**What does NOT belong here:** counting procedures (`fs-lib-tally`), decisions (`fs-module-decision`), windows, group logic.

## About the AI help

This repository is written with the help of Claude (Anthropic), an AI (Claude Sonnet 5.5). The commits say so (`Co-Authored-By`).
Every change is meant to be checked by tests and by a second review before it lands on `main`.

Licence: Apache-2.0.

## Auf Deutsch

FreeSynergy-Modul `survey`: fragen und sammeln. Eine Umfrage ist eine Liste von Fragen; der Standard dafür ist `Question` aus
ActivityStreams 2.

**Stand: 0.0.1, nicht veröffentlicht, noch kein Dienst.** Hier ist: die Umfrage in typisierten Tabellen, acht Frage-Arten als
Objekte, fünf Antwort-Bedingungen, die Gestaltungs-Befehle, drei Teilnahmewege (namentlich, anonym offen, anonym einmal), die Urne,
das Antworten, Einladungen, Bedingungen an gespeicherten Fragen (`logic.set`: vorerst EIN Vergleich je Frage) und die
Rechte-Regeln. NOCH NICHT hier: öffentlicher Link, freiwillige Angaben, mehrere Vergleiche mit und / oder / nicht,
Auswertung und Export als Forms, der Dienst, Texte. Ohne Dienst, der weiß, wer ein Mensch ist, und Marken zustellt, zählt jede
Person als KI und es wird keine Marke ausgegeben.

**Die Urne:** Eine anonyme Umfrage gibt ihre Antworten einmal frei, beim Schließen, und wird nicht wieder geöffnet. Die kleinste
Gruppe schützt davor, EINEN Bogen zu lesen, nicht vor jemandem, der eine offene Umfrage selbst anlegt und mit eigenen Bögen
füllt; dafür ist `anonymous-once` da.

Mit Hilfe von Claude (KI, Anthropic; Claude Sonnet 5.5) gebaut. Lizenz Apache-2.0.

# Changelog

## 0.0.1 (not released)

- First package (DS-3): the survey, eight question kinds, five answer conditions, the design commands (`survey.update`, `question.update`; dates are counted, not averaged).
- DS-4: the ways in as objects (`named`, `anonymous-open`, `anonymous-once`; `public` refuses), the ballot box over `fs-ballot` (released only at close and widen), `response.submit` / `response.save`, `survey.invite` / `widen` / `allow-ai`, the rights rules (create for every sender, everything else for the creator). `fs-tally` 0.3.0 from its commit until it is in the registry. The database of the DS-3 state is not migrated (nothing is released).

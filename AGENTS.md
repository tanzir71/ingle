<!-- deepseek-handover executor pointer -->
## Handover executor

If you were started by `handover/run-loop.ps1`, or asked to execute a handover card
(an id like T003, S002 or C1), follow `handover/EXECUTOR-RULES.md` exactly and work only on
that card. The plan in `handover/` is final; do not redesign it.

In an IDE or a chat: the person gives you one card. Read `handover/.run/PROMPT-<ID>.md`, do only that card, run
`node handover/ide.mjs check <ID>`, append your report to `handover/PROGRESS.md`, stop. Never run `ide.mjs done`.

# Run the handover inside an IDE, without an API key

Use this when DeepSeek runs inside your IDE. The same cards and the same checks apply. Only the loop is you: one card, one fresh chat.

## Once

1. Open this folder in the IDE.
2. In a terminal, make it a repository and commit the plan: `git init -b main`, `git add -A`, `git commit -m "Plan"`.
3. Check the tools: `node handover/ide.mjs status` lists all cards. You also need `pnpm --version`, `cargo --version`, `cargo clippy --version`.

## For every card

1. Run `node handover/ide.mjs next`. It prints the card and writes one file with everything DeepSeek needs: `handover/.run/PROMPT-<ID>.md`.
2. Open a **new** chat. Never continue an old one. Paste this:

```text
Read handover/.run/PROMPT-T001.md completely. It holds your rules, the contracts and one card.
Do exactly what the card says. Create and change only the files it lists.
Then run: node handover/ide.mjs check T001
Fix only your own files until the last line is GATE PASS T001, at most three times.
Then append your report to handover/PROGRESS.md and stop.
```

3. When the chat is done, run `node handover/ide.mjs done T001` yourself. It checks again, commits the card and shows the next one. Never let the chat run `done`.

## When a card does not pass

1. Try once more in a new chat.
2. If it fails again, stop. Give Claude the file `handover/BLOCKED.md` and the log that the check names, and say "repair the handover".

Do not skip a card and do not let DeepSeek change the plan, the tests or the contracts.

## Two places where you are needed

- **S001** opens a window four times by itself. It proves on your computer that sign-ins survive a restart and a forced kill. If this card fails, nothing after it makes sense.
- **After C5** run `docs/week-one.md` with real accounts, before T046.

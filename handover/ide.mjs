// Runs the handover from inside an IDE or a chat, without an API key. Works on Windows, macOS and Linux.
//   node handover/ide.mjs next          show the next card and write the full prompt for it
//   node handover/ide.mjs check T004    run the gate of one card
//   node handover/ide.mjs done T004     run the gate, commit the card, mark it as passed, show the next one
//   node handover/ide.mjs status        list every card
// Uses the same STATE.json as run-loop.ps1, so you can switch between the two.
import { spawnSync } from "node:child_process";
import { appendFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const dir = dirname(fileURLToPath(import.meta.url));
const root = dirname(dir);
const read = (p) => readFileSync(p, "utf8").replace(/^\uFEFF/, "");
const graph = JSON.parse(read(join(dir, "TASK-GRAPH.json")));
const statePath = join(dir, "STATE.json");
const state = existsSync(statePath) ? JSON.parse(read(statePath)) : { schema: "deepseek-handover/state-v1", cards: {} };
const logs = join(dir, ".run", "logs");
mkdirSync(logs, { recursive: true });

const statusOf = (id) => state.cards[id]?.status ?? "todo";
const cardOf = (id) => {
  const card = graph.cards.find((c) => c.id.toLowerCase() === String(id ?? "").toLowerCase());
  if (!card) fail(`Unknown card "${id}". Run: node handover/ide.mjs status`);
  return card;
};
const nextCard = () =>
  graph.cards.find((c) => !["passed", "blocked"].includes(statusOf(c.id)) && c.depends_on.every((d) => statusOf(d) === "passed"));

function fail(text) {
  console.log(text);
  process.exit(1);
}
function git(...args) {
  const r = spawnSync("git", args, { cwd: root, encoding: "utf8" });
  return { code: r.status, out: `${r.stdout ?? ""}${r.stderr ?? ""}` };
}
function setState(id, status, note = "") {
  const old = state.cards[id] ?? { status: "todo", sessions: 0 };
  const now = new Date(Date.now() - new Date().getTimezoneOffset() * 60_000).toISOString().slice(0, 19).replace("T", " ");
  state.cards[id] = { status, sessions: old.sessions + 1, updated: now, note };
  writeFileSync(statePath, JSON.stringify(state, null, 2) + "\n");
}

const toRegex = (glob) =>
  new RegExp(`^${glob.replace(/\\/g, "/").replace(/\*\*/g, "*").split("*").map((p) => p.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")).join(".*")}$`, "i");
const matches = (path, globs) => globs.some((g) => toRegex(g).test(path));

function changedFiles() {
  const raw = spawnSync("git", ["-c", "core.quotepath=false", "status", "--porcelain=v1", "-z", "-uall"], { cwd: root, encoding: "utf8" }).stdout;
  const parts = raw.split("\0");
  const files = [];
  for (let i = 0; i < parts.length; i++) {
    if (parts[i].length < 4) continue;
    files.push(parts[i].slice(3));
    if ("RC".includes(parts[i][0])) files.push(parts[++i]);
  }
  return files.filter((f) => !f.startsWith("handover/.run/"));
}

function gate(card) {
  const own = [...(card.files.create ?? []), ...(card.files.modify ?? [])];
  const allowed = [...own, ...graph.always_allowed, "handover/STATE.json"];
  const locked = [...(card.files.forbidden ?? []), ...graph.protected, ...graph.contracts.files];
  const wrong = changedFiles().filter((f) => !matches(f, allowed) || (matches(f, locked) && !matches(f, own) && f !== "handover/STATE.json"));
  console.log(`[gate ${card.id}] scope`);
  if (wrong.length) {
    for (const f of wrong) console.log(`  not in card scope: ${f}`);
    console.log(`GATE FAIL ${card.id} scope`);
    return false;
  }
  for (const [i, item] of card.verify.entries()) {
    const name = `${card.id}-verify-${i + 1}`;
    console.log(`[gate ${card.id}] verify-${i + 1}  ${item.cmd}`);
    const r = spawnSync(item.cmd, {
      cwd: root, shell: true, encoding: "utf8", timeout: (item.timeout_sec ?? 300) * 1000, maxBuffer: 1 << 28,
      env: { ...process.env, NO_COLOR: "1", CARGO_TERM_COLOR: "never" },
    });
    const out = `${r.stdout ?? ""}${r.stderr ?? ""}`;
    writeFileSync(join(logs, `${name}.log`), out);
    let why = "";
    if (r.error) why = `did not finish: ${r.error.message}`;
    else if (r.status !== (item.expect_exit ?? 0)) why = `exit code ${r.status}, expected ${item.expect_exit ?? 0}`;
    for (const text of [item.expect_contains ?? []].flat()) if (!why && !out.includes(text)) why = `output does not contain "${text}"`;
    for (const text of [item.expect_not_contains ?? []].flat()) if (!why && out.includes(text)) why = `output contains "${text}"`;
    if (why) {
      console.log(`  ${why}\n  log: handover/.run/logs/${name}.log (last 30 lines below)`);
      console.log(out.trimEnd().split("\n").slice(-30).join("\n"));
      console.log(`GATE FAIL ${card.id} verify-${i + 1}`);
      return false;
    }
  }
  console.log(`GATE PASS ${card.id}`);
  return true;
}

function showNext() {
  const card = nextCard();
  if (!card) {
    const blocked = graph.cards.filter((c) => statusOf(c.id) === "blocked");
    console.log(blocked.length ? `Nothing is ready. Blocked: ${blocked.map((c) => c.id).join(", ")}` : "Every card has passed.");
    return;
  }
  const prompt = join(dir, ".run", `PROMPT-${card.id}.md`);
  writeFileSync(prompt, [read(join(dir, "EXECUTOR-RULES.md")), "# Contracts\n", read(join(dir, "01-CONTRACTS.md")), read(join(dir, card.file))].join("\n\n"));
  console.log(`NEXT ${card.id} ${card.title}`);
  console.log(`Card:        handover/${card.file}`);
  console.log(`Full prompt: handover/.run/PROMPT-${card.id}.md (rules, contracts and card in one file)`);
}

const [command, id] = process.argv.slice(2);
if (command === "next") {
  showNext();
} else if (command === "check") {
  process.exit(gate(cardOf(id)) ? 0 : 1);
} else if (command === "done") {
  const card = cardOf(id);
  if (statusOf(card.id) === "passed") fail(`${card.id} has already passed.`);
  const missing = card.depends_on.filter((d) => statusOf(d) !== "passed");
  if (missing.length) fail(`${card.id} must wait for: ${missing.join(", ")}`);
  if (!gate(card)) process.exit(1);
  setState(card.id, "passed");
  appendFileSync(join(dir, "PROGRESS.md"), `- ${state.cards[card.id].updated} ${card.id} passed (${card.title})\n`);
  git("add", "-A");
  const r = git("commit", "-q", "-m", `${card.id}: ${card.title}`);
  if (r.code !== 0) fail(`The card passed, but git could not commit:\n${r.out}`);
  console.log(`COMMITTED ${card.id}`);
  showNext();
} else if (command === "status") {
  for (const c of graph.cards) console.log(`${statusOf(c.id).padEnd(8)} ${c.id.padEnd(5)} ${c.title}`);
} else {
  fail("Use: node handover/ide.mjs next | check <ID> | done <ID> | status");
}

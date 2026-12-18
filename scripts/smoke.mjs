// Runs the built app four times: first start, normal restart, forced kill, start after the kill.
// Each time both test apps must still be signed in and must not see each other.
import { spawn } from "node:child_process";
import { createServer } from "node:http";
import { mkdtempSync, rmSync, existsSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const exe = process.platform === "win32" ? "ingle.exe" : "ingle";
const bin = process.argv[2] ?? join("target", "debug", exe);
if (!existsSync(bin)) {
  console.log(`SMOKE FAIL: ${bin} is missing. Run: pnpm tauri build --debug --no-bundle`);
  process.exit(1);
}

// The page signs in by itself: a cookie without expiry, a stored value, and one value that is
// written only while the page closes, the way Discord does it.
let stepNow;
const page = `<!doctype html><title>loading</title><script>
const who = new URLSearchParams(location.search).get("who");
const line = "(3) " + who + " seen=" + localStorage.getItem("seen") + " saved=" + localStorage.getItem("saved")
  + " path=" + location.pathname + " cookie=" + document.cookie.split("; ").sort().join(",");
localStorage.setItem("seen", who);
document.cookie = "sid=" + who + "; path=/";
addEventListener("pagehide", () => localStorage.setItem("saved", who));
// A hosted page and its popup must both be unable to read a shell snapshot.
async function denied() {
  if (!window.__TAURI_INTERNALS__?.invoke) return true;
  for (const [command, args] of [
    ["act", { action: { type: "hello" } }],
    ["browser_extensions", { appId: "test", operation: { type: "list" } }],
  ]) {
    try {
      await window.__TAURI_INTERNALS__.invoke(command, args);
      return false;
    } catch { /* access denied */ }
  }
  return true;
}
if (location.pathname === "/popup") {
  denied().then(ok => { window.opener.postMessage(ok, location.origin); window.close(); });
} else {
  denied().then(ok => {
    if (!ok) { document.title = "Unexpected shell access"; return; }
    if ("STEP" === "first" && who === "b") {
      window.addEventListener("message", e => {
        if (e.origin === location.origin && e.data === true) document.title = line;
      });
      // Open from the second app after both webviews have finished starting.
      // Creating a popup synchronously during another WebView2 creation can stall startup.
      setTimeout(() => window.open("/popup?who=b", "_blank", "width=320,height=240"), 700);
    } else if ("STEP" === "restart" && "PLATFORM" === "win32") {
      const verify = () => {
        const loaded = document.documentElement.dataset.ingleTest === "loaded";
        document.title = loaded === (who === "a") ? line : "Extension did not run in the expected profile";
      };
      if (document.readyState === "complete") verify();
      else addEventListener("load", verify);
    } else if ("STEP" !== "hold") document.title = line;
  });
  if ("STEP" === "hold") setTimeout(() => {
    document.cookie = "sid=" + who + "-refreshed; path=/";
    document.cookie = "fresh=" + who + "; path=/";
    history.pushState({}, "", "/thread?who=" + who);
    // Signal readiness only once this page has actually mutated its state.
    // Background webviews can throttle timers while the app is starting.
    document.title = line;
  }, 700);
}
</script>`;
const server = createServer((_req, res) => {
  res.writeHead(200, { "content-type": "text/html", "cache-control": "no-store" });
  res.end(page.replaceAll("STEP", stepNow).replaceAll("PLATFORM", process.platform));
});
await new Promise((done) => server.listen(0, "127.0.0.1", done));
const port = server.address().port;
const dir = mkdtempSync(join(tmpdir(), "ingle-smoke-"));

function run(step, killAfterPass) {
  return new Promise((done) => {
    stepNow = step;
    const child = spawn(bin, ["--smoke", dir, String(port), step], { stdio: ["ignore", "pipe", "inherit"] });
    let passed = false;
    const timer = setTimeout(() => child.kill("SIGKILL"), 90_000);
    child.stdout.on("data", (chunk) => {
      const text = String(chunk);
      process.stdout.write(text);
      if (text.includes(`SMOKE PASS ${step}`)) {
        passed = true;
        // Kill soon after the delayed session and history update.
        if (killAfterPass) setTimeout(() => child.kill("SIGKILL"), 2_000);
      }
    });
    child.on("exit", (code) => {
      clearTimeout(timer);
      done(passed && (killAfterPass || code === 0));
    });
  });
}

let ok = true;
for (const [step, kill] of [["first", false], ["restart", false], ["hold", true], ["afterkill", false]]) {
  ok = await run(step, kill);
  if (!ok) break;
  // After a kill the engine needs a moment to let go of its files.
  await new Promise((done) => setTimeout(done, 3_000));
}
server.close();
try {
  rmSync(dir, { recursive: true, force: true, maxRetries: 10, retryDelay: 300 });
} catch {
  /* the system cleans the temp folder */
}
console.log(ok ? "SMOKE OK" : "SMOKE FAILED");
process.exit(ok ? 0 : 1);

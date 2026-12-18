# Week one: tests a person must do

Do these after checkpoint C5, with real accounts, on a real Windows computer and on a real Mac. Nothing here can be tested by the build. Write the results into this file.

The first row decides the project. If sign-ins do not survive, stop and talk to the planner before anything else is built.

| # | Test | Pass | If it fails | Windows | macOS |
|---|---|---|---|---|---|
| 1 | Sign in to Slack, Discord, WhatsApp and Teams. Quit and start 20 times. Kill Ingle in the task manager once. Restart the computer once | No unexpected sign-out | Report to the planner: which app, after which step | | |
| 2 | Sign in to Gmail. Then use "Sign in with Google" inside Slack and Figma | Works, or the Google page appears. Write down which | This is Google's decision. Never change the user agent to get around it | | |
| 3 | Add Slack twice with two accounts | Each shows its own account, also after a restart | Report to the planner | | |
| 4 | Open a sign-in window (Figma, "Continue with Google") | The sign-in lands in the right app | Report to the planner | | |
| 5 | Add 30 apps from the list | The window stays quick. Note the memory in the task manager | Note the number of apps where it gets slow | | |
| 6 | Send yourself a message in each chat app while another app is in front | A count or a dot, and a system notification | Note the app. A missing count must never show as 0 | | |
| 7 | Press Ctrl T, Ctrl Shift S, Ctrl Tab and Ctrl Alt 2 while typing inside a web page | All work, and the same keys work in other programs when Ingle is in the background | Report to the planner | | |
| 8 | Slack and WhatsApp on the oldest macOS you support (14) | No "unsupported browser" page | Raise the minimum macOS version | | |
| 9 | Put the computer to sleep for an hour, wake it | Every app reconnects | Note the app | | |

Memory: do not claim that Ingle needs less memory than other apps before you have measured it yourself. In the planning test on Linux it needed more.

## Automated checks on Windows

On 19 December 2026, the four stages of `scripts/smoke.mjs` passed against the release executable and the copies extracted from the MSI and NSIS packages. The test used local pages, temporary profiles and a fixed test key.

- Two profiles kept separate cookies, local storage and changes made while closing. A hosted page and a sign-in popup could not read the shell snapshot.
- A forced stop two seconds after a delayed history change and cookie refresh restored both profiles on `/thread` with their updated session cookies.
- A local Manifest V3 extension ran only in the selected profile after a restart. Removing it cleared the entry on subsequent launches.
- All three workspaces stayed folded across a normal restart. With only the first and third expanded, the same two groups stayed expanded after a forced stop.

The table above stays open for real-account and device checks. Package extraction leaves system installation, the real keychain, operating system integration and the macOS checks unverified.

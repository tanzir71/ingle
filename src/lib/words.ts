import type { Ms, Status } from "../contracts/ipc";

export function stateWord(status: Status): string | null {
  switch (status.kind) {
    case "quiet":
      return "quiet";
    case "asleep":
      return "asleep";
    case "signIn":
      return "sign in";
    case "stopped":
      return "stopped";
    default:
      return null;
  }
}

export function clock(ms: Ms): string {
  const d = new Date(ms);
  return `${d.getHours()}:${String(d.getMinutes()).padStart(2, "0")}`;
}

function midnight(ms: Ms): Ms {
  const d = new Date(ms);
  return new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
}

export function dueWord(due: Ms, now: Ms): string {
  const days = Math.round((midnight(due) - midnight(now)) / 86_400_000);
  if (days <= 0) return clock(due);
  if (days === 1) return "Tomorrow";
  const d = new Date(due);
  if (days <= 6) return d.toLocaleDateString("en-GB", { weekday: "long" });
  return d.toLocaleDateString("en-GB", { day: "numeric", month: "short" });
}

export interface When {
  label: string;
  detail: string;
  at: Ms | null;
}

export function laterOptions(now: Ms): When[] {
  const d = new Date(now);
  const y = d.getFullYear();
  const m = d.getMonth();
  const day = d.getDate();
  const options: When[] = [];
  const minutes = d.getHours() * 60 + d.getMinutes();
  if (minutes < 17 * 60 + 30) {
    const at = new Date(y, m, day, 18).getTime();
    options.push({ label: "This evening", detail: "18:00", at });
  }
  options.push({ label: "Tomorrow", detail: "9:00", at: new Date(y, m, day + 1, 9).getTime() });
  if (d.getDay() !== 0) {
    const add = ((8 - d.getDay()) % 7) || 7;
    options.push({ label: "Monday", detail: "9:00", at: new Date(y, m, day + add, 9).getTime() });
  }
  options.push({ label: "No date", detail: "", at: null });
  return options;
}

export function quietOptions(now: Ms): When[] {
  const d = new Date(now);
  const y = d.getFullYear();
  const m = d.getMonth();
  const day = d.getDate();
  const half = now + 30 * 60_000;
  const hour = now + 60 * 60_000;
  return [
    { label: "30 minutes", detail: `until ${clock(half)}`, at: half },
    { label: "1 hour", detail: `until ${clock(hour)}`, at: hour },
    { label: "Until tomorrow", detail: "9:00", at: new Date(y, m, day + 1, 9).getTime() },
    { label: "Until I turn it off", detail: "", at: null },
  ];
}

export function hostOf(url: string | null, includePath = false): string {
  if (!url) return "";
  try {
    const { host, pathname } = new URL(url);
    return host + (includePath && pathname !== "/" ? pathname : "");
  } catch {
    return "";
  }
}

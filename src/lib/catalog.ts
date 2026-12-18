import list from "../../crates/core/catalog.json";

export type Tint = "sage" | "sky" | "clay" | "lilac" | "sand" | "stone";
export interface Service { id: string; name: string; url: string; group: string; tint: Tint }

export const services = list as Service[];
export const groups = ["Chat", "Mail and calendar", "Work", "More"];
const TINTS: Tint[] = ["sage", "sky", "clay", "lilac", "sand", "stone"];

export function findServices(text: string): Service[] {
  const query = text.trim().toLowerCase();
  if (!query) return services;
  return services.filter((s) => s.name.toLowerCase().includes(query));
}

export function looksLikeAddress(text: string): boolean {
  const trimmed = text.trim();
  if (!trimmed || /\s/.test(trimmed)) return false;
  return /^(https?:\/\/)?localhost(:\d+)?(\/|$)/.test(trimmed) || /[^.]\.[^.]/.test(trimmed);
}

export function tintOf(service: string | null, name: string): Tint {
  const found = service ? services.find((s) => s.id === service) : undefined;
  if (found) return found.tint;
  let sum = 0;
  for (const ch of name) sum += ch.codePointAt(0) ?? 0;
  return TINTS[sum % TINTS.length];
}

export function letterOf(name: string): string {
  const trimmed = name.trim();
  if (!trimmed) return "?";
  return [...trimmed][0].toUpperCase();
}

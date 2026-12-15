const MAX_MATCHES = 8;

export function mustHaveMatches(options: string[], chosen: string[], query: string): string[] {
  const words = query.trim().toLowerCase();
  if (words === "") {
    return [];
  }
  return options
    .filter((mod) => mod.toLowerCase().includes(words) && !chosen.includes(mod))
    .slice(0, MAX_MATCHES);
}

import { Channel, invoke } from "@tauri-apps/api/core";
import type { League, LeagueList, MustHaveOptions, Progress, SearchReply, SpiritGap, TradeForm } from "../types/trade";

export const LOGIN_CLOSED_EVENT = "login-window-closed";

let leagues: Promise<LeagueList> | null = null;
const mustHaveOptions = new Map<string, Promise<MustHaveOptions>>();
const spiritGaps = new Map<string, Promise<SpiritGap>>();

export function openLogin(): Promise<void> {
  return invoke<void>("open_login");
}

export function loginStatus(): Promise<boolean> {
  return invoke<boolean>("login_status");
}

/** One request per app run once it works; never rejects, a failure comes back as kind "failed" and is retried next call. */
export function loadLeagues(): Promise<LeagueList> {
  leagues ??= invoke<League[]>("trade_leagues").then(
    (list): LeagueList => ({ kind: "ready", leagues: list }),
    (error: unknown): LeagueList => {
      leagues = null;
      return { kind: "failed", message: String(error) };
    },
  );
  return leagues;
}

/** Rejects with the site's reason, e.g. the listing sold or the login expired. */
export function visitHideout(listingId: string, queryId: string): Promise<void> {
  return invoke<void>("visit_hideout", { listingId, queryId });
}

/** Searches, then scores each listing in the current build; a base above your level comes back as a lower-base question. */
export function searchAndScore(form: TradeForm, onProgress: (progress: Progress) => void): Promise<SearchReply> {
  const channel = new Channel<Progress>();
  channel.onmessage = onProgress;
  return invoke<SearchReply>("search_trade", { form, onProgress: channel });
}

/** One request per slot of a pair of builds per app run; never rejects, and a failure is kept so Suspense can settle. */
export function loadMustHaveOptions(form: TradeForm): Promise<MustHaveOptions> {
  const key = JSON.stringify([form.current_code, form.slot, form.target_code, form.target_item_set, form.target_slot, form.unique_mode, form.base_override]);
  const cached = mustHaveOptions.get(key);
  if (cached) {
    return cached;
  }
  const loading = invoke<string[]>("must_have_options", { form }).then(
    (mods): MustHaveOptions => ({ kind: "ready", mods }),
    (error: unknown): MustHaveOptions => ({ kind: "failed", message: String(error) }),
  );
  mustHaveOptions.set(key, loading);
  return loading;
}

/** One request per pair of builds per app run; never rejects, so Suspense can settle. */
export function loadSpiritGap(form: TradeForm): Promise<SpiritGap> {
  const key = JSON.stringify([form.current_code, form.target_code, form.target_item_set, form.resist_penalty]);
  const cached = spiritGaps.get(key);
  if (cached) {
    return cached;
  }
  const loading = invoke<number>("spirit_gap", { form }).then(
    (gap): SpiritGap => ({ kind: "ready", gap }),
    (error: unknown): SpiritGap => ({ kind: "failed", message: String(error) }),
  );
  spiritGaps.set(key, loading);
  return loading;
}

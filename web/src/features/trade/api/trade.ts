import { Channel, invoke } from "@tauri-apps/api/core";
import type { League, LeagueList, MustHaveOptions, Progress, SearchReply, TradeForm } from "../types/trade";

export const LOGIN_CLOSED_EVENT = "login-window-closed";

let leagues: Promise<LeagueList> | null = null;
const mustHaveOptions = new Map<string, Promise<MustHaveOptions>>();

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

/** One request per target item per app run; never rejects, and a failure is retried next call. */
export function loadMustHaveOptions(form: TradeForm): Promise<MustHaveOptions> {
  const key = JSON.stringify([form.target_code, form.target_item_set, form.target_slot, form.unique_mode, form.base_override]);
  const cached = mustHaveOptions.get(key);
  if (cached) {
    return cached;
  }
  const loading = invoke<string[]>("must_have_options", { form }).then(
    (mods): MustHaveOptions => ({ kind: "ready", mods }),
    (error: unknown): MustHaveOptions => {
      mustHaveOptions.delete(key);
      return { kind: "failed", message: String(error) };
    },
  );
  mustHaveOptions.set(key, loading);
  return loading;
}

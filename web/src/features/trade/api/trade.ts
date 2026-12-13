import { Channel, invoke } from "@tauri-apps/api/core";
import type { League, LeagueList, Progress, SearchReply, TradeForm } from "../types/trade";

export const LOGIN_CLOSED_EVENT = "login-window-closed";

let leagues: Promise<LeagueList> | null = null;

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

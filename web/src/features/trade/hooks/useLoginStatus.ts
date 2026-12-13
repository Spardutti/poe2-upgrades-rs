import { listen } from "@tauri-apps/api/event";
import { useEffect, useState } from "react";
import { LOGIN_CLOSED_EVENT, loginStatus } from "../api/trade";

export type LoginStatus = "checking" | "logged-in" | "logged-out";

/** Checks on mount and again each time the login window closes. */
export function useLoginStatus(): LoginStatus {
  const [status, setStatus] = useState<LoginStatus>("checking");
  useEffect(() => {
    let active = true;
    const check = (): void => {
      loginStatus().then(
        (loggedIn) => active && setStatus(loggedIn ? "logged-in" : "logged-out"),
        () => active && setStatus("logged-out"),
      );
    };
    check();
    const unlisten = listen(LOGIN_CLOSED_EVENT, check);
    return () => {
      active = false;
      void unlisten.then((stop) => stop());
    };
  }, []);
  return status;
}

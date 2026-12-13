import { openLogin } from "../api/trade";
import { useLoginStatus } from "../hooks/useLoginStatus";

/** "Logged in", or a "Log in" button that opens the login window. */
export function LoginBar(): React.ReactNode {
  const status = useLoginStatus();
  if (status === "checking") {
    return <p className="same">Checking your pathofexile.com login…</p>;
  }
  if (status === "logged-in") {
    return <p className="up">Logged in to pathofexile.com.</p>;
  }
  return (
    <p className="login">
      Not logged in, so the trade site allows smaller searches. Log in, then close that window.
      <button type="button" onClick={() => void openLogin()}>
        Log in
      </button>
    </p>
  );
}

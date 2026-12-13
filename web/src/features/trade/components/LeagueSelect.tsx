import type { League } from "../types/trade";

interface LeagueSelectProps {
  leagues: League[];
  value: string;
  onChange: (league: string) => void;
}

export function LeagueSelect({ leagues, value, onChange }: LeagueSelectProps): React.ReactNode {
  return (
    <select id="league" value={value} onChange={(event) => onChange(event.target.value)}>
      {leagues.map((league) => (
        <option key={league.id} value={league.id}>
          {league.text}
        </option>
      ))}
    </select>
  );
}

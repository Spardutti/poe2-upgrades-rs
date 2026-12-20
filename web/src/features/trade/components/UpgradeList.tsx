import { SearchIcon } from "lucide-react";
import { useState } from "react";
import { type Option, OptionSelect } from "@/shared/components/OptionSelect";
import { InputGroup, InputGroupAddon, InputGroupInput } from "@/shared/components/ui/input-group";
import type { Board, ResultSort, ScoredListing } from "../types/trade";
import { listingMatches } from "../utils/listingFilter";
import { pickBadges } from "../utils/pickBadges";
import { sortUpgrades } from "../utils/sortUpgrades";
import { ResultCard } from "./ResultCard";

const SORTS: readonly Option<ResultSort>[] = [
  { value: "gain", label: "Biggest gain" },
  { value: "ehp", label: "Most EHP" },
  { value: "dps", label: "Most DPS" },
  { value: "res", label: "Most resistance" },
  { value: "price", label: "Cheapest" },
  { value: "value", label: "Cheapest per 1% EHP" },
];

interface UpgradeListProps {
  board: Board;
  onUseForSpirit: ((upgrade: ScoredListing) => void) | null;
}

export function UpgradeList({ board, onUseForSpirit }: UpgradeListProps): React.ReactNode {
  const [sort, setSort] = useState<ResultSort>("gain");
  const [query, setQuery] = useState("");
  const badges = pickBadges(board.labels, board.upgrades);
  const shown = sortUpgrades(board.upgrades, sort).filter((upgrade) => listingMatches(upgrade, query));
  return (
    <div className="grid gap-4">
      <div className="flex flex-wrap items-center gap-3">
        <InputGroup className="max-w-xs">
          <InputGroupAddon>
            <SearchIcon />
          </InputGroupAddon>
          <InputGroupInput placeholder="Filter by name, mod or seller…" aria-label="Filter listings" value={query} onChange={(e) => setQuery(e.target.value)} />
        </InputGroup>
        <span className="ml-auto text-sm text-muted-foreground">Sort by</span>
        <OptionSelect label="Sort listings" options={SORTS} value={sort} onChange={setSort} className="w-52" />
      </div>
      {shown.length === 0 && <p className="py-6 text-center text-sm text-muted-foreground">No listing matches "{query}".</p>}
      {shown.map((upgrade) => (
        <ResultCard key={upgrade.listing.id} upgrade={upgrade} currency={board.currency} badges={badges.get(upgrade.listing.id) ?? []} onUseForSpirit={onUseForSpirit} />
      ))}
    </div>
  );
}

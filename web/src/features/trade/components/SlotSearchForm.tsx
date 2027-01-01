import { useState } from "react";
import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/shared/components/ui/card";
import type { SlotPair } from "../../gear/types/gear";
import type { SlotSearch } from "../hooks/useSlotSearch";
import type { League } from "../types/trade";
import { maxSpendProblem } from "../utils/maxSpend";
import { requiredSkills } from "../utils/requiredSkills";
import { EmptySlotCheckbox } from "./EmptySlotCheckbox";
import { MustHaveField } from "./MustHaveField";
import { ResistCheckbox } from "./ResistCheckbox";
import { BaseField, LeagueField, MaxSpendField, SellerSwitch, SkillsCheckbox, SpeedCheckbox, UniqueField } from "./SearchFields";
import { SpiritField } from "./SpiritField";

interface SlotSearchFormProps {
  leagues: League[];
  pair: SlotPair;
  search: SlotSearch;
  isPending: boolean;
  onSearch: () => void;
}

const SPIRIT_MOD = "# to Spirit";

export function SlotSearchForm({ leagues, pair, search, isPending, onSearch }: SlotSearchFormProps): React.ReactNode {
  const [problem, setProblem] = useState<string | null>(null);
  const unique = pair.target?.rarity === "UNIQUE" ? pair.target.name : null;
  const rares = !unique || search.fields.uniqueMode === "rares";
  const skills = rares ? requiredSkills(pair) : [];
  const submit = (event: React.FormEvent<HTMLFormElement>): void => {
    event.preventDefault();
    const found = maxSpendProblem(search.fields.max);
    setProblem(found);
    if (found === null) {
      onSearch();
    }
  };
  return (
    <Card>
      <CardHeader>
        <CardTitle className="text-lg">Search the trade site</CardTitle>
      </CardHeader>
      <CardContent>
        <form className="grid gap-5" noValidate onSubmit={submit}>
          {problem && (
            <div className="rounded-lg border border-loss bg-loss-soft px-4 py-3 text-sm" role="alert">
              <b className="font-semibold">Fix 1 thing to search: </b>
              <a className="text-loss underline" href="#mx">
                {problem}
              </a>
            </div>
          )}
          {unique && <UniqueField search={search} unique={unique} />}
          <div className="grid grid-cols-[repeat(auto-fill,minmax(210px,1fr))] gap-4">
            <LeagueField leagues={leagues} search={search} />
            <MaxSpendField search={search} />
            {rares && <BaseField search={search} />}
            {rares && (
              <SpiritField value={search.fields.spiritNeeded} onChange={search.set.spiritNeeded} form={search.form} pick={search.spirit.pick} showNeed={search.mustHave.includes(SPIRIT_MOD) && search.form.target_code.trim() !== ""} />
            )}
          </div>
          {rares && (
            <div className="grid gap-4 md:grid-cols-2">
              <MustHaveField label="Must have" id="must" form={search.form} chosen={search.mustHave} onChange={search.setMustHave} />
              <MustHaveField label="Avoid" id="avoid" form={search.form} chosen={search.avoid} onChange={search.setAvoid} />
            </div>
          )}
          <div className="flex flex-wrap items-center gap-x-6 gap-y-3">
            <SellerSwitch search={search} />
            {pair.slot === "Boots" && <SpeedCheckbox search={search} />}
            {skills.length > 0 && <SkillsCheckbox search={search} skills={skills} />}
            {rares && <ResistCheckbox slot={pair.slot} search={search} />}
            <EmptySlotCheckbox pair={pair} search={search} />
            <Button type="submit" size="lg" className="ml-auto" disabled={isPending}>
              {isPending ? "Searching…" : "Search trade"}
            </Button>
          </div>
        </form>
      </CardContent>
    </Card>
  );
}

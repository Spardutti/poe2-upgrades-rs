import { useState } from "react";
import { Button } from "@/shared/components/ui/button";
import { Card, CardContent, CardHeader, CardTitle } from "@/shared/components/ui/card";
import { Checkbox } from "@/shared/components/ui/checkbox";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import type { SlotView } from "../../gear/types/gear";
import { slotLabel } from "../../gear/utils/dollLayout";
import { Field, LeagueField, MaxSpendField, SellerSwitch } from "../../trade/components/SearchFields";
import type { League } from "../../trade/types/trade";
import type { GoalSearch } from "../hooks/useGoalForm";
import { goalProblem, goalSlots } from "../utils/goalSlots";
import { GoalModField } from "./GoalModField";

interface GoalSearchFormProps {
  leagues: League[];
  views: SlotView[];
  code: string;
  search: GoalSearch;
  isPending: boolean;
  onSearch: () => void;
}

export function GoalSearchForm({ leagues, views, code, search, isPending, onSearch }: GoalSearchFormProps): React.ReactNode {
  const [problem, setProblem] = useState<string | null>(null);
  const { fields, set } = search;
  const submit = (event: React.FormEvent<HTMLFormElement>): void => {
    event.preventDefault();
    const found = goalProblem(fields);
    setProblem(found);
    if (found === null) {
      onSearch();
    }
  };
  return (
    <Card>
      <CardHeader>
        <CardTitle className="text-lg">What do you want to reach?</CardTitle>
      </CardHeader>
      <CardContent>
        <form className="grid gap-5" noValidate onSubmit={submit}>
          {problem && <p role="alert" className="rounded-lg border border-loss bg-loss-soft px-4 py-3 text-sm">{problem}</p>}
          <SlotTicks slots={goalSlots(views)} ticked={fields.slots} onChange={set.slots} />
          <div className="grid gap-4 md:grid-cols-[1fr_160px]">
            <GoalModField code={code} slots={fields.slots} chosen={fields.template} onChange={set.template} />
            <Field id="goal-total" label="Total">
              <Input id="goal-total" inputMode="decimal" placeholder="100" value={fields.total} onChange={(e) => set.total(e.target.value)} />
            </Field>
          </div>
          <div className="grid gap-4 md:grid-cols-2">
            <LeagueField leagues={leagues} search={search} />
            <MaxSpendField search={search} />
          </div>
          <p className="text-xs text-muted-foreground">
            The total counts your armour, jewellery and main weapon. Max spend is for the whole set. Every set keeps fire, cold and lightning resistance at 75% or more.
          </p>
          <div className="flex flex-wrap items-center gap-x-6 gap-y-3">
            <SellerSwitch search={search} />
            <Button type="submit" size="lg" className="ml-auto" disabled={isPending}>
              {isPending ? "Searching…" : "Find sets"}
            </Button>
          </div>
        </form>
      </CardContent>
    </Card>
  );
}

function SlotTicks({ slots, ticked, onChange }: { slots: string[]; ticked: string[]; onChange: (slots: string[]) => void }): React.ReactNode {
  const toggle = (slot: string, on: boolean): void => onChange(slots.filter((each) => (each === slot ? on : ticked.includes(each))));
  return (
    <fieldset className="grid gap-2">
      <legend className="mb-2 text-sm font-medium">Slots it may change, up to 4</legend>
      <div className="flex flex-wrap gap-x-5 gap-y-2.5">
        {slots.map((slot) => (
          <Label key={slot} className="flex items-center gap-2 font-normal">
            <Checkbox checked={ticked.includes(slot)} onCheckedChange={(on) => toggle(slot, on)} />
            {slotLabel(slot)}
          </Label>
        ))}
      </div>
    </fieldset>
  );
}

import { type Option, OptionSelect } from "@/shared/components/OptionSelect";
import { Checkbox } from "@/shared/components/ui/checkbox";
import { Input } from "@/shared/components/ui/input";
import { Label } from "@/shared/components/ui/label";
import { Switch } from "@/shared/components/ui/switch";
import { Tabs, TabsList, TabsTrigger } from "@/shared/components/ui/tabs";
import type { SlotSearch, SlotSearchFields, SlotSearchSetters } from "../hooks/useSlotSearch";
import { type BaseMode, CURRENCIES, type Currency, type League, type UniqueMode } from "../types/trade";

/** Any form that holds these fields, so the goal search shares them with the slot search. */
interface Holds<Names extends keyof SlotSearchFields> {
  fields: Pick<SlotSearchFields, Names>;
  set: Pick<SlotSearchSetters, Names>;
}

const BASES: readonly Option<BaseMode>[] = [
  { value: "similar", label: "Similar bases" },
  { value: "exact", label: "Same base only" },
  { value: "any", label: "Any base" },
];

const CURRENCY_OPTIONS: readonly Option<Currency>[] = CURRENCIES.map((value) => ({ value, label: value }));

export function Field({ id, label, children }: { id?: string; label: string; children: React.ReactNode }): React.ReactNode {
  return (
    <div className="grid content-start gap-1.5">
      <Label htmlFor={id}>{label}</Label>
      {children}
    </div>
  );
}

export function LeagueField({ leagues, search }: { leagues: League[]; search: Holds<"league"> }): React.ReactNode {
  const options = leagues.map((league) => ({ value: league.id, label: league.text }));
  return (
    <Field id="league" label="League">
      <OptionSelect id="league" options={options} value={search.fields.league} onChange={search.set.league} />
    </Field>
  );
}

export function MaxSpendField({ search }: { search: Holds<"max" | "currency"> }): React.ReactNode {
  const { fields, set } = search;
  return (
    <Field id="mx" label="Max spend">
      <div className="flex gap-2">
        <Input id="mx" inputMode="decimal" placeholder="no limit" className="min-w-0 flex-1" value={fields.max} onChange={(e) => set.max(e.target.value)} />
        <OptionSelect label="Currency" options={CURRENCY_OPTIONS} value={fields.currency} onChange={set.currency} className="w-28 shrink-0" />
      </div>
    </Field>
  );
}

export function BaseField({ search }: { search: SlotSearch }): React.ReactNode {
  return (
    <Field id="bases" label="Bases">
      <OptionSelect id="bases" options={BASES} value={search.fields.base} onChange={search.set.base} />
    </Field>
  );
}

export function UniqueField({ search, unique }: { search: SlotSearch; unique: string }): React.ReactNode {
  const choose = (value: unknown): void => {
    if (value === "copies" || value === "rares") {
      search.set.uniqueMode(value satisfies UniqueMode);
    }
  };
  return (
    <Field label="The target wears a unique">
      <Tabs value={search.fields.uniqueMode} onValueChange={choose}>
        <TabsList>
          <TabsTrigger value="copies">Copies of {unique}</TabsTrigger>
          <TabsTrigger value="rares">Rares instead</TabsTrigger>
        </TabsList>
      </Tabs>
    </Field>
  );
}

export function SellerSwitch({ search }: { search: Holds<"sellers"> }): React.ReactNode {
  const { fields, set } = search;
  return (
    <Label className="flex items-center gap-2.5 font-normal">
      <Switch checked={fields.sellers === "instant_buyout"} onCheckedChange={(on) => set.sellers(on ? "instant_buyout" : "all")} />
      Instant buyout only
    </Label>
  );
}

export function SpeedCheckbox({ search }: { search: SlotSearch }): React.ReactNode {
  const { fields, set } = search;
  return (
    <Label className="flex items-center gap-2.5 font-normal">
      <Checkbox checked={fields.keepMoveSpeed} onCheckedChange={(on) => set.keepMoveSpeed(on)} />
      Movement speed: same as yours or more
    </Label>
  );
}

export function SkillsCheckbox({ search, skills }: { search: SlotSearch; skills: string[] }): React.ReactNode {
  const { fields, set } = search;
  return (
    <Label className="flex items-center gap-2.5 font-normal">
      <Checkbox checked={fields.keepSkills} onCheckedChange={(on) => set.keepSkills(on)} />
      {`Keep ${skills.join(", ")}: every result must have it`}
    </Label>
  );
}

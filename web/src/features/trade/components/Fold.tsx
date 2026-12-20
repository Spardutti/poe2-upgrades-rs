import { ChevronRightIcon } from "lucide-react";
import { Collapsible, CollapsibleContent, CollapsibleTrigger } from "@/shared/components/ui/collapsible";

export function Fold({ title, children }: { title: string; children: React.ReactNode }): React.ReactNode {
  return (
    <Collapsible className="rounded-xl border bg-card">
      <CollapsibleTrigger className="group flex w-full items-center gap-2 px-5 py-3.5 text-left text-sm font-medium hover:bg-secondary">
        <ChevronRightIcon className="size-4 transition-transform group-data-panel-open:rotate-90" />
        {title}
      </CollapsibleTrigger>
      <CollapsibleContent className="grid gap-4 border-t p-4">{children}</CollapsibleContent>
    </Collapsible>
  );
}

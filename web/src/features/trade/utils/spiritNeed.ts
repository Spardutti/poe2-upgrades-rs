import type { SpiritPick } from "../../characters/types/character";
import { slotLabel } from "../../gear/utils/dollLayout";

export function spiritNeedText(gap: number, pick: SpiritPick | null): string {
  if (gap <= 0) {
    return "You have enough spirit.";
  }
  if (pick === null) {
    return `You need ${gap} more spirit.`;
  }
  const left = Math.max(gap - pick.added, 0);
  return `You need ${gap} more spirit, ${left} after the +${pick.added} from the ${slotLabel(pick.slot)} you picked.`;
}

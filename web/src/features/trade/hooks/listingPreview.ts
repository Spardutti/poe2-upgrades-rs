import { createContext } from "react";
import type { ScoredListing } from "../types/trade";

export const ListingPreview = createContext<((upgrade: ScoredListing) => void) | null>(null);

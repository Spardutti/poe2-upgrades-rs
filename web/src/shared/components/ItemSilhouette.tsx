type Shape = "staff" | "wand" | "focus" | "tiara" | "robe" | "gloves" | "boots" | "amulet" | "ring" | "belt" | "flask" | "charm" | "jewel" | "box";

const SHAPES: Record<string, Shape> = {
  Staff: "staff",
  Quarterstaff: "staff",
  Wand: "wand",
  Sceptre: "wand",
  Focus: "focus",
  Shield: "focus",
  Buckler: "focus",
  Helmet: "tiara",
  "Body Armour": "robe",
  Gloves: "gloves",
  Boots: "boots",
  Amulet: "amulet",
  Ring: "ring",
  Belt: "belt",
  Flask: "flask",
  Charm: "charm",
  Jewel: "jewel",
};

const DRAWINGS: Record<Shape, { box: string; body: React.ReactNode }> = {
  staff: { box: "0 0 40 110", body: <><rect x="18" y="26" width="4" height="82" rx="2" fill="#8b6f52" /><circle cx="20" cy="14" r="9" fill="#7fb8ff" /></> },
  wand: { box: "0 0 30 100", body: <><rect x="13" y="24" width="4" height="72" rx="2" fill="#6e5a48" /><circle cx="15" cy="16" r="7" fill="#c58cff" /></> },
  focus: { box: "0 0 50 60", body: <><circle cx="25" cy="29" r="18" fill="none" stroke="#8a96a3" strokeWidth="4" /><circle cx="25" cy="29" r="9" fill="#7fc7a8" /></> },
  tiara: { box: "0 0 60 44", body: <><path d="M6 34 L12 12 L22 26 L30 6 L38 26 L48 12 L54 34 Z" fill="#5e9e84" /><circle cx="30" cy="22" r="4" fill="#d6fff0" /></> },
  robe: { box: "0 0 60 92", body: <path d="M18 6 L42 6 L54 24 L48 30 L46 86 L14 86 L12 30 L6 24 Z" fill="#6b5aa8" /> },
  gloves: { box: "0 0 50 60", body: <path d="M11 56 L11 22 L16 8 L22 20 L26 6 L31 20 L36 9 L40 24 L39 56 Z" fill="#8a5f47" /> },
  boots: { box: "0 0 50 60", body: <path d="M12 4 L30 4 L30 38 L46 46 L46 56 L7 56 L7 40 Z" fill="#7a6448" /> },
  amulet: { box: "0 0 40 44", body: <><path d="M6 4 Q20 26 34 4" fill="none" stroke="#c9b27a" strokeWidth="3" /><circle cx="20" cy="30" r="9" fill="#e06a6a" /></> },
  ring: { box: "0 0 40 40", body: <><circle cx="20" cy="23" r="11" fill="none" stroke="#c9b27a" strokeWidth="5" /><circle cx="20" cy="10" r="6" fill="#7fb8ff" /></> },
  belt: { box: "0 0 90 26", body: <><rect x="2" y="7" width="86" height="12" rx="3" fill="#8a6a4e" /><rect x="36" y="4" width="18" height="18" rx="3" fill="none" stroke="#c9b27a" strokeWidth="3" /></> },
  flask: { box: "0 0 40 60", body: <><rect x="15" y="2" width="10" height="10" rx="2" fill="#8b6f52" /><path d="M14 12 L26 12 L34 30 L34 56 L6 56 L6 30 Z" fill="#c94f4f" /></> },
  charm: { box: "0 0 40 50", body: <path d="M20 4 L34 18 L20 46 L6 18 Z" fill="#9cc4ff" /> },
  jewel: { box: "0 0 40 40", body: <path d="M20 4 L36 20 L20 36 L4 20 Z" fill="#7fc7a8" /> },
  box: { box: "0 0 40 40", body: <rect x="6" y="6" width="28" height="28" rx="4" fill="none" stroke="#5c646e" strokeWidth="3" /> },
};

export function ItemSilhouette({ itemType }: { itemType: string }): React.ReactNode {
  const { box, body } = DRAWINGS[SHAPES[itemType] ?? "box"];
  return (
    <svg className="pic" viewBox={box} aria-hidden="true">
      {body}
    </svg>
  );
}

import { Suspense, use } from "react";
import { type IconRequest, itemIcon } from "../api/itemIcon";
import { ItemSilhouette } from "./ItemSilhouette";

interface ItemIconProps {
  request: IconRequest | null;
  itemType: string;
  alt: string;
}

export function ItemIcon({ request, itemType, alt }: ItemIconProps): React.ReactNode {
  const outline = <ItemSilhouette itemType={itemType} />;
  if (request === null) {
    return outline;
  }
  return (
    <Suspense fallback={outline}>
      <Picture request={request} alt={alt} outline={outline} />
    </Suspense>
  );
}

function Picture({ request, alt, outline }: { request: IconRequest; alt: string; outline: React.ReactNode }): React.ReactNode {
  const src = use(itemIcon(request));
  return src === null ? outline : <img className="pic" src={src} alt={alt} />;
}

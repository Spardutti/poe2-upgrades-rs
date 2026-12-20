import { cn } from "cn";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/shared/components/ui/card";

interface NoticeProps {
  title: string;
  tone?: "plain" | "bad";
  role?: "status" | "alert";
  children: React.ReactNode;
  action?: React.ReactNode;
}

export function Notice({ title, tone = "plain", role, children, action }: NoticeProps): React.ReactNode {
  return (
    <Card className={cn(tone === "bad" && "border-loss")} role={role}>
      <CardHeader>
        <CardTitle>{title}</CardTitle>
        <CardDescription>{children}</CardDescription>
      </CardHeader>
      {action && <CardContent>{action}</CardContent>}
    </Card>
  );
}

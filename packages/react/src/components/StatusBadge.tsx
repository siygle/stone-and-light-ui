import type { HTMLAttributes, ReactNode } from "react";
import { cx } from "../cx";

export type BadgeTone = "success" | "warn" | "danger" | "neutral" | "gold";

export interface StatusBadgeProps extends HTMLAttributes<HTMLSpanElement> {
  tone?: BadgeTone;
  children: ReactNode;
}

export function StatusBadge({ tone = "neutral", className, children, ...props }: StatusBadgeProps) {
  return (
    <span {...props} data-tone={tone} className={cx("sl-badge", `sl-badge--${tone}`, className)}>
      {children}
    </span>
  );
}

import type { SVGAttributes } from "react";
import { cx } from "../cx";

export interface ArchEmblemProps extends SVGAttributes<SVGSVGElement> {
  size?: number;
  title?: string;
}

/** Pointed Gothic arch window mark. The opening uses the theme primary accent. */
export function ArchEmblem({ size = 32, title, className, ...props }: ArchEmblemProps) {
  const labelled = Boolean(title);
  return (
    <svg
      {...props}
      className={cx("sl-arch", className)}
      width={size}
      height={size}
      viewBox="0 0 64 64"
      role={labelled ? "img" : "presentation"}
      aria-hidden={labelled ? undefined : true}
      aria-label={title}
    >
      <path
        className="sl-arch__opening"
        d="M24 58 V41 C24 31 28 21 32 15 C36 21 40 31 40 41 V58 Z"
      />
      <path
        className="sl-arch__frame"
        d="M16 60 V40 C16 26 22 14 32 6 C42 14 48 26 48 40 V60"
        fill="none"
        stroke="currentColor"
        strokeWidth="3"
        strokeLinejoin="miter"
      />
      <path d="M13 60 H51" fill="none" stroke="currentColor" strokeWidth="3" strokeLinecap="square" />
    </svg>
  );
}

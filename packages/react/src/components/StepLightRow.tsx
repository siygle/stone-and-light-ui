import type { ButtonHTMLAttributes, ReactNode } from "react";
import { cx } from "../cx";

export interface StepLightRowProps extends Omit<ButtonHTMLAttributes<HTMLButtonElement>, "children"> {
  label: ReactNode;
  detail?: ReactNode;
  selected?: boolean;
}

/** Selectable list row with a 7px square step-light indicator. */
export function StepLightRow({
  label,
  detail,
  selected = false,
  className,
  type = "button",
  ...props
}: StepLightRowProps) {
  return (
    <button
      {...props}
      type={type}
      aria-pressed={selected}
      data-selected={selected ? "true" : "false"}
      className={cx("sl-step", selected && "is-selected", className)}
    >
      <span className="sl-step__dot" aria-hidden="true" />
      <span className="sl-step__label">{label}</span>
      {detail ? <span className="sl-step__detail">{detail}</span> : null}
    </button>
  );
}

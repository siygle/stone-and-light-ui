import { forwardRef, type ButtonHTMLAttributes } from "react";
import { cx } from "../cx";

export type ButtonVariant = "primary" | "secondary" | "spire" | "ghost";
export type ButtonSize = "sm" | "md" | "lg";

export interface SanctuaryButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: ButtonVariant;
  size?: ButtonSize;
}

export const SanctuaryButton = forwardRef<HTMLButtonElement, SanctuaryButtonProps>(
  function SanctuaryButton(
    { variant = "primary", size = "md", className, type = "button", children, ...props },
    ref,
  ) {
    return (
      <button
        {...props}
        ref={ref}
        type={type}
        data-variant={variant}
        data-size={size}
        className={cx("sl-button", `sl-button--${variant}`, `sl-button--${size}`, className)}
      >
        {children}
      </button>
    );
  },
);

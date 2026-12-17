import { useId, type InputHTMLAttributes, type ReactNode } from "react";
import { cx } from "../cx";

export interface SanctuaryInputProps extends InputHTMLAttributes<HTMLInputElement> {
  label: ReactNode;
  helperText?: ReactNode;
  error?: ReactNode;
}

export function SanctuaryInput({
  label,
  helperText,
  error,
  id,
  className,
  ...props
}: SanctuaryInputProps) {
  const generatedId = useId();
  const inputId = id ?? generatedId;
  const hintId = `${inputId}-hint`;
  const hint = error ?? helperText;
  return (
    <div className={cx("sl-field", className)}>
      <label className="sl-field__label" htmlFor={inputId}>
        {label}
      </label>
      <input
        {...props}
        id={inputId}
        className={cx("sl-input", error ? "sl-input--error" : null)}
        aria-invalid={error ? true : undefined}
        aria-describedby={hint ? hintId : undefined}
      />
      {hint ? (
        <span id={hintId} className={cx("sl-field__hint", error ? "sl-field__hint--error" : null)}>
          {hint}
        </span>
      ) : null}
    </div>
  );
}

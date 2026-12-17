import { useId, useState, type ReactNode } from "react";
import { cx } from "../cx";
import { rovingKeyDown } from "../roving";

export interface SegmentItem {
  id: string;
  label: ReactNode;
  disabled?: boolean;
}

export interface SegmentedProps {
  items: readonly SegmentItem[];
  value?: string;
  defaultValue?: string;
  onChange?: (id: string) => void;
  "aria-label": string;
  className?: string;
}

export function Segmented({
  items,
  value,
  defaultValue,
  onChange,
  "aria-label": ariaLabel,
  className,
}: SegmentedProps) {
  const [uncontrolled, setUncontrolled] = useState(defaultValue ?? items.find((item) => !item.disabled)?.id ?? "");
  const selected = value ?? uncontrolled;
  const groupId = useId();

  const select = (id: string) => {
    if (value === undefined) setUncontrolled(id);
    onChange?.(id);
  };

  return (
    <div
      role="radiogroup"
      aria-label={ariaLabel}
      className={cx("sl-segmented", className)}
      onKeyDown={(event) => rovingKeyDown(event, items, selected, select)}
    >
      {items.map((item) => {
        const checked = item.id === selected;
        return (
          <button
            key={item.id}
            id={`${groupId}-${item.id}`}
            type="button"
            role="radio"
            aria-checked={checked}
            disabled={item.disabled}
            tabIndex={checked ? 0 : -1}
            className={cx("sl-segmented__item", checked && "is-selected")}
            onClick={() => {
              if (!item.disabled) select(item.id);
            }}
          >
            {item.label}
          </button>
        );
      })}
    </div>
  );
}

import { useId, useState, type ReactNode } from "react";
import { cx } from "../cx";
import { rovingKeyDown } from "../roving";

export interface TabItem {
  id: string;
  label: ReactNode;
  content: ReactNode;
  disabled?: boolean;
}

export interface TabsProps {
  items: readonly TabItem[];
  value?: string;
  defaultValue?: string;
  onChange?: (id: string) => void;
  "aria-label": string;
  className?: string;
}

export function Tabs({
  items,
  value,
  defaultValue,
  onChange,
  "aria-label": ariaLabel,
  className,
}: TabsProps) {
  const [uncontrolled, setUncontrolled] = useState(defaultValue ?? items.find((item) => !item.disabled)?.id ?? "");
  const selected = value ?? uncontrolled;
  const baseId = useId();
  const current = items.find((item) => item.id === selected) ?? items.find((item) => !item.disabled);

  const select = (id: string) => {
    if (value === undefined) setUncontrolled(id);
    onChange?.(id);
  };

  return (
    <div className={cx("sl-tabs", className)}>
      <div
        role="tablist"
        aria-label={ariaLabel}
        className="sl-segmented"
        onKeyDown={(event) => rovingKeyDown(event, items, selected, select)}
      >
        {items.map((item) => {
          const active = item.id === current?.id;
          return (
            <button
              key={item.id}
              id={`${baseId}-tab-${item.id}`}
              type="button"
              role="tab"
              aria-selected={active}
              aria-controls={`${baseId}-panel-${item.id}`}
              disabled={item.disabled}
              tabIndex={active ? 0 : -1}
              className={cx("sl-segmented__item", active && "is-selected")}
              onClick={() => {
                if (!item.disabled) select(item.id);
              }}
            >
              {item.label}
            </button>
          );
        })}
      </div>
      {current ? (
        <div
          role="tabpanel"
          id={`${baseId}-panel-${current.id}`}
          aria-labelledby={`${baseId}-tab-${current.id}`}
          className="sl-tabs__panel"
          tabIndex={0}
        >
          {current.content}
        </div>
      ) : null}
    </div>
  );
}

import type { KeyboardEvent } from "react";

export interface RovingItem {
  id: string;
  disabled?: boolean;
}

export function moveRoving(items: readonly RovingItem[], currentId: string, delta: number): string {
  if (items.length === 0) return currentId;
  let index = items.findIndex((item) => item.id === currentId);
  if (index < 0) index = 0;
  for (let step = 0; step < items.length; step += 1) {
    index = (index + delta + items.length) % items.length;
    const item = items[index];
    if (item && !item.disabled) return item.id;
  }
  return currentId;
}

export function edgeRoving(items: readonly RovingItem[], edge: "first" | "last"): string | null {
  const list = edge === "first" ? items : [...items].reverse();
  return list.find((item) => !item.disabled)?.id ?? null;
}

export function rovingKeyDown(
  event: KeyboardEvent<HTMLElement>,
  items: readonly RovingItem[],
  currentId: string,
  onChange: (id: string) => void,
) {
  let next: string | null = null;
  switch (event.key) {
    case "ArrowRight":
    case "ArrowDown":
      next = moveRoving(items, currentId, 1);
      break;
    case "ArrowLeft":
    case "ArrowUp":
      next = moveRoving(items, currentId, -1);
      break;
    case "Home":
      next = edgeRoving(items, "first");
      break;
    case "End":
      next = edgeRoving(items, "last");
      break;
    default:
      return;
  }
  event.preventDefault();
  if (next && next !== currentId) onChange(next);
}

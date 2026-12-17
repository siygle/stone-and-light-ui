import type { HTMLAttributes, ReactNode } from "react";
import { cx } from "../cx";
import { motifs } from "../tokens";

export interface SanctuaryCardProps extends Omit<HTMLAttributes<HTMLElement>, "title"> {
  title?: ReactNode;
  eyebrow?: ReactNode;
  /** Six-segment crenellation along the top, with the pointed-arch corner radius. */
  archAccent?: boolean;
}

export function SanctuaryCard({
  title,
  eyebrow,
  archAccent = false,
  className,
  children,
  ...props
}: SanctuaryCardProps) {
  const segments = motifs.crenellationSegments;
  return (
    <section
      {...props}
      data-arch={archAccent ? "true" : "false"}
      className={cx("sl-card", archAccent && "sl-card--arch", className)}
    >
      {archAccent ? (
        <div className="sl-crenellation" aria-hidden="true">
          {Array.from({ length: segments }, (_, index) => (
            <span key={index} />
          ))}
        </div>
      ) : null}
      {eyebrow || title ? (
        <header className="sl-card__header">
          {eyebrow ? <p className="sl-card__eyebrow">{eyebrow}</p> : null}
          {title ? <h3 className="sl-card__title">{title}</h3> : null}
        </header>
      ) : null}
      <div className="sl-card__body">{children}</div>
    </section>
  );
}

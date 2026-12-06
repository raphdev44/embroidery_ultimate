import { useId, useState, type ReactNode } from "react";

interface Props {
  number: number;
  title: string;
  hint?: string;
  children: ReactNode;
  /** Les cartes d'options sont repliables ; le canvas ne l'est pas. */
  collapsible?: boolean;
  defaultOpen?: boolean;
  /** Étire la carte et son corps pour occuper l'espace du canvas. */
  fill?: boolean;
  className?: string;
}

export default function Section({
  number,
  title,
  hint,
  children,
  collapsible = true,
  defaultOpen = true,
  fill = false,
  className,
}: Props) {
  const [open, setOpen] = useState(defaultOpen);
  const bodyId = useId();
  const classes = `card${fill ? " canvas-card" : ""}${className ? ` ${className}` : ""}`;

  const head = (
    <>
      <span className="section-number">{number}</span>
      <span className="card-heading">
        <span className="card-title" role="heading" aria-level={2}>
          {title}
        </span>
        {hint ? <span className="hint card-hint">{hint}</span> : null}
      </span>
    </>
  );

  return (
    <section className={classes}>
      {collapsible ? (
        <button
          type="button"
          className="card-header card-toggle"
          aria-expanded={open}
          aria-controls={bodyId}
          onClick={() => setOpen((value) => !value)}
        >
          {head}
          <span className="collapse-chevron" aria-hidden="true">
            ⌄
          </span>
        </button>
      ) : (
        <header className="card-header">{head}</header>
      )}
      {!collapsible || open ? (
        <div className="card-body" id={bodyId}>
          {children}
        </div>
      ) : null}
    </section>
  );
}

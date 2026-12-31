import type { ExternalWidget } from "@berth/widgets";
import { ExternalMessage } from "./ExternalMessage";
import { NewVersion } from "./NewVersion";

/**
 * Whether the view of `widget` must not be loaded: the person did not allow it, or its program gave up.
 * @param widget - An installed widget.
 * @returns Whether {@link ProgramCard} takes the view's place.
 */
export function isHeldBack(widget: ExternalWidget): boolean {
  return widget.error === null && (!widget.allowed || widget.program?.state === "stopped");
}

/** Props of {@link ProgramCard}. */
export interface ProgramCardProps {
  /** A widget that {@link isHeldBack}. */
  widget: ExternalWidget;
  /** Leads to the question « Autoriser… ». */
  onAllow: () => void;
  /** Starts the program again. */
  onRestart: () => void;
}

/**
 * What takes the place of a view that may not run: the agreement it waits for, or why its program
 * stopped.
 * @param props - See {@link ProgramCardProps}.
 * @returns The content of the card.
 */
export function ProgramCard({ widget, onAllow, onRestart }: ProgramCardProps) {
  const { name, allowed, program } = widget;
  const waits = widget.allowedBefore ? <NewVersion version={widget.version} /> : "Ce widget attend votre accord.";
  if (!allowed) return <ExternalMessage name={name} text={waits} action="Autoriser…" onAction={onAllow} />;
  if (program?.state !== "stopped") return null;
  return <ExternalMessage name={name} text={program.message} action="Relancer" onAction={onRestart} />;
}

import type { ReactNode } from "react";

/**
 * A rounded group of settings rows (radius 12, faint fill, hairline border);
 * consecutive rows are separated by a rule.
 * @param props - The rows.
 */
export function Group({ children }: { children: ReactNode }) {
  return <div className="berth-group">{children}</div>;
}

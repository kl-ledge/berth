/**
 * Berth's logo: a wide bar on two tiles, in coral (`docs/mockups/berth-logo.dc.html`).
 * Decorative: the name always sits next to it.
 * @param props - `size`, in pixels.
 */
export function Logo({ size }: { size: number }) {
  return (
    <svg aria-hidden="true" width={size} height={size} viewBox="0 0 16 16" className="berth-logo">
      <rect x="2" y="2" width="12" height="5" rx="1.5" />
      <rect x="2" y="9" width="5" height="5" rx="1.5" />
      <rect x="9" y="9" width="5" height="5" rx="1.5" />
    </svg>
  );
}

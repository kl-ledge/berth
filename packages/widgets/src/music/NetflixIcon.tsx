/**
 * Netflix's icon, the red N on black, where the cover goes. Decorative: the title beside it
 * already says « Netflix ».
 * @param props - `size`, its side; `radius`, its corners; both in logical pixels.
 * @returns The icon.
 */
export function NetflixIcon({ size, radius }: { size: number; radius: number }) {
  return (
    <svg
      aria-hidden="true"
      data-testid="netflix-icon"
      width={size}
      height={size}
      viewBox="0 0 64 64"
      style={{ flex: "none", display: "block", borderRadius: radius }}
    >
      <rect width="64" height="64" fill="#000" />
      <path fill="#b1060f" d="M20 11h8.6v41.3q-4.3.2-8.6.7zM35.4 11H44v42q-4.3-.5-8.6-.7z" />
      <path fill="#e50914" d="M20 11h8.6L44 53q-4.6-.5-8.9-.7z" />
    </svg>
  );
}

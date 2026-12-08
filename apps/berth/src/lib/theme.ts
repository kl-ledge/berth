/**
 * Applies the dark Établi theme by default and the light one when the system
 * asks for it, and follows later changes. The tokens key off `data-theme`.
 * @returns A function that stops following the system.
 */
export function followSystemTheme(): () => void {
  const query = window.matchMedia("(prefers-color-scheme: light)");
  const apply = () => {
    document.documentElement.dataset.theme = query.matches ? "light" : "dark";
  };
  apply();
  query.addEventListener("change", apply);
  return () => query.removeEventListener("change", apply);
}

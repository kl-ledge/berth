import type { SettingsPage } from "../../lib/ipc";

/** One entry of the part list: page, label, the 24 × 24 icon path, search keywords, and whether it is a widget's configuration (folded under Widgets). */
export interface Part {
  page: SettingsPage;
  label: string;
  icon: string;
  keywords: string;
  configuration?: true;
}

/** The parts of the settings, in list order. */
export const PARTS: readonly Part[] = [
  {
    page: "appearance",
    label: "Apparence",
    icon: "M12 3a9 9 0 100 18 2 2 0 001.6-3.2 2 2 0 011.6-3.3H17a4 4 0 004-4c0-4.1-4-7.5-9-7.5zM7.5 11.5h.01M10 7.5h.01M14.5 7.5h.01",
    keywords: "thème couleur accent principale transparence verre opaque translucide animations mouvement clair sombre",
  },
  { page: "topbar", label: "Barre du haut", icon: "M3 5h18v14H3zM3 9h18", keywords: "barre haut hauteur taille centre" },
  {
    page: "dock",
    label: "Dock",
    icon: "M3 5h18v14H3zM7 15h10",
    keywords: "dock taille espacement loupe masquer écrans gestionnaire fichiers explorateur icônes",
  },
  {
    page: "widgets",
    label: "Widgets",
    icon: "M4 4h7v7H4zM13 4h7v7h-7zM4 13h7v7H4zM13 13h7v7h-7z",
    keywords: "widgets tuiles taille verrouiller disposition ajouter galerie bureau",
  },
  {
    page: "weather",
    label: "Météo",
    icon: "M12 4v2M12 18v2M4 12h2M18 12h2M6.3 6.3l1.4 1.4M16.3 16.3l1.4 1.4M6.3 17.7l1.4-1.4M16.3 7.7l1.4-1.4M12 9a3 3 0 100 6 3 3 0 000-6z",
    keywords: "météo ville prévision open-meteo",
    configuration: true,
  },
  {
    page: "aircraft",
    label: "Avions",
    icon: "M21 15.5v-2l-8-5V4a1 1 0 00-2 0v4.5l-8 5v2l8-2.5V18l-2 1.5V21l3-1 3 1v-1.5L13 18v-5z",
    keywords: "avions vols rayon maison coordonnées adsb clé",
    configuration: true,
  },
  {
    page: "lol",
    label: "League of Legends",
    icon: "M4 6l4-3 4 3 4-3 4 3v8l-8 7-8-7zM9 11h6",
    keywords: "league legends lol rang file classée solo flex",
    configuration: true,
  },
  {
    page: "windows",
    label: "Fenêtres",
    icon: "M3 4h8v16H3zM13 4h8v7h-8zM13 13h8v7h-8z",
    keywords: "fenêtres marge raccourcis aimantation placement plein écran ctrl alt",
  },
  {
    page: "general",
    label: "Général",
    icon: "M4 7h10M18 7h2M4 17h2M10 17h10M16 5v4M8 15v4",
    keywords: "général démarrage lancer recherche alt espace quitter",
  },
  { page: "about", label: "À propos", icon: "M12 3a9 9 0 100 18 9 9 0 000-18zM12 11v6M12 7.5h.01", keywords: "à propos version mise à jour" },
];

/**
 * Whether `page` is a widget's configuration, folded under Widgets.
 * @param page - A settings page.
 * @returns `true` for the weather, aircraft and League of Legends pages.
 */
export function isConfiguration(page: SettingsPage): boolean {
  return PARTS.some((part) => part.page === page && part.configuration === true);
}

/**
 * Lower-cases `text` and removes its diacritics, so that a search ignores case and accents.
 * @param text - Any text.
 * @returns The folded text.
 */
export function normalize(text: string): string {
  return text
    .toLowerCase()
    .normalize("NFD")
    .replace(/\p{Diacritic}/gu, "");
}

/**
 * The pages whose label and keywords contain every word of `query`.
 * @param query - What the user typed.
 * @returns The matching pages in {@link PARTS} order; every page for a blank query.
 */
export function searchParts(query: string): SettingsPage[] {
  const words = normalize(query).split(/\s+/).filter(Boolean);
  return PARTS.filter((part) => {
    const haystack = normalize(`${part.label} ${part.keywords}`);
    return words.every((word) => haystack.includes(word));
  }).map((part) => part.page);
}

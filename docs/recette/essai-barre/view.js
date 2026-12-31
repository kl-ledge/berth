// The widget of the acceptance list `2026-12-31-widget-bar.md`: its line is the one chosen in its settings.
const ICON = { icon: "M4 12h16M12 4v16" };

const time = (now) => [now.getHours(), now.getMinutes()].map((part) => String(part).padStart(2, "0")).join(":");

export function render(root, { settings }) {
  root.textContent = `Ligne : ${settings.cas}`;
}

export function bar({ now, settings }) {
  const clock = { text: time(now), strong: true };
  switch (settings.cas) {
    case "longue":
      return {
        parts: [
          ICON,
          clock,
          { text: "Une ligne bien trop longue pour tenir entière à côté des autres widgets", shrink: true },
          { badge: "12", tone: "accent" },
        ],
      };
    case "clignote":
      return { parts: [ICON, clock], flash: true };
    case "rien":
      return null;
    case "refusee":
      return { parts: [ICON, { text: "" }] };
    case "erreur":
      throw new Error("wanted by the acceptance list");
    case "figee":
      for (;;);
    default:
      return { parts: [ICON, clock] };
  }
}

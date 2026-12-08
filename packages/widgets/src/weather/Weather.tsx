import { useContext, type CSSProperties } from "react";
import { WidgetActionsContext } from "../actions";
import type { Day, Forecast, WeatherView, WidgetSize } from "../snapshot";
import { Tile } from "../Tile";
import type { WidgetProps } from "../types";
import { SKY_LABEL, SkyIcon } from "./icons";

const WEEKDAYS = ["lun.", "mar.", "mer.", "jeu.", "ven.", "sam.", "dim."];
const deg = (n: number) => `${n}°`;
const LOADING = "…";

const ink2: CSSProperties = { color: "var(--at-ink2)" };
const caption: CSSProperties = { ...ink2, fontSize: 12 };
const column: CSSProperties = { display: "flex", flexDirection: "column", justifyContent: "space-between" };
/** Temperature digits by tile size: font size and line height. */
const BIG: Record<WidgetSize, [number, number]> = { small: [40, 42], wide: [48, 50], large: [56, 60] };
const ICON: Record<WidgetSize, number> = { small: 26, wide: 40, large: 48 };

/** The top line: the city, cut with an ellipsis, or « Hors ligne » when stale. */
function Place({ text }: { text: string }) {
  return (
    <div className="berth-ellipsis" title={text} style={{ ...caption, minWidth: 0 }}>
      {text}
    </div>
  );
}

/** The big line: a temperature, or a muted « … » while loading. */
function Big({ size, text }: { size: WidgetSize; text: string }) {
  const [fontSize, lineHeight] = BIG[size];
  const muted = text === LOADING ? ink2 : undefined;
  return <div style={{ ...muted, fontSize, lineHeight: `${lineHeight}px`, fontWeight: 600 }}>{text}</div>;
}

/** The three next days of the wide tile: abbreviated day and highest temperature. */
function ShortDays({ days }: { days: Day[] }) {
  return (
    <div style={{ ...caption, display: "grid", gridTemplateColumns: "auto auto", gap: "2px 12px" }}>
      {days.slice(0, 3).map((day) => (
        <DayCells key={day.weekday} day={day} />
      ))}
    </div>
  );
}

function DayCells({ day }: { day: Day }) {
  return (
    <>
      <span>{WEEKDAYS[day.weekday]}</span>
      <span style={{ color: "var(--at-ink)" }}>{deg(day.max)}</span>
    </>
  );
}

/** The five next days of the large tile, each with its min–max bar on the week's range. */
function LongDays({ days }: { days: Day[] }) {
  const low = Math.min(...days.map((d) => d.min));
  const span = Math.max(...days.map((d) => d.max)) - low || 1;
  return (
    <div
      style={{
        display: "grid",
        gridTemplateColumns: "44px minmax(0, 1fr) 28px 28px",
        gap: "7px 10px",
        alignItems: "center",
        fontSize: 12,
        paddingTop: 12,
        borderTop: "1px solid var(--at-line2)",
      }}
    >
      {days.slice(0, 5).map((day) => (
        <Bar key={day.weekday} day={day} left={(day.min - low) / span} width={(day.max - day.min) / span} />
      ))}
    </div>
  );
}

function Bar({ day, left, width }: { day: Day; left: number; width: number }) {
  const track: CSSProperties = { height: 4, borderRadius: 2, background: "var(--at-raise)", position: "relative" };
  const fill: CSSProperties = {
    position: "absolute",
    left: `${left * 100}%`,
    width: `${width * 100}%`,
    minWidth: 4,
    height: 4,
    borderRadius: 2,
    background: "var(--at-coral)",
  };
  return (
    <>
      <span style={ink2}>{WEEKDAYS[day.weekday]}</span>
      <span aria-hidden="true" style={track}>
        <span style={fill} />
      </span>
      <span style={{ ...ink2, textAlign: "right" }}>{deg(day.min)}</span>
      <span style={{ textAlign: "right" }}>{deg(day.max)}</span>
    </>
  );
}

/** What every state fills the tile with. */
interface Content {
  top: string;
  big: string;
  /** Sky label or message under the big line, if any. */
  line?: string;
  forecast?: Forecast;
}

function contentOf(view: Exclude<WeatherView, { state: "unset" }>): Content {
  switch (view.state) {
    case "loading":
      return { top: view.place, big: LOADING };
    case "unavailable":
      return { top: view.place, big: "", line: "Météo indisponible" };
    case "ready":
      return {
        top: view.stale ? "Hors ligne" : view.place,
        big: deg(view.forecast.temperature),
        line: SKY_LABEL[view.forecast.sky],
        forecast: view.forecast,
      };
  }
}

/** No place chosen yet: one button that opens the Widgets settings page. */
function Unset({ size }: { size: WidgetSize }) {
  const { openWidgetSettings } = useContext(WidgetActionsContext);
  return (
    <Tile size={size}>
      <div className="berth-fill berth-center" style={{ flexDirection: "column", gap: 10, textAlign: "center" }}>
        <div style={caption}>Météo</div>
        <button
          type="button"
          className="berth-button"
          // The small tile is 114 px wide inside: a smaller label keeps it on one line.
          style={size === "small" ? { fontSize: 12, padding: "5px 8px" } : undefined}
          onClick={openWidgetSettings}
        >
          Choisir une ville
        </button>
      </div>
    </Tile>
  );
}

/**
 * The weather widget: city, temperature and sky when small; the next three
 * days' highs when wide; today's range and five days with their min–max bars
 * when large. « Hors ligne » replaces the city when the forecast is stale.
 * @param props - Tile size and the weather state.
 */
export function Weather({ size, data }: WidgetProps<WeatherView>) {
  if (data.state === "unset") return <Unset size={size} />;
  const { top, big, line, forecast } = contentOf(data);
  const icon = forecast && <SkyIcon sky={forecast.sky} px={ICON[size]} />;
  const message = line && (
    <div style={size === "small" ? caption : undefined}>{line}</div>
  );
  if (size === "small") {
    return (
      <Tile size={size}>
        <div className="berth-fill" style={column}>
          <div style={{ display: "flex", justifyContent: "space-between", alignItems: "flex-start", gap: 6, minHeight: 26 }}>
            <Place text={top} />
            {icon}
          </div>
          <div>
            {big && <Big size={size} text={big} />}
            {message}
          </div>
        </div>
      </Tile>
    );
  }
  if (size === "wide") {
    return (
      <Tile size={size}>
        <div className="berth-fill" style={{ display: "flex", justifyContent: "space-between", gap: 12 }}>
          <div style={{ ...column, minWidth: 0 }}>
            <Place text={top} />
            {big && <Big size={size} text={big} />}
            {message ?? <div />}
          </div>
          <div style={{ ...column, alignItems: "flex-end" }}>
            {icon ?? <div />}
            {forecast && <ShortDays days={forecast.days} />}
          </div>
        </div>
      </Tile>
    );
  }
  return (
    <Tile size={size} padding="16px">
      <div className="berth-fill" style={column}>
        <div style={{ display: "flex", justifyContent: "space-between", gap: 12 }}>
          <div style={{ minWidth: 0 }}>
            <Place text={top} />
            {big && <Big size={size} text={big} />}
            {message}
            {forecast && (
              <div style={caption}>{`min. ${deg(forecast.todayMin)} · max. ${deg(forecast.todayMax)}`}</div>
            )}
          </div>
          {icon}
        </div>
        {forecast && forecast.days.length > 0 && <LongDays days={forecast.days} />}
      </div>
    </Tile>
  );
}

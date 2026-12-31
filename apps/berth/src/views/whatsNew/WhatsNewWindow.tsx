import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { useRootAccent } from "../../lib/accent";
import { intents } from "../../lib/ipc";
import { motionLevel, useRootMotion } from "../../lib/motion";
import { POPUP_GLASS_EVENT, useRootGlass, useRootSurface } from "../../lib/surface";
import { useRootTheme } from "../../lib/theme";
import { useGlassAnswer } from "../../lib/useGlass";
import { useSnapshot } from "../../lib/useSnapshot";
import { useWindowReady } from "../../lib/useWindowReady";
import { Logo } from "../settings/Logo";
import { loadNotes, type Notes } from "./notes";
import "./whatsNew.css";

/**
 * A time in seconds as `m:ss`.
 * @param seconds - A media time; anything not finite reads as 0.
 * @returns The time, minutes unpadded.
 */
function clock(seconds: number): string {
  const whole = Number.isFinite(seconds) && seconds > 0 ? Math.floor(seconds) : 0;
  return `${Math.floor(whole / 60)}:${String(whole % 60).padStart(2, "0")}`;
}

/**
 * The video of the release and its controls. Muted, inline and looping; it plays by itself
 * when `autoplay`, otherwise it stands on its `poster` second with « Lire » in the middle.
 */
function Video({ src, poster, autoplay }: { src: string; poster: number; autoplay: boolean }) {
  const video = useRef<HTMLVideoElement>(null);
  const [playing, setPlaying] = useState(false);
  const [started, setStarted] = useState(autoplay);
  const [time, setTime] = useState({ current: 0, duration: 0 });
  const read = () => {
    const v = video.current;
    if (v) setTime({ current: v.currentTime, duration: v.duration });
  };
  const play = () => {
    setStarted(true);
    void video.current?.play().catch((error: unknown) => console.error("whats-new: the video does not play", error));
  };
  const toggle = () => {
    if (video.current?.paused === false) video.current.pause();
    else play();
  };
  const ratio = time.duration > 0 ? Math.min(1, time.current / time.duration) : 0;
  const clockText = `${clock(time.current)} / ${clock(time.duration)}`;

  return (
    <>
      <div className="berth-wn-video">
        <video
          ref={video}
          src={src}
          muted
          playsInline
          loop
          autoPlay={autoplay}
          onLoadedMetadata={() => {
            if (!autoplay && video.current) video.current.currentTime = poster;
            read();
          }}
          onTimeUpdate={read}
          onPlay={() => setPlaying(true)}
          onPause={() => setPlaying(false)}
        />
        {!started && (
          <button type="button" className="berth-wn-start" onClick={play}>
            <PlayIcon />
            Lire
          </button>
        )}
      </div>
      <div className="berth-wn-controls">
        <button type="button" className="berth-wn-toggle" aria-label={playing ? "Mettre la vidéo en pause" : "Lire la vidéo"} onClick={toggle}>
          {playing ? <PauseIcon /> : <PlayIcon />}
        </button>
        <div
          className="berth-wn-progress"
          role="progressbar"
          aria-labelledby="berth-wn-clock"
          aria-valuemin={0}
          aria-valuemax={100}
          aria-valuenow={Math.round(ratio * 100)}
          aria-valuetext={clockText}
        >
          <span style={{ width: `${ratio * 100}%` }} />
        </div>
        <span className="berth-wn-clock" id="berth-wn-clock">
          {clockText}
        </span>
      </div>
    </>
  );
}

function PlayIcon() {
  return (
    <svg aria-hidden="true" width="12" height="12" viewBox="0 0 12 12">
      <path d="M3 1.8v8.4a.6.6 0 0 0 .9.5l6.6-4.2a.6.6 0 0 0 0-1L3.9 1.3a.6.6 0 0 0-.9.5Z" />
    </svg>
  );
}

function PauseIcon() {
  return (
    <svg aria-hidden="true" width="12" height="12" viewBox="0 0 12 12">
      <rect x="2.5" y="1.5" width="2.6" height="9" rx=".8" />
      <rect x="6.9" y="1.5" width="2.6" height="9" rx=".8" />
    </svg>
  );
}

/**
 * The view of the « Quoi de neuf » window, after `docs/mockups/whats-new-window`: a card 640 px wide
 * with radius 16 (the window around it is transparent) holding the header (logo, title, ×), the
 * video of `video`'s release with its controls, the novelties of each version, newest first, under
 * a « Berth x.y.z » heading when there are several, and the footer. The notes come from the app's
 * own files; a version whose notes fail to load is left out, and so is the video. ×, « Continuer »
 * and Escape close the window through Rust, which remembers the version as seen. It wears the
 * « Transparence » glass as the settings window does.
 * @param props - The window's URL parameters: the `installed` version, the `versions` to show, newest first, and the `video` one, or `null`.
 */
export function WhatsNewWindow({ installed, versions, video }: { installed: string; versions: string[]; video: string | null }) {
  const snapshot = useSnapshot();
  useRootSurface(snapshot?.settings.surface);
  useRootTheme(snapshot?.settings.theme);
  useRootAccent(snapshot?.appearance.accent);
  useRootGlass(snapshot?.settings.worn.windows);
  useRootMotion(snapshot?.settings.motion);
  const glass = useGlassAnswer(POPUP_GLASS_EVENT, intents.popupGlass);
  // Read after `useRootMotion` has written the snapshot's level, so the video never starts once by mistake.
  const [autoplay, setAutoplay] = useState<boolean | null>(null);
  const motion = snapshot?.settings.motion;
  const ready = snapshot !== null;
  useLayoutEffect(() => {
    if (ready) setAutoplay(motionLevel() === "full");
  }, [ready, motion]);

  const [notes, setNotes] = useState<Map<string, Notes | null> | null>(null);
  const key = [...versions, video ?? ""].join(",");
  useEffect(() => {
    let live = true;
    const wanted = [...new Set(video ? [...versions, video] : versions)];
    void Promise.all(wanted.map(async (version) => [version, await loadNotes(version)] as const)).then(
      (loaded) => {
        if (live) setNotes(new Map(loaded));
      },
      (error: unknown) => {
        console.error("whats-new: the notes did not load", error);
        if (live) setNotes(new Map());
      },
    );
    return () => {
      live = false;
    };
  }, [key]); // eslint-disable-line react-hooks/exhaustive-deps -- `key` stands for `versions` and `video`
  // It listens to nothing Rust has to wait for: its address says what it shows.
  useWindowReady(ready && glass !== null && notes !== null, true);

  const card = useRef<HTMLDivElement>(null);
  useEffect(() => card.current?.focus(), []);
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key === "Escape") void intents.closeWhatsNew();
    };
    document.addEventListener("keydown", onKey);
    return () => document.removeEventListener("keydown", onKey);
  }, []);
  const close = () => void intents.closeWhatsNew();

  const shown = notes ? versions.map((version) => notes.get(version)).filter((n): n is Notes => !!n) : [];
  const film = video ? notes?.get(video) : null;

  return (
    <div className="berth-wn" ref={card} tabIndex={-1} data-glass={glass ? "on" : undefined}>
      <header className="berth-wn-head" data-tauri-drag-region>
        <Logo size={22} />
        <h1>Quoi de neuf dans Berth {installed}</h1>
        <button type="button" className="berth-wn-close" aria-label="Fermer" onClick={close}>
          <svg aria-hidden="true" width="12" height="12" viewBox="0 0 12 12">
            <path d="M2 2l8 8M10 2l-8 8" />
          </svg>
        </button>
      </header>
      <div className="berth-wn-body">
        {film?.video && autoplay !== null && <Video src={"/whats-new/" + film.video} poster={film.poster} autoplay={autoplay} />}
        <div className="berth-wn-list">
          {shown.map((release) => (
            <section key={release.version}>
              {shown.length > 1 && <h2>Berth {release.version}</h2>}
              {release.features.map((feature) => (
                <article key={feature.title}>
                  <h3>{feature.title}</h3>
                  <p>{feature.text}</p>
                </article>
              ))}
            </section>
          ))}
        </div>
      </div>
      <footer className="berth-wn-foot">
        <p>À revoir dans Réglages › À propos.</p>
        <button type="button" className="berth-wn-go" onClick={close}>
          Continuer
        </button>
      </footer>
    </div>
  );
}

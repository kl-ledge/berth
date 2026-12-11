import { BarItem, BarText, barCaption } from "../BarItem";
import type { MediaState } from "../snapshot";
import type { BarWidgetProps } from "../types";
import { PlayButton } from "./controls";

/**
 * The music widget in the top bar: the play/pause button, then « Titre · Artiste » cut
 * at 240 px; « Rien en lecture » without a media session.
 * @param props - The snapshot's media state, `null` when nothing plays.
 * @returns The bar item.
 */
export function MusicBar({ data }: BarWidgetProps<MediaState | null>) {
  if (!data) {
    return (
      <BarItem label="Musique">
        <PlayButton playing={false} enabled={false} px={20} icon={10} />
        <span style={barCaption}>Rien en lecture</span>
      </BarItem>
    );
  }
  const line = data.artist ? `${data.title} · ${data.artist}` : data.title;
  return (
    <BarItem label="Musique" title={line}>
      <PlayButton playing={data.playing} enabled px={20} icon={10} />
      <BarText text={line} maxWidth={240} />
    </BarItem>
  );
}

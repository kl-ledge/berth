import { useRef, useState } from "react";
import { imagePixels, pixelGrid } from "../../lib/pixels";
import { useDevicePixelRatio } from "../../lib/useDevicePixelRatio";
import { usePixelSnap } from "../../lib/usePixelSnap";

/** The side of a bar image in CSS pixels, before any scale. */
const IMAGE_SIZE = 16;

/** What a {@link PixelImage} needs. */
export interface PixelImageProps {
  /** The image, a data URL from Rust. */
  src: string;
  /**
   * The CSS `zoom` of the surface it is drawn on: the bar scale over 100 inside the bar,
   * 1 in a panel drawn outside the bar's zoom. Default 1.
   */
  zoom?: number | undefined;
}

/**
 * An application's 16 px image (a tray icon, the app in front), on whole device pixels.
 * An image whose own size suits the slot is shown one pixel for one: a tray icon comes at
 * the size its application picked for the screen (20 pixels at 125 %), and stretching it
 * to 22 for a bar at 110 % would blur it. Any other size is scaled to the slot's whole
 * pixels. The image moves by less than a pixel to start on one (`usePixelSnap`).
 * @param props - See {@link PixelImageProps}.
 * @returns The decorative image.
 */
export function PixelImage({ src, zoom = 1 }: PixelImageProps) {
  const scale = useDevicePixelRatio() * zoom;
  const [natural, setNatural] = useState({ src, width: 0 });
  const width = natural.src === src ? natural.width : 0;
  const side = imagePixels(width, pixelGrid(IMAGE_SIZE, scale).px) / scale;
  const img = useRef<HTMLImageElement>(null);
  usePixelSnap(img, (x, y) => {
    // A shift is in the zoomed surface's CSS pixels.
    if (img.current) img.current.style.transform = x || y ? `translate(${x / scale}px, ${y / scale}px)` : "";
  });
  return (
    <img
      ref={img}
      className="berth-bar-icon"
      src={src}
      alt=""
      draggable={false}
      style={{ width: side, height: side }}
      onLoad={(event) => setNatural({ src, width: event.currentTarget.naturalWidth })}
    />
  );
}

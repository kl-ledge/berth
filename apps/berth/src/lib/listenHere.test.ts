import { expect, test, vi } from "vitest";

const listen = vi.fn<(...args: unknown[]) => Promise<() => void>>(() => Promise.resolve(() => undefined));
vi.mock("@tauri-apps/api/event", () => ({ listen: (...args: unknown[]) => listen(...args) }));
vi.mock("@tauri-apps/api/webview", () => ({ getCurrentWebview: () => ({ label: "tile-7" }) }));

import { listenHere } from "./listenHere";

test("listens only to the events sent to this window", async () => {
  const handler = () => undefined;
  await listenHere("berth://tile-leaving", handler);
  expect(listen).toHaveBeenCalledWith("berth://tile-leaving", handler, { target: "tile-7" });
});

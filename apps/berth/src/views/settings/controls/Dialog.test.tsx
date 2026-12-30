// @vitest-environment jsdom
import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import { useState } from "react";
import { afterEach, expect, test, vi } from "vitest";
import { Dialog } from "./Dialog";

afterEach(cleanup);

const onClick = vi.fn();

function Host() {
  const [open, setOpen] = useState(false);
  return (
    <div className="berth-settings">
      <button type="button" onClick={() => setOpen(true)}>
        Ouvrir
      </button>
      {open && (
        <Dialog
          title="Désinstaller ?"
          actions={[{ label: "Annuler" }, { label: "Désinstaller", main: true, onClick }]}
          onClose={() => setOpen(false)}
        >
          <p>Son dossier est supprimé.</p>
        </Dialog>
      )}
    </div>
  );
}

const button = (name: string) => screen.getByRole("button", { name });
const open = () => {
  render(<Host />);
  button("Ouvrir").focus();
  fireEvent.click(button("Ouvrir"));
};

test("it is a modal dialog named by its title, with the focus on its first button", () => {
  open();
  const dialog = screen.getByRole("dialog", { name: "Désinstaller ?" });
  expect(dialog.getAttribute("aria-modal")).toBe("true");
  expect(screen.getByText("Son dossier est supprimé.")).toBeTruthy();
  expect(document.activeElement).toBe(button("Annuler"));
  expect(button("Désinstaller").className).toBe("berth-accent-button");
});

test("Tab stays inside", () => {
  open();
  const tab = (shiftKey: boolean) => fireEvent.keyDown(document.activeElement as Element, { key: "Tab", shiftKey });
  tab(false);
  expect(document.activeElement).toBe(button("Désinstaller"));
  tab(false);
  expect(document.activeElement).toBe(button("Annuler"));
  tab(true);
  expect(document.activeElement).toBe(button("Désinstaller"));
});

test("Escape closes it and gives the focus back", () => {
  open();
  fireEvent.keyDown(document.activeElement as Element, { key: "Escape" });
  expect(screen.queryByRole("dialog")).toBeNull();
  expect(document.activeElement).toBe(button("Ouvrir"));
  expect(onClick).not.toHaveBeenCalled();
});

test("a button acts, then closes", () => {
  open();
  fireEvent.click(button("Désinstaller"));
  expect(onClick).toHaveBeenCalledTimes(1);
  expect(screen.queryByRole("dialog")).toBeNull();
  expect(document.activeElement).toBe(button("Ouvrir"));
});

test("Tab does not stop on a disabled control", () => {
  render(
    <Dialog title="Installer" actions={[{ label: "Annuler" }, { label: "Installer" }]} onClose={() => undefined}>
      <button type="button" disabled>
        Parcourir
      </button>
      <input aria-label="Nom" disabled />
    </Dialog>,
  );
  const tab = (shiftKey: boolean) => fireEvent.keyDown(document.activeElement as Element, { key: "Tab", shiftKey });
  tab(false);
  expect(document.activeElement).toBe(button("Installer"));
  tab(false);
  expect(document.activeElement).toBe(button("Annuler"));
  tab(true);
  expect(document.activeElement).toBe(button("Installer"));
});

test("while an action runs the dialog stays, its buttons are disabled and the focus is inside", async () => {
  let end: () => void = () => undefined;
  const run = vi.fn(() => new Promise<void>((resolve) => (end = resolve)));
  const onClose = vi.fn();
  render(<Dialog title="Désinstaller ?" actions={[{ label: "Annuler" }, { label: "Désinstaller", main: true, onClick: run }]} onClose={onClose} />);
  button("Désinstaller").focus();
  fireEvent.click(button("Désinstaller"));
  fireEvent.click(button("Désinstaller"));
  fireEvent.click(button("Annuler"));
  fireEvent.keyDown(document.activeElement as Element, { key: "Escape" });
  expect(run).toHaveBeenCalledTimes(1);
  expect(onClose).not.toHaveBeenCalled();
  expect(button("Désinstaller").getAttribute("aria-disabled")).toBe("true");
  expect(document.activeElement).toBe(button("Désinstaller"));
  await act(async () => end());
  expect(onClose).toHaveBeenCalledTimes(1);
});

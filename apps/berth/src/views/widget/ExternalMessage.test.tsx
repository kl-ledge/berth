// @vitest-environment jsdom
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";
import { ExternalMessage } from "./ExternalMessage";

afterEach(cleanup);

test("the message shows a name, a line and one action", () => {
  const onAction = vi.fn();
  render(<ExternalMessage name="Mon essai" text="Ce widget a rencontré une erreur." action="Recharger" onAction={onAction} />);
  expect(screen.getByText("Mon essai").tagName).toBe("STRONG");
  expect(screen.getByText("Ce widget a rencontré une erreur.").tagName).toBe("P");
  fireEvent.click(screen.getByRole("button", { name: "Recharger" }));
  expect(onAction).toHaveBeenCalledTimes(1);
});

test("a disabled action does nothing", () => {
  const onAction = vi.fn();
  render(<ExternalMessage name="Widget indisponible" text="notes" action="Retirer" disabled onAction={onAction} />);
  const button = screen.getByRole("button", { name: "Retirer" });
  expect(button.getAttribute("aria-disabled")).toBe("true");
  fireEvent.click(button);
  expect(onAction).not.toHaveBeenCalled();
});

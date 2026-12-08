import { expect, test } from "vitest";
import { formatAltitude, formatDistance, formatSpeed, radarPoint, retryMinutes, routeLine } from "./format";

const NNBSP = " ";

test("altitude in metres with a French thousands space", () => {
  expect(formatAltitude(11300)).toBe(`11${NNBSP}300 m`);
  expect(formatAltitude(950)).toBe("950 m");
});

test("distance with one decimal and a comma", () => {
  expect(formatDistance(2.4)).toBe("2,4 km");
  expect(formatDistance(10)).toBe("10,0 km");
});

test("speed in km/h", () => {
  expect(formatSpeed(880)).toBe("880 km/h");
  expect(formatSpeed(1020)).toBe(`1${NNBSP}020 km/h`);
});

test("the route line is departure → arrival, else the airline, else nothing", () => {
  expect(routeLine({ origin: "Bruxelles", destination: "Londres", airline: "British Airways" })).toBe("Bruxelles → Londres");
  expect(routeLine({ origin: null, destination: null, airline: "easyJet" })).toBe("easyJet");
  expect(routeLine({ origin: "Bruxelles", destination: null, airline: null })).toBe("");
});

test("minutes before a retry, at least one", () => {
  const now = new Date(1_000_000);
  expect(retryMinutes(1_000_000 + 60_000, now)).toBe(1);
  expect(retryMinutes(1_000_000 + 61_000, now)).toBe(2);
  expect(retryMinutes(1_000_000 + 900_000, now)).toBe(15);
  expect(retryMinutes(0, now)).toBe(1);
});

test("the radar puts north up, east right, the radius on the edge", () => {
  const close = (p: { x: number; y: number }, x: number, y: number) => {
    expect(p.x).toBeCloseTo(x, 6);
    expect(p.y).toBeCloseTo(y, 6);
  };
  close(radarPoint(0, 10, 10, 50), 0, -50);
  close(radarPoint(90, 5, 10, 50), 25, 0);
  close(radarPoint(180, 10, 10, 50), 0, 50);
  close(radarPoint(270, 0, 10, 50), 0, 0);
  close(radarPoint(90, 20, 10, 50), 50, 0);
});

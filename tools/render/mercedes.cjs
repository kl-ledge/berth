// The Mercedes widget's views for the render tools, with the mockup's values (docs/mockups/berth-mercedes.html):
// EQA 250+, 72 %, 414 km at 100 %, 10,4 kW, full at 10:49, limit 100 (80 once done), program work.
// Times count back from the tools' fixed clock, 14:32 on 6 December 2026. Fake data only.
const ago = (minutes) => new Date(2026, 11, 6, 14, 32 - minutes, 0).getTime();
const km = (soc) => Math.round((414 * soc) / 100);

const car = (soc, charge, measured, more = {}) => ({
  state: "ready",
  car: "EQA 250+",
  soc,
  charge,
  powerKw: null,
  endTime: null,
  endDay: false,
  rangeKm: km(soc),
  limit: 100,
  program: "work",
  preheat: "off",
  preheatAvailable: true,
  measuredAt: ago(measured),
  fetchedAt: ago(measured),
  ...more,
});
const charging = (soc, more = {}) => car(soc, "charging", 2, { powerKw: 10.4, endTime: "10:49", ...more });

/** The `widgets.mercedes` entry per state name. */
const MERCEDES = {
  charging: charging(72),
  done: car(72, "done", 4, { limit: 80 }),
  unplugged: car(72, "unplugged", 3),
  stale: car(72, "unplugged", 180),
  low: car(15, "unplugged", 3),
  full: charging(100),
  unset: { state: "unset", car: "", preheatAvailable: false },
  waiting: { state: "waiting", car: "EQA 250+", preheatAvailable: false },
  unreachable: { state: "waiting", car: "EQA 250+", preheatAvailable: false, unreachable: true },
  reauth: { ...charging(72), state: "reauth" },
  "preheat-on": charging(72, { preheat: "on" }),
  "preheat-sending": charging(72, { preheat: "sending" }),
  "preheat-failed": charging(72, { preheat: "failed" }),
};

/** The settings' `mercedes` entry signed in, with the car of the mockup. */
const MERCEDES_SETTINGS = {
  email: "prenom@exemple.be",
  cars: [{ fin: "W1N0000000000000", name: "EQA 250+" }],
  car: "W1N0000000000000",
  session: "active",
};

module.exports = { MERCEDES, MERCEDES_SETTINGS };

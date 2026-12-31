/* global document, performance, setInterval */
// Shared by the three documents of the trial: counts a timer of one second, as each one sees it.

/** What the times of a timer say, in ms: how many, the longest wait, how many over 2 s, and the longest of each minute. */
function summary(times) {
  const minutes = [];
  let longest = 0;
  let late = 0;
  for (let i = 1; i < times.length; i += 1) {
    const gap = times[i] - times[i - 1];
    longest = Math.max(longest, gap);
    if (gap > 2000) late += 1;
    const minute = Math.floor((times[i] - times[0]) / 60000);
    minutes[minute] = Math.max(minutes[minute] ?? 0, Math.round(gap));
  }
  return { ticks: times.length, longest: Math.round(longest), late, minutes: Array.from(minutes, (gap) => gap ?? 0) };
}

/** Starts the timer; the function returned tells what it saw until now. */
// eslint-disable-next-line @typescript-eslint/no-unused-vars -- called by the three documents
function watch() {
  const begun = performance.now();
  const times = [begun];
  const states = [document.visibilityState];
  document.addEventListener("visibilitychange", () => states.push(document.visibilityState));
  setInterval(() => times.push(performance.now()), 1000);
  // The wait under way counts too: a timer that stopped has no last tick to tell it.
  return () => ({ ...summary([...times, performance.now()]), seconds: Math.round((performance.now() - begun) / 1000), states });
}

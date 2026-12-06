/**
 * Clock hand angles, in degrees clockwise from twelve o'clock.
 * @param now - The time to read.
 * @returns The hour hand (moves with the minutes) and the minute hand angles.
 */
export function handAngles(now: Date): { hour: number; minute: number } {
  const minutes = now.getMinutes();
  return { hour: (now.getHours() % 12) * 30 + minutes * 0.5, minute: minutes * 6 };
}

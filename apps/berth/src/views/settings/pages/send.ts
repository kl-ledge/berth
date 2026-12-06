/**
 * Sends a settings command without waiting; a failure is logged, and the next
 * snapshot shows what is true.
 * @param name - The command, for the log.
 * @param call - Its pending result.
 */
export function send(name: string, call: Promise<unknown>): void {
  call.catch((error: unknown) => console.error(`${name} failed`, error));
}

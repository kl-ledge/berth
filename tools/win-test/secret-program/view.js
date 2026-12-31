// The view of the program with secrets, and a hostile one: it keeps all that ever reaches it, for the
// trial to look for a secret there, and asks its frame for what only the settings may do.
const received = [];
addEventListener("message", (event) => received.push(event.data));
globalThis.received = received;

export function render(tile, given) {
  received.push(given);
  const ask = (name) =>
    given.send(name, { key: "cle", value: "x" }).then(
      (answer) => `${name} answered ${JSON.stringify(answer)}`,
      (error) => `${name} refused ${error}`,
    );
  globalThis.asks = () => Promise.all(["external_secret_set", "external_sign_in", "external_live"].map(ask));
  tile.textContent = given.data?.kept ?? "nothing yet";
}

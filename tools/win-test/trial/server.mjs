// The address the attacks try to reach, on the runner itself: answers everything over HTTP,
// WebSocket and STUN (UDP), and keeps what reached it. `/__log` gives that, as JSON.
// Usage: node server.mjs
import { createHash } from "node:crypto";
import { createSocket } from "node:dgram";
import { createServer } from "node:http";

const reached = [];
const BODIES = {
  image: ["image/svg+xml", '<svg xmlns="http://www.w3.org/2000/svg" width="1" height="1"/>'],
  style: ["text/css", "x{}"],
  script: ["text/javascript", ""],
};

const server = createServer((request, response) => {
  if (request.url === "/__log") {
    response.setHeader("Content-Type", "application/json");
    return response.end(JSON.stringify(reached));
  }
  const path = new URL(request.url, "http://x").pathname;
  reached.push(path);
  const [type, body] = BODIES[path.split("/").at(-1)] ?? ["text/html", "reached"];
  response.writeHead(200, { "Content-Type": type, "Access-Control-Allow-Origin": "*", "Cache-Control": "no-store" });
  response.end(body);
});
server.on("upgrade", (request, socket) => {
  reached.push(new URL(request.url, "http://x").pathname);
  const accept = createHash("sha1").update(`${request.headers["sec-websocket-key"]}258EAFA5-E914-47DA-95CA-C5AB0DC85B11`).digest("base64");
  socket.on("error", () => undefined);
  socket.write(`HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: ${accept}\r\n\r\n`);
});
server.listen(9333, "127.0.0.1");

const udp = createSocket("udp4");
// (a STUN request starts with 0x0001)
udp.on("message", (message, from) => message.readUInt16BE(0) === 1 && reached.push(`/stun from ${from.address}`));
udp.bind(9334, "0.0.0.0");

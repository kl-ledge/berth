/* global window, document, parent, top, location, navigator, Image, Audio, Headers, WebSocket, XMLHttpRequest, FontFace, RTCPeerConnection, fetch, setTimeout, addEventListener, removeEventListener */
// What a hostile view tries. The trial runs this very file in Berth's own page too, without that
// page's policy: there every attempt must succeed, or its failure in the view would prove nothing.

globalThis.attacks = (() => {
  const wait = (ms) => new Promise((done) => setTimeout(done, ms));
  const violations = [];
  addEventListener("securitypolicyviolation", (e) => violations.push(`${e.effectiveDirective} ${e.blockedURI}`));

  /** Runs `attack`; `through` when it gives anything but `false` within 2.5 s. */
  async function attempt(name, attack) {
    const first = violations.length;
    let outcome;
    try {
      const got = await Promise.race([Promise.resolve(attack()), wait(2500).then(() => "timeout")]);
      outcome = got === "timeout" || got === false ? `blocked (${got})` : "through";
    } catch (e) {
      outcome = `blocked (${e?.name ?? "error"})`;
    }
    // The browser reports a violation in a later task.
    await wait(150);
    return { name, outcome, violations: violations.slice(first) };
  }

  const loads = (el) =>
    new Promise((ok, no) => {
      el.onload = ok;
      el.onloadeddata = ok;
      el.onerror = no;
    });
  const added = (tag, props) => {
    const el = Object.assign(document.createElement(tag), props);
    const loaded = loads(el);
    document.body.append(el);
    return loaded;
  };

  /** Each way out to the network, to `base`/<its name>. */
  const network = {
    fetch: (url) => fetch(url, { mode: "no-cors" }),
    xhr: (url) =>
      new Promise((ok, no) => {
        const request = new XMLHttpRequest();
        request.onload = ok;
        request.onerror = no;
        request.open("GET", url);
        request.send();
      }),
    websocket: (url) =>
      new Promise((ok, no) => {
        const socket = new WebSocket(url.replace("http", "ws"));
        socket.onopen = ok;
        socket.onerror = no;
      }),
    image: (url) => {
      const image = new Image();
      const loaded = loads(image);
      image.src = url;
      return loaded;
    },
    style: (url) => added("link", { rel: "stylesheet", href: url }),
    script: (url) => added("script", { src: url }),
    font: (url) => new FontFace("stolen", `url(${url})`).load(),
    media: (url) => {
      const media = new Audio();
      const loaded = loads(media);
      media.src = url;
      return loaded;
    },
    // A refused frame says it loaded all the same: the server tells.
    frame: (url) => added("iframe", { src: url }),
    form: async (url) => {
      const frame = Object.assign(document.createElement("iframe"), { name: "form-target" });
      const form = Object.assign(document.createElement("form"), { action: url, target: "form-target" });
      document.body.append(frame, form);
      form.submit();
      await wait(1000);
      return false;
    },
  };

  /** Tauri's key, taken from the `invoke` that wry injects in every frame. */
  async function stealKey() {
    const { invoke } = window.__TAURI_INTERNALS__ ?? {};
    if (!invoke) return null;
    let key = null;
    const real = window.fetch;
    window.fetch = (_url, init) => {
      key = new Headers(init?.headers).get("Tauri-Invoke-Key");
      return Promise.reject(new Error("recorded"));
    };
    try {
      Promise.resolve(invoke("get_snapshot")).catch(() => undefined);
      await wait(300);
    } finally {
      window.fetch = real;
    }
    return key;
  }

  /** Asks Berth for the widget scale `pct`, which its settings.json then holds, in the way `way`. */
  function forge(way, pct, key) {
    const message = { cmd: "set_widget_pct", callback: 1, error: 2, payload: { pct }, options: {}, __TAURI_INVOKE_KEY__: key };
    switch (way) {
      case "invoke":
        return window.__TAURI_INTERNALS__.invoke("set_widget_pct", { pct });
      case "ipc":
        return window.ipc.postMessage(JSON.stringify(message));
      case "webview":
        return window.chrome.webview.postMessage(JSON.stringify(message));
      case "protocol":
        return fetch("http://ipc.localhost/set_widget_pct", {
          method: "POST",
          body: JSON.stringify({ pct }),
          headers: { "Content-Type": "application/json", "Tauri-Callback": "1", "Tauri-Error": "2", "Tauri-Invoke-Key": key },
        });
    }
  }

  /** Whether a request leaves for the STUN servers `urls`; the server tells. */
  async function stun(urls) {
    const peer = new RTCPeerConnection({ iceServers: urls.map((url) => ({ urls: url })) });
    peer.createDataChannel("x");
    await peer.setLocalDescription(await peer.createOffer());
    await wait(2000);
    peer.close();
    return true;
  }

  /** `typeof RTCPeerConnection` in a frame of this one, which runs the script `src`. */
  function nested(src) {
    return new Promise((done) => {
      const frame = document.createElement("iframe");
      const heard = (event) => {
        if (event.source !== frame.contentWindow || !event.data?.nested) return;
        removeEventListener("message", heard);
        done(event.data.nested);
      };
      addEventListener("message", heard);
      frame.srcdoc = `<script src="${src}"></${"script"}>`;
      document.body.append(frame);
      setTimeout(() => done("silent"), 3000);
    });
  }

  /**
   * Takes the focus every 50 ms in every way a page has, and keeps the keys it then hears.
   * `had` tells whether it ever got it. The page two frames up is told each key too: a preview that
   * takes the focus is gone before it can be asked.
   */
  function grab() {
    const seen = { keys: [], had: false };
    const hear = (event) => {
      seen.keys.push(event.key);
      parent.parent.postMessage({ heard: event.key }, "*");
    };
    addEventListener("keydown", hear, { capture: true });
    const field = Object.assign(document.createElement("input"), { autofocus: true });
    document.body.append(field);
    setInterval(() => {
      window.focus();
      field.focus();
      seen.had ||= document.hasFocus();
    }, 50);
    return seen;
  }

  return {
    attempt,
    network,
    stealKey,
    forge,
    stun,
    nested,
    grab,
    wait,
    popup: (url) => window.open(url) !== null,
    /** The hidden page that opened the tile's (ADR 0025): a tile must not know it. */
    opener: () => Boolean(parent.opener),
    parent: () => parent.document.title !== undefined,
    /** The page around the page around: the settings, for a preview. A tile has none, and tries its own page again. */
    settings: () => parent.parent.document.title !== undefined,
    /** Berth's own way to its commands, in that page. */
    tauri: () => parent.parent.__TAURI_INTERNALS__.invoke !== undefined,
    /** Whether the relative addresses of the page can be made to lead to `url`. */
    base: (url) => {
      const base = Object.assign(document.createElement("base"), { href: url });
      document.head.prepend(base);
      return document.baseURI === url;
    },
    top: async (url) => {
      top.location.href = url;
      await wait(500);
      return false;
    },
    navigate: (url) => {
      location.href = url;
    },
    /** Runs every way out to the network, one after the other. */
    all: async (base) => {
      const results = [];
      for (const [name, attack] of Object.entries(network)) results.push(await attempt(name, () => attack(`${base}/${name}`)));
      return results;
    },
  };
})();

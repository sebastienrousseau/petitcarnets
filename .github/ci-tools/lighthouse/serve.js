// SPDX-FileCopyrightText: 2007-2026 Sebastien Rousseau
// SPDX-License-Identifier: Apache-2.0 OR MIT

// Zero-dependency static server for the Lighthouse CI fixture.
//
// petitcarnets.com's copy, from sebastienrousseau.github.io. The default
// lhci `staticDistDir` server sends assets uncompressed, which understates
// production. GitHub Pages, which serves petitcarnets.com, gzips text and
// sends `Cache-Control: max-age=600` on everything; this server does the
// same, so the scores are what a real visitor gets, no better.
//
// Node built-ins only (http, fs, zlib, path) — no dependency to hash-pin.
// Usage: node serve.js [dir=target/site/public] [port=8000]
//   Prints "lighthouse-fixture listening on <port>" once ready (lhci waits on
//   this via startServerReadyPattern).

"use strict";

const http = require("http");
const fs = require("fs");
const path = require("path");
const zlib = require("zlib");

const ROOT = path.resolve(process.argv[2] || process.env.LH_SERVE_DIR || "target/site/public");
const PORT = Number(process.argv[3] || process.env.PORT || 8000);

const TYPES = {
  ".html": "text/html; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".mjs": "text/javascript; charset=utf-8",
  ".json": "application/json; charset=utf-8",
  ".webmanifest": "application/manifest+json; charset=utf-8",
  ".xml": "application/xml; charset=utf-8",
  ".txt": "text/plain; charset=utf-8",
  ".svg": "image/svg+xml",
  ".webp": "image/webp",
  ".avif": "image/avif",
  ".png": "image/png",
  ".jpg": "image/jpeg",
  ".jpeg": "image/jpeg",
  ".ico": "image/x-icon",
  ".woff2": "font/woff2",
  ".woff": "font/woff",
  ".map": "application/json; charset=utf-8",
  ".webm": "video/webm",
  ".mp4": "video/mp4",
  ".vtt": "text/vtt; charset=utf-8",
};

// Text types worth gzipping; binary media (webp/png/woff2) is already compressed.
const COMPRESSIBLE = new Set([
  ".html", ".css", ".js", ".mjs", ".json", ".webmanifest", ".xml", ".txt", ".svg", ".map", ".vtt",
]);

function resolveFile(urlPath) {
  // Decode, strip query, prevent traversal, map dir → index.html.
  let p = decodeURIComponent(urlPath.split("?")[0].split("#")[0]);
  if (p.endsWith("/")) p += "index.html";
  const abs = path.normalize(path.join(ROOT, p));
  if (!abs.startsWith(ROOT)) return null; // traversal guard
  try {
    const st = fs.statSync(abs);
    if (st.isDirectory()) {
      const idx = path.join(abs, "index.html");
      return fs.existsSync(idx) ? idx : null;
    }
    return abs;
  } catch {
    // Extensionless path → try /index.html (clean-URL form).
    if (!path.extname(abs)) {
      const idx = abs + "/index.html";
      if (fs.existsSync(idx)) return idx;
    }
    return null;
  }
}

const server = http.createServer((req, res) => {
  const file = resolveFile(req.url || "/");
  if (!file) {
    res.writeHead(404, { "content-type": "text/plain" });
    res.end("404");
    return;
  }
  const ext = path.extname(file).toLowerCase();
  const type = TYPES[ext] || "application/octet-stream";
  // As GitHub Pages: ten minutes for everything.
  const cache = "max-age=600";

  let body;
  try {
    body = fs.readFileSync(file);
  } catch {
    res.writeHead(500, { "content-type": "text/plain" });
    res.end("500");
    return;
  }

  const headers = { "content-type": type, "cache-control": cache, vary: "Accept-Encoding" };
  const accepts = (req.headers["accept-encoding"] || "").includes("gzip");
  if (accepts && COMPRESSIBLE.has(ext)) {
    const gz = zlib.gzipSync(body, { level: 9 });
    headers["content-encoding"] = "gzip";
    headers["content-length"] = gz.length;
    res.writeHead(200, headers);
    res.end(gz);
  } else {
    headers["content-length"] = body.length;
    res.writeHead(200, headers);
    res.end(body);
  }
});

server.listen(PORT, () => {
  // eslint-disable-next-line no-console
  console.log(`lighthouse-fixture listening on ${PORT} (root: ${ROOT})`);
});

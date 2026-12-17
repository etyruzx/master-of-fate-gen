// Post-build obfuscation for the website edition.
//
// Run this after `trunk build --release` (never via Trunk.toml hooks —
// those fire before the distribution is written). It hardens
// the two pieces of JavaScript the site ships:
//
//   1. dist/app.js          — the page's own logic: obfuscated with
//                             javascript-obfuscator (control-flow
//                             flattening, string-array encoding).
//   2. dist/*-web-*.js      — the wasm-bindgen glue: an ES module with
//                             exports, so it is minified and name-
//                             mangled with terser instead.
//
// The engine itself lives in the .wasm binary, already stripped and
// shrunk by wasm-opt; this hook covers everything readable beside it.

import { readdirSync, readFileSync, renameSync, writeFileSync } from "node:fs";
import { createHash } from "node:crypto";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { createRequire } from "node:module";

const here = dirname(fileURLToPath(import.meta.url));
const dist = join(here, "..", "dist");
const require = createRequire(import.meta.url);

const JavaScriptObfuscator = require("javascript-obfuscator");
const { minify } = require("terser");

const OBFUSCATOR_OPTIONS = {
  compact: true,
  controlFlowFlattening: true,
  controlFlowFlatteningThreshold: 0.7,
  identifierNamesGenerator: "hexadecimal",
  renameGlobals: false,
  selfDefending: false,
  stringArray: true,
  stringArrayCallsTransform: true,
  stringArrayEncoding: ["base64"],
  stringArrayThreshold: 1,
  transformObjectKeys: true,
  unicodeEscapeSequence: false,
  deadCodeInjection: false,
  debugProtection: false,
};

let processed = 0;
const rewritten = [];

for (const file of readdirSync(dist)) {
  if (!file.endsWith(".js")) continue;

  const path = join(dist, file);
  const source = readFileSync(path, "utf8");

  // The page script carries no import/export statements, but the
  // obfuscator's control-flow flattening and self-defending code can
  // break runtime behavior (requestAnimationFrame, matchMedia, etc.).
  // Use terser for both: it preserves semantics while still mangling names.
  const isGlue = file.includes("master-of-fate-web");
  const hardened = isGlue
    ? (await minify(source, { module: true, mangle: true, compress: true })).code
    : (await minify(source, { module: false, mangle: true, compress: true })).code;

  writeFileSync(path, hardened);
  rewritten.push({ file, code: hardened });
  processed += 1;
  console.log(`obfuscated ${file} (${source.length} -> ${hardened.length} bytes)`);
}

if (processed === 0) {
  console.warn("obfuscate hook: no JavaScript found in dist/");
}

// Trunk injects its live-reload client into every build — including
// release builds — with {{__TRUNK_ADDRESS__}} placeholders that are only
// substituted when the page is served by `trunk serve`. On static
// hosting the script is dead weight that spams the console with
// WebSocket errors, so strip it from the built index.html.
const indexPath = join(dist, "index.html");
let html = readFileSync(indexPath, "utf8");
const liveReload = /<script>"use strict";[\s\S]*?<\/script>/.exec(html);
if (liveReload && liveReload[0].includes("__TRUNK_ADDRESS__")) {
  console.log(
    `stripped trunk live-reload script (${liveReload[0].length} bytes) from index.html`
  );
  html = html.replace(liveReload[0], "");
}

// Trunk stamps asset links with SRI digests computed at build time —
// before this hook rewrites the JavaScript. Re-stamp the digests so the
// browser does not block the modified files on integrity mismatch.
for (const { file, code } of rewritten) {
  const digest = createHash("sha384").update(code).digest("base64");
  const integrityValue = `sha384-${digest}`;

  // Handle <link> tags with existing integrity (CSS, wasm glue modulepreload)
  const link = new RegExp(
    `(<link[^>]*href="\\.?/?${file.replace(/\./g, "\\.")}"[^>]*integrity=")sha384-[^"]*(")`
  );
  if (link.test(html)) {
    html = html.replace(link, `$1${integrityValue}$2`);
    console.log(`re-stamped integrity digest for ${file} (link)`);
  } else {
    // Handle <link> tags WITHOUT integrity (modulepreload for wasm glue)
    // Trunk adds integrity to modulepreload, but if it's missing we add it.
    const linkNoIntegrity = new RegExp(
      `(<link[^>]*rel="(modulepreload|preload)"[^>]*href="\\.?/?${file.replace(/\./g, "\\.")}"[^>]*)(?! integrity=")([^>]*>)`
    );
    if (linkNoIntegrity.test(html)) {
      html = html.replace(linkNoIntegrity, `$1 integrity="${integrityValue}"$3`);
      console.log(`stamped integrity digest for ${file} (link, no prior integrity)`);
    }
  }

  // Handle <script> tags (app.js — copied via copy-file, no SRI added by trunk)
  const script = new RegExp(
    `(<script[^>]*src="\\.?/?${file.replace(/\./g, "\\.")}"[^>]*)(?: integrity="sha384-[^"]*")?([^>]*>)`
  );
  if (script.test(html)) {
    html = html.replace(script, `$1 integrity="${integrityValue}"$2`);
    console.log(`stamped integrity digest for ${file} (script)`);
  }
}

// Trunk adds integrity to modulepreload/preload links for the .wasm binary,
// but browsers ignore SRI on those (crbug.com/981419) — strip to silence the warning.
// KEEP integrity on the wasm glue JS modulepreload (it's an ES module import).
const wasmGlueFile = rewritten.find(r => r.file.includes("master-of-fate-web") && r.file.endsWith(".js"))?.file;
const htmlBeforePreloadStrip = html;
html = html.replace(
  /<link rel="(modulepreload|preload)"([^>]*) integrity="sha384-[^"]*"([^>]*)>/g,
  (match, rel, before, after) => {
    if (wasmGlueFile && match.includes(wasmGlueFile)) {
      return match; // keep integrity on wasm glue modulepreload
    }
    return `<link rel="${rel}"${before}${after}>`;
  }
);
if (html !== htmlBeforePreloadStrip) {
  console.log("stripped integrity from modulepreload/preload links (wasm binary only)");
}

// app.js has no content hash in its name, so a cached copy from a previous
// deploy can be paired with the new index.html and fail the SRI check.
// Give it a content-hashed filename so every deploy gets a fresh URL.
const appEntry = rewritten.find((r) => r.file === "app.js");
if (appEntry) {
  const short = createHash("sha256").update(appEntry.code).digest("hex").slice(0, 16);
  const hashedName = `app-${short}.js`;
  renameSync(join(dist, "app.js"), join(dist, hashedName));
  html = html.replace(/(<script[^>]*src="\.?\/?)app\.js(")/, `$1${hashedName}$2`);
  console.log(`renamed app.js -> ${hashedName}`);
}

writeFileSync(indexPath, html);

// Precompression: generate .gz and .br for all text assets so hosts
// can serve them via Accept-Encoding negotiation (no runtime compression cost).
import { gzipSync, brotliCompressSync, constants } from "node:zlib";
const compressible = /\.(html|js|css|wasm|json|xml|txt|svg|map)$/;
for (const file of readdirSync(dist)) {
  if (!compressible.test(file)) continue;
  const path = join(dist, file);
  const source = readFileSync(path);
  // gzip (level 9)
  writeFileSync(`${path}.gz`, gzipSync(source, { level: constants.Z_BEST_COMPRESSION }));
  // brotli (quality 11, max compression)
  writeFileSync(`${path}.br`, brotliCompressSync(source, { params: { [constants.BROTLI_PARAM_QUALITY]: 11 } }));
  console.log(`precompressed ${file} (gz: ${gzipSync(source).length}B, br: ${brotliCompressSync(source).length}B)`);
}

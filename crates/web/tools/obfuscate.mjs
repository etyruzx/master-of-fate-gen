// Post-build obfuscation for the website edition.
//
// Trunk calls this hook after the distribution is assembled. It hardens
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

import { readdirSync, readFileSync, writeFileSync } from "node:fs";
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
  selfDefending: true,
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

for (const file of readdirSync(dist)) {
  if (!file.endsWith(".js")) continue;

  const path = join(dist, file);
  const source = readFileSync(path, "utf8");

  // The page script carries no import/export statements, so it survives
  // full obfuscation; the wasm-bindgen glue is an ES module and only
  // tolerates minification.
  const isGlue = file.includes("master-of-fate-web");
  const hardened = isGlue
    ? (await minify(source, { module: true, mangle: true, compress: true })).code
    : JavaScriptObfuscator.obfuscate(source, OBFUSCATOR_OPTIONS).getObfuscatedCode();

  writeFileSync(path, hardened);
  processed += 1;
  console.log(`obfuscated ${file} (${source.length} -> ${hardened.length} bytes)`);
}

if (processed === 0) {
  console.warn("obfuscate hook: no JavaScript found in dist/");
}

// Runs the wasm32 icon probe in Node and prints its catalogue fingerprint.
// Usage: node icon_wasm_probe.mjs <icon_wasm_probe.wasm> [expected-hex]
import { readFileSync } from "node:fs";

const [file, expected] = process.argv.slice(2);
const module = await WebAssembly.compile(readFileSync(file));
// The probe never calls the browser; any import it links stays a trap.
const imports = {};
for (const { module: m, name, kind } of WebAssembly.Module.imports(module)) {
  if (kind !== "function") throw new Error(`unexpected ${kind} import ${m}.${name}`);
  (imports[m] ??= {})[name] = () => {
    throw new Error(`probe called ${m}.${name}`);
  };
}
const { exports } = await WebAssembly.instantiate(module, imports);
const hex = BigInt.asUintN(64, exports.icon_fingerprint()).toString(16).padStart(16, "0");
console.log(`icons ${exports.icon_count()} fingerprint ${hex}`);
if (expected && expected !== hex) {
  console.error(`expected ${expected}`);
  process.exit(1);
}

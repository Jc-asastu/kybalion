// Does the WebAssembly packed in docs/hermetic.js give the known answers?
//
//   node playground/check.mjs

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const read = (path) => readFileSync(new URL(path, import.meta.url), "utf8");
const hermetic = await new Function(`${read("../docs/hermetic.js")}; return hermeticReady;`)();
const bytes = (hex) => Uint8Array.from(Buffer.from(hex, "hex"));

let checked = 0;
for (const line of read("../tests/kat.txt").trim().split("\n")) {
  if (line.startsWith("#")) continue;
  const [name, ...fields] = line.split(" ").map((field) => (field === "-" ? "" : field));
  if (name === "hash") {
    const [message, digest] = fields;
    assert.equal(hermetic.hash(bytes(message)), digest);
  } else {
    const [key, intent, nonce, plaintext, ciphertext, tag] = fields;
    const sealed = hermetic.seal(bytes(key), bytes(intent), nonce, bytes(plaintext));
    assert.equal(sealed, ciphertext + tag);
    const opened = hermetic.open(bytes(key), bytes(intent), nonce, sealed);
    assert.equal(Buffer.from(opened).toString("hex"), plaintext);
  }
  checked += 1;
}
assert.equal(checked, 25);
console.log(`docs/hermetic.js matches ${checked} known answers`);

// Puts dist/ into dist/ui.wasm: a WebAssembly file without any code, only sections. nginr
// checks it like every other plugin and hands the files to browsers.
import { readFileSync, readdirSync, writeFileSync } from "node:fs";

const { version } = JSON.parse(readFileSync("package.json"));
const number = (n) => {
  const out = [];
  do {
    out.push((n & 127) | (n > 127 ? 128 : 0));
    n >>>= 7;
  } while (n);
  return Buffer.from(out);
};
const section = (name, data) => {
  const title = Buffer.from(name);
  const body = Buffer.concat([number(title.length), title, data]);
  return Buffer.concat([Buffer.from([0]), number(body.length), body]);
};
const about = { api: 1, name: "ui", version, about: "Web interface for sites and AI", hosts: [] };
const files = readdirSync("dist").filter((f) => !f.endsWith(".wasm")).sort();
const all = [
  Buffer.from([0, 97, 115, 109, 1, 0, 0, 0]),
  section("nginr", Buffer.from(JSON.stringify(about))),
  ...files.map((f) => section(`page:${f}`, readFileSync(`dist/${f}`))),
];
writeFileSync("dist/ui.wasm", Buffer.concat(all));
console.log(files.join(" "), Buffer.concat(all).length, "bytes");

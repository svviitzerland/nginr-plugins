// A QR code of one size, which is all that a login needs: version 6 with error correction L,
// 41 by 41, for up to 134 bytes. See ISO/IEC 18004.

const SIZE = 41;
const DATA = 136; // in two blocks
const FIX = 18; // per block

const exp = new Uint8Array(510);
const log = new Uint8Array(256);
for (let i = 0, x = 1; i < 255; i++) {
  exp[i] = exp[i + 255] = x;
  log[x] = i;
  x = (x << 1) ^ (x > 127 ? 0x11d : 0);
}

/** What corrects errors in `block`: the rest of a division by the generator (Reed-Solomon). */
function fix(block) {
  let g = [1];
  for (let i = 0; i < FIX; i++) {
    const next = [...g, 0];
    g.forEach((c, j) => (next[j + 1] ^= c && exp[log[c] + i]));
    g = next;
  }
  const rest = [...block, ...Array(FIX).fill(0)];
  for (let i = 0; i < block.length; i++) {
    const f = rest[i];
    if (f) g.forEach((c, j) => (rest[i + j] ^= exp[log[c] + log[f]]));
  }
  return rest.slice(block.length);
}

/** The dark squares as the path of an SVG with a side of 41. Empty if the text is too long. */
export function qr(text) {
  const bytes = [...new TextEncoder().encode(text)];
  if (bytes.length > DATA - 2) return "";
  let bits = "0100" + bytes.length.toString(2).padStart(8, "0");
  for (const b of bytes) bits += b.toString(2).padStart(8, "0");
  bits += "0000";
  const data = bits.match(/.{8}/g).map((b) => parseInt(b, 2));
  for (let i = 0; data.length < DATA; i++) data.push(i % 2 ? 0x11 : 0xec);
  const blocks = [data.slice(0, DATA / 2), data.slice(DATA / 2)];
  const all = [];
  for (const part of [blocks, blocks.map(fix)]) part[0].forEach((_, i) => all.push(part[0][i], part[1][i]));

  // null: still free
  const grid = Array.from({ length: SIZE }, () => Array(SIZE).fill(null));
  const put = (x, y, v) => x >= 0 && y >= 0 && x < SIZE && y < SIZE && (grid[y][x] = v);
  const rings = (cx, cy, r, light) => {
    for (let y = -r; y <= r; y++)
      for (let x = -r; x <= r; x++) {
        const d = Math.max(Math.abs(x), Math.abs(y));
        put(cx + x, cy + y, !light.includes(d));
      }
  };
  for (let i = 0; i < SIZE; i++) grid[6][i] = grid[i][6] = i % 2 === 0;
  for (const [x, y] of [[3, 3], [SIZE - 4, 3], [3, SIZE - 4]]) rings(x, y, 4, [2, 4]);
  rings(34, 34, 2, [1]);
  // correction L and mask 0, already with its own correction
  const kind = 0b111011111000100;
  for (let i = 0; i < 15; i++) {
    const v = ((kind >> i) & 1) === 1;
    put(8, i < 6 ? i : i < 8 ? i + 1 : SIZE - 15 + i, v);
    put(i < 8 ? SIZE - 1 - i : i < 9 ? 7 : 14 - i, 8, v);
  }
  put(8, SIZE - 8, true);

  const stream = all.map((b) => b.toString(2).padStart(8, "0")).join("");
  let at = 0;
  let up = true;
  for (let right = SIZE - 1; right > 0; right -= 2) {
    if (right === 6) right = 5;
    for (let i = 0; i < SIZE; i++) {
      const y = up ? SIZE - 1 - i : i;
      for (const x of [right, right - 1])
        if (grid[y][x] === null) grid[y][x] = (stream[at++] === "1") !== ((x + y) % 2 === 0);
    }
    up = !up;
  }
  return grid.flatMap((row, y) => row.map((v, x) => (v ? `M${x} ${y}h1v1h-1z` : ""))).join("");
}

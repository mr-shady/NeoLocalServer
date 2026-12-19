import fs from 'fs';
import path from 'path';
import zlib from 'zlib';

const outDir = 'd:/Programs/NeoLocalServer/src-tauri/icons';
const docsDir = 'd:/Programs/NeoLocalServer/docs';
fs.mkdirSync(outDir, { recursive: true });
fs.mkdirSync(docsDir, { recursive: true });

function crc32(buf) {
  let c = 0xffffffff;
  for (let i = 0; i < buf.length; i++) {
    c ^= buf[i];
    for (let j = 0; j < 8; j++) {
      c = (c >>> 1) ^ (c & 1 ? 0xedb88320 : 0);
    }
  }
  return (c ^ 0xffffffff) >>> 0;
}

function chunk(type, data) {
  const len = Buffer.alloc(4);
  len.writeUInt32BE(data.length, 0);
  const typeBuf = Buffer.from(type, 'ascii');
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(Buffer.concat([typeBuf, data])), 0);
  return Buffer.concat([len, typeBuf, data, crc]);
}

function encodePng(size, drawPixel) {
  const raw = Buffer.alloc(size * (size * 4 + 1));
  for (let y = 0; y < size; y++) {
    const rowStart = y * (size * 4 + 1);
    raw[rowStart] = 0;
    for (let x = 0; x < size; x++) {
      const [r, g, b, a] = drawPixel(x, y, size);
      const off = rowStart + 1 + x * 4;
      raw[off] = r;
      raw[off + 1] = g;
      raw[off + 2] = b;
      raw[off + 3] = a;
    }
  }
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(size, 0);
  ihdr.writeUInt32BE(size, 4);
  ihdr[8] = 8;
  ihdr[9] = 6;
  const sig = Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]);
  return Buffer.concat([
    sig,
    chunk('IHDR', ihdr),
    chunk('IDAT', zlib.deflateSync(raw, { level: 9 })),
    chunk('IEND', Buffer.alloc(0)),
  ]);
}

function roundedRectDist(px, py, cx, cy, hw, hh, r) {
  const dx = Math.abs(px - cx) - hw + r;
  const dy = Math.abs(py - cy) - hh + r;
  return Math.hypot(Math.max(dx, 0), Math.max(dy, 0)) + Math.min(Math.max(dx, dy), 0) - r;
}

function distToSegment(px, py, x1, y1, x2, y2) {
  const dx = x2 - x1;
  const dy = y2 - y1;
  const t = Math.max(0, Math.min(1, ((px - x1) * dx + (py - y1) * dy) / (dx * dx + dy * dy)));
  return Math.hypot(px - (x1 + t * dx), py - (y1 + t * dy));
}

function blend(bg, fg, alpha) {
  const a = Math.max(0, Math.min(1, alpha));
  return [
    bg[0] * (1 - a) + fg[0] * a,
    bg[1] * (1 - a) + fg[1] * a,
    bg[2] * (1 - a) + fg[2] * a,
  ];
}

// Distinct local server emblem: slate-emerald badge, stacked server rack blades + LEDs, mint-white geometric N
function drawIcon(x, y, size) {
  const u = (x + 0.5) / size;
  const v = (y + 0.5) / size;
  const dOuter = roundedRectDist(u, v, 0.5, 0.5, 0.45, 0.45, 0.21);
  if (dOuter > 0.012) return [0, 0, 0, 0];
  const aa = Math.max(0, Math.min(1, (0.012 - dOuter) / 0.024));

  // Deep slate-emerald radial-tinted background
  const distCenter = Math.hypot(u - 0.5, v - 0.34);
  const glow = Math.max(0, 1 - distCenter * 1.45);
  let col = [
    7 + v * 6 + glow * 8,
    24 + (1 - v) * 18 + glow * 26,
    22 + (1 - v) * 14 + glow * 18,
  ];

  // Crisp emerald rim border
  if (dOuter > -0.028) {
    const rimA = Math.max(0, Math.min(1, (dOuter + 0.028) / 0.028));
    col = blend(col, [16, 185, 129], rimA * (0.45 + 0.35 * (1 - v)));
  }

  // Two stacked horizontal server rack blades at the bottom
  const blade1 = roundedRectDist(u, v, 0.5, 0.655, 0.31, 0.068, 0.028);
  const blade2 = roundedRectDist(u, v, 0.5, 0.805, 0.31, 0.068, 0.028);

  const drawBlade = (d, cy, ledColor1, ledColor2) => {
    if (d < 0.01) {
      const ba = Math.max(0, Math.min(1, (0.008 - d) / 0.016));
      col = blend(col, [15, 42, 37], ba);
      if (d > -0.014) {
        const edgeA = Math.max(0, Math.min(1, (d + 0.014) / 0.014));
        col = blend(col, [52, 211, 153], edgeA * 0.55);
      }
      // Vent slots on the right side of each blade
      for (const sx of [0.56, 0.64, 0.72]) {
        const dSlot = roundedRectDist(u, v, sx, cy, 0.022, 0.014, 0.007);
        if (dSlot < 0.006) {
          col = blend(col, [6, 16, 15], Math.max(0, (0.005 - dSlot) / 0.01));
        }
      }
      // Status LEDs on the left side
      const dLed1 = Math.hypot(u - 0.27, v - cy);
      if (dLed1 < 0.028) {
        col = blend(col, ledColor1, Math.max(0, (0.028 - dLed1) / 0.014));
      }
      const dLed2 = Math.hypot(u - 0.35, v - cy);
      if (dLed2 < 0.022) {
        col = blend(col, ledColor2, Math.max(0, (0.022 - dLed2) / 0.012));
      }
    }
  };

  drawBlade(blade1, 0.655, [52, 211, 153], [16, 185, 129]);
  drawBlade(blade2, 0.805, [251, 191, 36], [52, 211, 153]);

  // Subtle glow halo behind the N monogram
  const stroke = 0.056;
  const dLeft = distToSegment(u, v, 0.32, 0.50, 0.32, 0.19);
  const dDiag = distToSegment(u, v, 0.32, 0.19, 0.68, 0.50);
  const dRight = distToSegment(u, v, 0.68, 0.50, 0.68, 0.19);
  const dN = Math.min(dLeft, dDiag, dRight);

  if (dN < stroke + 0.06) {
    const haloA = Math.max(0, 1 - (dN - stroke) / 0.06) * 0.28;
    col = blend(col, [16, 185, 129], haloA);
  }

  // Geometric mint-to-white N monogram representing NeoLocalServer core
  if (dN < stroke + 0.012) {
    const nAlpha = Math.max(0, Math.min(1, (stroke + 0.01 - dN) / 0.022));
    const t = Math.max(0, Math.min(1, (v - 0.15) / 0.38));
    const nCol = [
      236 * (1 - t) + 52 * t,
      253 * (1 - t) + 211 * t,
      245 * (1 - t) + 153 * t,
    ];
    col = blend(col, nCol, nAlpha);
  }

  return [
    Math.round(Math.min(255, Math.max(0, col[0]))),
    Math.round(Math.min(255, Math.max(0, col[1]))),
    Math.round(Math.min(255, Math.max(0, col[2]))),
    Math.round(aa * 255),
  ];
}

function buildIco(entries) {
  const header = Buffer.alloc(6);
  header.writeUInt16LE(0, 0);
  header.writeUInt16LE(1, 2);
  header.writeUInt16LE(entries.length, 4);
  let offset = 6 + entries.length * 16;
  const dirs = [];
  const datas = [];
  for (const { size, png } of entries) {
    const entry = Buffer.alloc(16);
    entry[0] = size >= 256 ? 0 : size;
    entry[1] = size >= 256 ? 0 : size;
    entry.writeUInt16LE(1, 4);
    entry.writeUInt16LE(32, 6);
    entry.writeUInt32LE(png.length, 8);
    entry.writeUInt32LE(offset, 12);
    offset += png.length;
    dirs.push(entry);
    datas.push(png);
  }
  return Buffer.concat([header, ...dirs, ...datas]);
}

const p16 = encodePng(16, drawIcon);
const p32 = encodePng(32, drawIcon);
const p48 = encodePng(48, drawIcon);
const p128 = encodePng(128, drawIcon);
const p256 = encodePng(256, drawIcon);

fs.writeFileSync(path.join(outDir, '32x32.png'), p32);
fs.writeFileSync(path.join(outDir, '128x128.png'), p128);
fs.writeFileSync(path.join(outDir, 'icon.png'), p256);
fs.writeFileSync(
  path.join(outDir, 'icon.ico'),
  buildIco([
    { size: 16, png: p16 },
    { size: 32, png: p32 },
    { size: 48, png: p48 },
    { size: 256, png: p256 },
  ])
);

const svgIcon = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128" fill="none">
  <defs>
    <linearGradient id="bg" x1="0" y1="0" x2="128" y2="128" gradientUnits="userSpaceOnUse">
      <stop offset="0%" stop-color="#0d2b24"/>
      <stop offset="100%" stop-color="#071a17"/>
    </linearGradient>
    <linearGradient id="nGrad" x1="40" y1="20" x2="88" y2="66" gradientUnits="userSpaceOnUse">
      <stop offset="0%" stop-color="#ecfdf5"/>
      <stop offset="100%" stop-color="#34d399"/>
    </linearGradient>
  </defs>
  <rect x="6" y="6" width="116" height="116" rx="26" fill="url(#bg)" stroke="#10b981" stroke-opacity="0.6" stroke-width="3.5"/>
  <path d="M40 62V24L88 62V24" stroke="url(#nGrad)" stroke-width="13" stroke-linecap="round" stroke-linejoin="round"/>
  <rect x="24" y="76" width="80" height="16" rx="5" fill="#0f2a25" stroke="#34d399" stroke-opacity="0.55" stroke-width="2"/>
  <circle cx="35" cy="84" r="3.5" fill="#34d399"/>
  <circle cx="46" cy="84" r="2.8" fill="#10b981"/>
  <rect x="70" y="82" width="8" height="4" rx="2" fill="#06100f"/>
  <rect x="82" y="82" width="8" height="4" rx="2" fill="#06100f"/>
  <rect x="94" y="82" width="8" height="4" rx="2" fill="#06100f"/>
  <rect x="24" y="96" width="80" height="16" rx="5" fill="#0f2a25" stroke="#34d399" stroke-opacity="0.55" stroke-width="2"/>
  <circle cx="35" cy="104" r="3.5" fill="#fbbf24"/>
  <circle cx="46" cy="104" r="2.8" fill="#34d399"/>
  <rect x="70" y="102" width="8" height="4" rx="2" fill="#06100f"/>
  <rect x="82" y="102" width="8" height="4" rx="2" fill="#06100f"/>
  <rect x="94" y="102" width="8" height="4" rx="2" fill="#06100f"/>
</svg>
`;
fs.writeFileSync(path.join(docsDir, 'favicon.svg'), svgIcon);
fs.writeFileSync(path.join(docsDir, 'icon.svg'), svgIcon);
console.log('Generated new emerald server-rack N icons in', outDir, 'and', docsDir);

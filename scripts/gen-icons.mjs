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

function clamp01(v) {
  return Math.max(0, Math.min(1, v));
}

function blend(bg, fg, alpha) {
  const a = clamp01(alpha);
  return [
    bg[0] * (1 - a) + fg[0] * a,
    bg[1] * (1 - a) + fg[1] * a,
    bg[2] * (1 - a) + fg[2] * a,
  ];
}

function sdRoundedBox(px, py, cx, cy, hw, hh, r) {
  const dx = Math.abs(px - cx) - hw + r;
  const dy = Math.abs(py - cy) - hh + r;
  return Math.hypot(Math.max(dx, 0), Math.max(dy, 0)) + Math.min(Math.max(dx, dy), 0) - r;
}

function sdSegment(px, py, x1, y1, x2, y2) {
  const dx = x2 - x1;
  const dy = y2 - y1;
  const t = clamp01(((px - x1) * dx + (py - y1) * dy) / (dx * dx + dy * dy));
  return Math.hypot(px - (x1 + t * dx), py - (y1 + t * dy));
}

// Architectural Server Prism icon:
// - Deep obsidian-graphite chassis with titanium hairline bezel
// - Two machined brushed-titanium vertical server monolith pillars with micro rack vents
// - Recessed electric-cobalt fiber-optic diagonal bus linking top-left to bottom-right
//   (reads as sleek server hardware first, subtle negative-space "N" on second glance)
// - Pinpoint warm amber telemetry LED at bottom-left rack edge
function sampleIcon(u, v) {
  const dOuter = sdRoundedBox(u, v, 0.5, 0.5, 0.455, 0.455, 0.215);
  if (dOuter > 0.0) return [0, 0, 0, 0];

  // Chassis radial obsidian-graphite gradient
  const dSpot = Math.hypot(u - 0.48, v - 0.28);
  const spot = Math.max(0, 1 - dSpot * 1.45);
  let col = [
    10 + v * 6 + spot * 10,
    13 + v * 8 + spot * 14,
    22 + v * 12 + spot * 28,
  ];

  // Subtle internal machined bevel lines (top sheen + perimeter hairline)
  if (dOuter > -0.022) {
    const rim = clamp01((dOuter + 0.022) / 0.022);
    const topSheen = Math.pow(clamp01(1 - v * 1.3), 1.4);
    col = blend(col, [148, 163, 184], rim * (0.28 + 0.42 * topSheen));
  }
  const dInnerPlate = sdRoundedBox(u, v, 0.5, 0.5, 0.415, 0.415, 0.18);
  if (dInnerPlate < 0 && dInnerPlate > -0.008) {
    col = blend(col, [255, 255, 255], 0.05);
  }

  // Ambient cobalt light pool behind the diagonal fiber bus
  const dBus = sdSegment(u, v, 0.34, 0.31, 0.66, 0.69);
  if (dBus < 0.22) {
    const glow = Math.pow(clamp01(1 - dBus / 0.22), 2.1) * 0.45;
    col = blend(col, [59, 130, 246], glow);
  }

  // Subtle chassis shadow behind monoliths
  const dLeftSh = sdRoundedBox(u, v + 0.018, 0.295, 0.50, 0.095, 0.278, 0.048);
  const dRightSh = sdRoundedBox(u, v + 0.018, 0.705, 0.50, 0.095, 0.278, 0.048);
  if (dLeftSh < 0 || dRightSh < 0) {
    col = blend(col, [3, 5, 10], 0.5);
  }

  // Diagonal electric-cobalt fiber-optic light bus (recessed cleanly between the two monoliths)
  if (dBus < 0.056) {
    const t = clamp01((v - 0.29) / 0.42);
    const busCol = [
      96 * (1 - t) + 37 * t,
      165 * (1 - t) + 99 * t,
      250 * (1 - t) + 235 * t,
    ];
    col = blend(col, busCol, 1.0);
    if (dBus < 0.016) {
      col = blend(col, [219, 234, 254], clamp01((0.016 - dBus) / 0.016) * 0.88);
    }
  }

  // Helper to paint brushed titanium server monolith pillar
  const drawPillar = (cx, isLeft) => {
    const d = sdRoundedBox(u, v, cx, 0.50, 0.092, 0.275, 0.046);
    if (d >= 0) return;
    // Smooth vertical brushed titanium sheen
    const grad = clamp01((v - 0.225) / 0.55);
    const horiz = clamp01(1 - Math.abs(u - cx) / 0.092);
    let pCol = [
      238 - grad * 74 + horiz * 10,
      242 - grad * 68 + horiz * 10,
      249 - grad * 54 + horiz * 8,
    ];
    // Smooth top specular edge falloff (no hard seam at v=0.5)
    if (d > -0.014) {
      const topFade = Math.pow(clamp01(1 - grad), 1.6);
      pCol = blend(pCol, [255, 255, 255], topFade * 0.55);
    }
    // Micro rack vent slots inside each pillar
    const slots = [0.33, 0.41, 0.49, 0.57];
    for (const sy of slots) {
      const ds = sdRoundedBox(u, v, cx, sy, 0.048, 0.014, 0.006);
      if (ds < 0) {
        pCol = [15, 23, 42];
        if (Math.abs(v - (sy + 0.01)) < 0.004) {
          pCol = [51, 65, 85];
        }
      }
    }
    if (isLeft) {
      const dAmberHalo = Math.hypot(u - cx, v - 0.688);
      if (dAmberHalo < 0.058) {
        pCol = blend(pCol, [245, 158, 11], Math.pow(clamp01(1 - dAmberHalo / 0.058), 2) * 0.55);
      }
      const dAmber = Math.hypot(u - cx, v - 0.688);
      if (dAmber < 0.025) pCol = [251, 191, 36];
      if (dAmber < 0.011) pCol = [254, 243, 199];
    } else {
      const dBlueHalo = Math.hypot(u - cx, v - 0.688);
      if (dBlueHalo < 0.058) {
        pCol = blend(pCol, [59, 130, 246], Math.pow(clamp01(1 - dBlueHalo / 0.058), 2) * 0.6);
      }
      const dBlue = Math.hypot(u - cx, v - 0.688);
      if (dBlue < 0.025) pCol = [59, 130, 246];
      if (dBlue < 0.011) pCol = [219, 234, 254];
    }
    col = pCol;
  };

  drawPillar(0.295, true);
  drawPillar(0.705, false);

  return [col[0], col[1], col[2], 255];
}

// 4x4 supersampling for crisp edges even at 16px / 32px tray size
function encodePng(size) {
  const ss = size <= 48 ? 4 : 2;
  const raw = Buffer.alloc(size * (size * 4 + 1));
  for (let y = 0; y < size; y++) {
    const rowStart = y * (size * 4 + 1);
    raw[rowStart] = 0;
    for (let x = 0; x < size; x++) {
      let r = 0, g = 0, b = 0, a = 0;
      for (let sy = 0; sy < ss; sy++) {
        for (let sx = 0; sx < ss; sx++) {
          const u = (x + (sx + 0.5) / ss) / size;
          const v = (y + (sy + 0.5) / ss) / size;
          const [sr, sg, sb, sa] = sampleIcon(u, v);
          const wa = sa / 255;
          r += sr * wa;
          g += sg * wa;
          b += sb * wa;
          a += sa;
        }
      }
      const n = ss * ss;
      const aa = a / n;
      const off = rowStart + 1 + x * 4;
      if (aa > 0.5) {
        const inv = 255 / (aa * n);
        raw[off] = Math.round(Math.min(255, Math.max(0, r * inv)));
        raw[off + 1] = Math.round(Math.min(255, Math.max(0, g * inv)));
        raw[off + 2] = Math.round(Math.min(255, Math.max(0, b * inv)));
        raw[off + 3] = Math.round(Math.min(255, Math.max(0, aa)));
      } else {
        raw[off] = raw[off + 1] = raw[off + 2] = raw[off + 3] = 0;
      }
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

const p16 = encodePng(16);
const p32 = encodePng(32);
const p48 = encodePng(48);
const p128 = encodePng(128);
const p256 = encodePng(256);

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
    <linearGradient id="chassis" x1="0" y1="0" x2="128" y2="128" gradientUnits="userSpaceOnUse">
      <stop offset="0%" stop-color="#171e30"/>
      <stop offset="100%" stop-color="#0a0d16"/>
    </linearGradient>
    <linearGradient id="bezel" x1="16" y1="6" x2="112" y2="122" gradientUnits="userSpaceOnUse">
      <stop offset="0%" stop-color="#cbd5e1" stop-opacity="0.65"/>
      <stop offset="50%" stop-color="#64748b" stop-opacity="0.22"/>
      <stop offset="100%" stop-color="#3b82f6" stop-opacity="0.3"/>
    </linearGradient>
    <linearGradient id="pillar" x1="0" y1="28" x2="0" y2="100" gradientUnits="userSpaceOnUse">
      <stop offset="0%" stop-color="#f1f5f9"/>
      <stop offset="100%" stop-color="#94a3b8"/>
    </linearGradient>
    <linearGradient id="bus" x1="42" y1="32" x2="86" y2="96" gradientUnits="userSpaceOnUse">
      <stop offset="0%" stop-color="#60a5fa"/>
      <stop offset="100%" stop-color="#2563eb"/>
    </linearGradient>
    <filter id="glow" x="-30%" y="-30%" width="160%" height="160%">
      <feGaussianBlur stdDeviation="5" result="b"/>
      <feMerge><feMergeNode in="b"/><feMergeNode in="SourceGraphic"/></feMerge>
    </filter>
  </defs>
  <rect x="6" y="6" width="116" height="116" rx="27" fill="url(#chassis)" stroke="url(#bezel)" stroke-width="2.5"/>
  <path d="M43 34 L85 94" stroke="url(#bus)" stroke-width="15" stroke-linecap="round" filter="url(#glow)"/>
  <path d="M43 34 L85 94" stroke="#dbeafe" stroke-width="3.5" stroke-linecap="round" stroke-opacity="0.85"/>
  <rect x="27" y="29" width="23" height="70" rx="6" fill="url(#pillar)"/>
  <rect x="32.5" y="40" width="12" height="3.6" rx="1.8" fill="#0f172a"/>
  <rect x="32.5" y="50.5" width="12" height="3.6" rx="1.8" fill="#0f172a"/>
  <rect x="32.5" y="61" width="12" height="3.6" rx="1.8" fill="#0f172a"/>
  <rect x="32.5" y="71.5" width="12" height="3.6" rx="1.8" fill="#0f172a"/>
  <circle cx="38.5" cy="87.5" r="3.4" fill="#f59e0b"/>
  <circle cx="38.5" cy="87.5" r="1.4" fill="#fef3c7"/>
  <rect x="78" y="29" width="23" height="70" rx="6" fill="url(#pillar)"/>
  <rect x="83.5" y="40" width="12" height="3.6" rx="1.8" fill="#0f172a"/>
  <rect x="83.5" y="50.5" width="12" height="3.6" rx="1.8" fill="#0f172a"/>
  <rect x="83.5" y="61" width="12" height="3.6" rx="1.8" fill="#0f172a"/>
  <rect x="83.5" y="71.5" width="12" height="3.6" rx="1.8" fill="#0f172a"/>
  <circle cx="89.5" cy="87.5" r="3.4" fill="#3b82f6"/>
  <circle cx="89.5" cy="87.5" r="1.4" fill="#dbeafe"/>
</svg>
`;
fs.writeFileSync(path.join(docsDir, 'favicon.svg'), svgIcon);
fs.writeFileSync(path.join(docsDir, 'icon.svg'), svgIcon);
console.log('Generated machined Server Prism icons (subtle N, titanium/cobalt)!');

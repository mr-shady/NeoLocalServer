interface SparklineChartProps {
  data: number[];
  color: string;
  max?: number;
  height?: number;
}

export function SparklineChart({
  data,
  color,
  max = 100,
  height = 42,
}: SparklineChartProps) {
  const width = 220;
  const pts = data.length > 1 ? data : [0, 0];
  const step = width / Math.max(pts.length - 1, 1);

  const coords = pts.map((v, i) => {
    const x = i * step;
    const clamped = Math.max(0, Math.min(max, v));
    const y = height - (clamped / max) * (height - 4) - 2;
    return `${x.toFixed(1)},${y.toFixed(1)}`;
  });

  const linePath = `M ${coords.join(" L ")}`;
  const areaPath = `${linePath} L ${width},${height} L 0,${height} Z`;
  const gradId = `grad-${color.replace("#", "")}`;

  return (
    <svg
      viewBox={`0 0 ${width} ${height}`}
      preserveAspectRatio="none"
      className="w-full"
      style={{ height }}
    >
      <defs>
        <linearGradient id={gradId} x1="0" y1="0" x2="0" y2="1">
          <stop offset="0%" stopColor={color} stopOpacity="0.28" />
          <stop offset="100%" stopColor={color} stopOpacity="0" />
        </linearGradient>
      </defs>
      <path d={areaPath} fill={`url(#${gradId})`} />
      <path
        d={linePath}
        fill="none"
        stroke={color}
        strokeWidth="1.75"
        strokeLinejoin="round"
        strokeLinecap="round"
      />
    </svg>
  );
}

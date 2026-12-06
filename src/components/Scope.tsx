import { useEffect, useRef, useState } from "react";

interface Props {
  data: number[];
  min?: number;
  max?: number;
  /** The series' colour: a token of the brand's data palette, `var(--pa-data-1)`, or any CSS colour. */
  color?: string;
  fill?: boolean;
  height?: number;
  grid?: boolean;
}

/** A canvas takes no CSS variables, so `var(--name)` is read from the stylesheet where the canvas stands. */
function colorOf(element: Element, color: string): string {
  const name = /^var\((--[\w-]+)\)$/.exec(color.trim())?.[1];
  return name ? getComputedStyle(element).getPropertyValue(name).trim() || color : color;
}

/**
 * Rolling line plot on a canvas. Auto-ranges when min/max are omitted.
 * Screens stay mounted while another tab shows, so the plot is drawn for the
 * width it has: a hidden canvas (width 0) is skipped and redrawn on return.
 */
export function Scope({
  data,
  min,
  max,
  color = "var(--pa-data-1)",
  fill = true,
  height = 160,
  grid = true,
}: Props) {
  const ref = useRef<HTMLCanvasElement>(null);
  const [width, setWidth] = useState(0);

  useEffect(() => {
    const canvas = ref.current;
    if (!canvas) return;
    const observer = new ResizeObserver(() => setWidth(canvas.clientWidth));
    observer.observe(canvas);
    return () => observer.disconnect();
  }, []);

  useEffect(() => {
    const canvas = ref.current;
    if (!canvas) return;
    const w = canvas.clientWidth;
    if (w === 0) return;
    const dpr = window.devicePixelRatio || 1;
    const h = height;
    canvas.width = w * dpr;
    canvas.height = h * dpr;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;
    ctx.scale(dpr, dpr);
    ctx.clearRect(0, 0, w, h);

    // grid
    if (grid) {
      ctx.strokeStyle = colorOf(canvas, "var(--border)");
      ctx.lineWidth = 1;
      for (let i = 1; i < 4; i++) {
        const y = (h / 4) * i;
        ctx.beginPath();
        ctx.moveTo(0, y);
        ctx.lineTo(w, y);
        ctx.stroke();
      }
      for (let i = 1; i < 8; i++) {
        const x = (w / 8) * i;
        ctx.beginPath();
        ctx.moveTo(x, 0);
        ctx.lineTo(x, h);
        ctx.stroke();
      }
    }

    if (data.length < 2) return;
    const stroke = colorOf(canvas, color);

    let lo = min ?? Math.min(...data);
    let hi = max ?? Math.max(...data);
    if (hi - lo < 1e-9) {
      hi = lo + 1;
      lo -= 1;
    }
    const pad = 8;
    const usable = h - pad * 2;
    const xstep = w / Math.max(1, data.length - 1);
    const yOf = (v: number) => pad + usable * (1 - (v - lo) / (hi - lo));

    ctx.beginPath();
    data.forEach((v, i) => {
      const x = i * xstep;
      const y = yOf(v);
      if (i === 0) ctx.moveTo(x, y);
      else ctx.lineTo(x, y);
    });

    // The area under the line: the series' colour, flat and faint (the load chart's fill).
    if (fill) {
      ctx.save();
      ctx.lineTo(w, h);
      ctx.lineTo(0, h);
      ctx.closePath();
      ctx.globalAlpha = 0.12;
      ctx.fillStyle = stroke;
      ctx.fill();
      ctx.restore();
    }

    ctx.beginPath();
    data.forEach((v, i) => {
      const x = i * xstep;
      const y = yOf(v);
      if (i === 0) ctx.moveTo(x, y);
      else ctx.lineTo(x, y);
    });
    ctx.strokeStyle = stroke;
    ctx.lineWidth = 1.6;
    ctx.lineJoin = "round";
    ctx.stroke();
  }, [data, min, max, color, fill, height, grid, width]);

  return <canvas ref={ref} style={{ height }} />;
}

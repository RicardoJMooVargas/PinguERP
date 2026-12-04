const SCALE = 10_000;

export function formatMoney(scaled: number, currency = "MXN"): string {
  const value = scaled / SCALE;
  return new Intl.NumberFormat("es-MX", {
    style: "currency",
    currency: currency || "MXN",
    minimumFractionDigits: 2,
    maximumFractionDigits: 2,
  }).format(value);
}

export function formatQty(scaled: number): string {
  const neg = scaled < 0;
  const abs = Math.abs(Math.trunc(scaled));
  const whole = Math.floor(abs / SCALE);
  const frac = String(abs % SCALE).padStart(4, "0").replace(/0+$/, "");
  const sign = neg ? "-" : "";
  return frac ? `${sign}${whole}.${frac}` : `${sign}${whole}`;
}

export function formatPercent(bps: number): string {
  const neg = bps < 0;
  const abs = Math.abs(Math.trunc(bps));
  const whole = Math.floor(abs / 100);
  const frac = String(abs % 100).padStart(2, "0").replace(/0+$/, "");
  const sign = neg ? "-" : "";
  return frac ? `${sign}${whole}.${frac}%` : `${sign}${whole}%`;
}

export function scaledToInputString(scaled: number, minDecimals = 2): string {
  const neg = scaled < 0;
  const abs = Math.abs(Math.trunc(scaled));
  const whole = Math.floor(abs / SCALE);
  let frac = String(abs % SCALE).padStart(4, "0").replace(/0+$/, "");
  while (frac.length < minDecimals) {
    frac += "0";
  }
  const sign = neg ? "-" : "";
  return frac ? `${sign}${whole}.${frac}` : `${sign}${whole}`;
}

export function bpsToInputString(bps: number): string {
  const neg = bps < 0;
  const abs = Math.abs(Math.trunc(bps));
  const whole = Math.floor(abs / 100);
  const frac = String(abs % 100).padStart(2, "0").replace(/0+$/, "");
  const sign = neg ? "-" : "";
  return frac ? `${sign}${whole}.${frac}` : `${sign}${whole}`;
}

function parseFixedDecimalString(raw: string, decimals: number): number {
  const cleaned = raw.trim().replace(/[$,%\s]/g, "");
  if (!cleaned || cleaned === "-" || cleaned === ".") {
    return 0;
  }

  let negative = false;
  let body = cleaned;
  if (body.startsWith("-")) {
    negative = true;
    body = body.slice(1);
  } else if (body.startsWith("+")) {
    body = body.slice(1);
  }

  const dotIdx = body.indexOf(".");
  const intRaw = dotIdx >= 0 ? body.slice(0, dotIdx) : body;
  const fracRaw = dotIdx >= 0 ? body.slice(dotIdx + 1).replace(/[^0-9]/g, "") : "";
  const intDigits = intRaw.replace(/[^0-9]/g, "") || "0";

  const keptFrac = fracRaw.slice(0, decimals).padEnd(decimals, "0");
  const nextDigit = fracRaw.length > decimals ? fracRaw[decimals] : "0";
  let combined = Number(intDigits + keptFrac);
  if (!Number.isFinite(combined)) {
    return 0;
  }
  if (nextDigit >= "5") {
    combined += 1;
  }
  return negative ? (combined === 0 ? 0 : -combined) : combined;
}

export function parseScaled(raw: string): number {
  return parseFixedDecimalString(raw, 4);
}

export function parseBps(raw: string): number {
  return parseFixedDecimalString(raw, 2);
}

export function formatDateShort(ms: number): string {
  if (!ms) return "—";
  return new Intl.DateTimeFormat("es-MX", {
    day: "2-digit",
    month: "short",
    year: "numeric",
  }).format(new Date(ms));
}

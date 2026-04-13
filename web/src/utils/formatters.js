// ── Number formatters ─────────────────────────────────────────────────────────

export function isNotUndefined(val) {
  return val !== undefined && val !== null;
}

/** Format ratio (0.05 → "5.000%") */
export function formatPercent(value, decimals = 3) {
  if (!isNotUndefined(value)) return 'N/A%';
  return `${(value * 100).toLocaleString(undefined, {
    minimumFractionDigits: decimals,
    maximumFractionDigits: decimals,
  })}%`;
}

/** Format number, no trailing zeros */
export function formatNumber(value, decimals = 15) {
  if (!isNotUndefined(value)) return 'N/A';
  return value.toLocaleString('fullwide', {
    useGrouping: false,
    maximumFractionDigits: decimals,
  });
}

/** Alias for formatNumber */
export function formatPrice(value, decimals = 15) {
  return formatNumber(value, decimals);
}

/** "<price> <currency>" */
export function formatPriceCurrency(price, currency, decimals = 3) {
  return `${formatPrice(price, decimals)} ${currency ?? ''}`;
}

/**
 * Auto-adaptive decimals based on magnitude
 */
export function formatDecimal(value) {
  if (!isNotUndefined(value)) return 'N/A';
  const abs = Math.abs(value);
  let decimals = 2;
  if (abs < 0.0000001) decimals = 15;
  else if (abs < 0.000001) decimals = 11;
  else if (abs < 0.0001) decimals = 8;
  else if (abs < 0.01) decimals = 5;
  else if (abs < 1) decimals = 5;
  else if (abs < 10) decimals = 4;
  else if (abs < 100) decimals = 3;
  return value.toLocaleString('fullwide', { useGrouping: false, maximumFractionDigits: decimals });
}

// ── Time formatters ───────────────────────────────────────────────────────────

let _tz = 'UTC';

export function setTimezone(tz) {
  _tz = tz || 'UTC';
}

export function getTimezone() {
  return _tz;
}

/** timestamp (ms) → "yyyy-MM-dd HH:mm:ss" in configured timezone */
export function timestampms(ts) {
  if (!ts) return 'N/A';
  try {
    return new Date(ts).toLocaleString('sv-SE', {
      timeZone: _tz,
      year: 'numeric', month: '2-digit', day: '2-digit',
      hour: '2-digit', minute: '2-digit', second: '2-digit',
    }).replace('T', ' ');
  } catch {
    return new Date(ts).toLocaleString();
  }
}

/** timestamp (ms) → "N/A" if null */
export function timestampmsOrNa(ts) {
  return ts ? timestampms(ts) : 'N/A';
}

/** timestamp (ms) → "yyyy-MM-dd" */
export function timestampToDateString(ts) {
  if (!ts) return '';
  return new Date(ts).toLocaleDateString('sv-SE', { timeZone: _tz });
}

/** "yyyy-MM-dd" → "yyyyMMdd" */
export function dateStringToTimeRange(datestring) {
  return isNotUndefined(datestring) ? datestring.replace(/-/g, '') : '';
}

/** Humanize seconds to e.g. "2 hours, 30 minutes" */
export function humanizeDurationFromSeconds(seconds) {
  if (!seconds) return 'N/A';
  const h = Math.floor(seconds / 3600);
  const m = Math.floor((seconds % 3600) / 60);
  const s = Math.floor(seconds % 60);
  const parts = [];
  if (h > 0) parts.push(`${h}h`);
  if (m > 0) parts.push(`${m}m`);
  if (s > 0 || parts.length === 0) parts.push(`${s}s`);
  return parts.join(' ');
}

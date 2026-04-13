import { timestampms } from '@/utils/formatters';

function fmtWithTZ(ts, tz) {
  if (!ts) return 'N/A';
  try {
    return new Date(ts).toLocaleString('en-GB', {
      timeZone: tz || Intl.DateTimeFormat().resolvedOptions().timeZone,
      year: 'numeric', month: '2-digit', day: '2-digit',
      hour: '2-digit', minute: '2-digit', second: '2-digit',
    });
  } catch {
    return new Date(ts).toLocaleString();
  }
}

function fmtDateOnly(ts) {
  if (!ts) return 'N/A';
  return new Date(ts).toLocaleDateString('en-GB');
}

export function DateTimeTZ({ date, showTimezone = false, dateOnly = false }) {
  if (!date) return <span>N/A</span>;

  const localStr = dateOnly ? fmtDateOnly(date) : fmtWithTZ(date);
  const utcStr = fmtWithTZ(date, 'UTC');
  const tooltip = localStr === utcStr ? utcStr : `${localStr}\n${utcStr} (UTC)`;

  return <span title={tooltip}>{localStr}</span>;
}

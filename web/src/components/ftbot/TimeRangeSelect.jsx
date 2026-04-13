import { useState, useEffect } from 'react';
import { Label } from '@/components/ui/label';
import { Input } from '@/components/ui/input';

function toYMD(date) {
  if (!date) return '';
  const d = date instanceof Date ? date : new Date(date);
  return d.toISOString().slice(0, 10);
}

function ymdToCompact(ymd) {
  return ymd ? ymd.replace(/-/g, '') : '';
}

function compactToYmd(compact) {
  if (!compact || compact.length !== 8) return '';
  return `${compact.slice(0, 4)}-${compact.slice(4, 6)}-${compact.slice(6, 8)}`;
}

export function TimeRangeSelect({ value = '', onChange }) {
  const now = new Date();
  const defaultFrom = toYMD(new Date(now.getFullYear(), now.getMonth() - 1, 1));

  const [dateFrom, setDateFrom] = useState(() => {
    const parts = value.split('-');
    return parts[0] ? (compactToYmd(parts[0]) || defaultFrom) : defaultFrom;
  });
  const [dateTo, setDateTo] = useState(() => {
    const parts = value.split('-');
    return parts[1] ? compactToYmd(parts[1]) : '';
  });

  // Build freqtrade timerange string (yyyyMMdd-yyyyMMdd)
  const timeRange = [ymdToCompact(dateFrom), ymdToCompact(dateTo)].filter(Boolean).join('-');

  useEffect(() => {
    onChange?.(timeRange || `${ymdToCompact(dateFrom)}-`);
  }, [dateFrom, dateTo]);

  return (
    <div className="space-y-1">
      <div className="flex flex-wrap gap-3">
        <div>
          <Label className="text-xs mb-0.5 block">Start Date</Label>
          <Input
            type="date"
            value={dateFrom}
            max={toYMD(now)}
            onChange={(e) => setDateFrom(e.target.value)}
            className="h-8 text-xs"
          />
        </div>
        <div>
          <Label className="text-xs mb-0.5 block">End Date</Label>
          <Input
            type="date"
            value={dateTo}
            onChange={(e) => setDateTo(e.target.value)}
            className="h-8 text-xs"
          />
        </div>
      </div>
      <p className="text-xs text-muted-foreground">
        Timerange: <b>{timeRange || '—'}</b>
      </p>
    </div>
  );
}

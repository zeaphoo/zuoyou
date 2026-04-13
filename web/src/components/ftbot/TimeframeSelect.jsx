import {
  Select, SelectContent, SelectItem, SelectTrigger, SelectValue,
} from '@/components/ui/select';

const ALL_TIMEFRAMES = [
  { value: '', label: 'Use strategy default' },
  '1m', '3m', '5m', '15m', '30m',
  '1h', '2h', '4h', '6h', '8h', '12h',
  '1d', '3d', '1w', '2w', '1M', '1y',
];

/**
 * value: selected timeframe string
 * onChange: (tf: string) => void
 * belowTimeframe: only show timeframes shorter than this value
 * placeholder: override placeholder text
 */
export function TimeframeSelect({ value, onChange, belowTimeframe, placeholder }) {
  const options = belowTimeframe
    ? (() => {
        const idx = ALL_TIMEFRAMES.findIndex(
          (tf) => (typeof tf === 'string' ? tf : tf.value) === belowTimeframe
        );
        return idx > 0 ? ALL_TIMEFRAMES.slice(0, idx) : ALL_TIMEFRAMES;
      })()
    : ALL_TIMEFRAMES;

  return (
    <Select value={value || ''} onValueChange={(v) => onChange?.(v)}>
      <SelectTrigger className="h-8 text-xs">
        <SelectValue placeholder={placeholder || 'Use strategy default'} />
      </SelectTrigger>
      <SelectContent>
        {options.map((opt) => {
          const val = typeof opt === 'string' ? opt : opt.value;
          const label = typeof opt === 'string' ? opt : opt.label;
          return (
            <SelectItem key={val} value={val} className="text-xs">
              {label}
            </SelectItem>
          );
        })}
      </SelectContent>
    </Select>
  );
}

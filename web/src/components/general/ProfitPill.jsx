import { cn } from '@/lib/utils';
import { formatPercent, formatPrice, formatPriceCurrency } from '@/utils/formatters';
import { TrendingUp, TrendingDown, Minus } from 'lucide-react';

/**
 * Reusable profit badge component matching frequi's ProfitPill.
 * Props:
 *   profitRatio  – decimal profit ratio (e.g. 0.05 = 5%)
 *   profitAbs    – absolute profit value
 *   stakeCurrency – e.g. "USDT"
 *   profitDesc   – tooltip text
 */
export function ProfitPill({ profitRatio, profitAbs, stakeCurrency, profitDesc }) {
  const isProfitable =
    profitRatio != null ? profitRatio > 0
    : profitAbs != null ? profitAbs > 0
    : null;

  const profitString = (() => {
    if (profitRatio != null && profitAbs != null) {
      return `(${formatPrice(profitAbs, 3)})`;
    }
    if (profitAbs != null) {
      return stakeCurrency
        ? formatPriceCurrency(profitAbs, stakeCurrency, 3)
        : formatPrice(profitAbs, 3);
    }
    return '';
  })();

  return (
    <div
      className={cn(
        'inline-flex items-center gap-1 px-2 py-0.5 rounded text-xs border-2 border-solid font-medium',
        isProfitable === true && 'border-green-500 text-green-600 dark:text-green-400',
        isProfitable === false && 'border-red-500 text-red-600 dark:text-red-400',
        isProfitable === null && 'border-border text-muted-foreground',
      )}
      title={profitDesc}
    >
      {isProfitable === true && <TrendingUp className="h-3 w-3 shrink-0" />}
      {isProfitable === false && <TrendingDown className="h-3 w-3 shrink-0" />}
      {isProfitable === null && <Minus className="h-3 w-3 shrink-0" />}

      {profitRatio != null && (
        <span>{formatPercent(profitRatio, 2)}</span>
      )}
      {profitString && (
        <span className={profitRatio != null ? 'text-[10px] opacity-80' : ''}>
          {profitString}
        </span>
      )}
    </div>
  );
}

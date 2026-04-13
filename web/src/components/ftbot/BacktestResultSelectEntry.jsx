import { formatPercent } from '@/utils/formatters';

export function BacktestResultSelectEntry({ backtestResult }) {
  const meta = backtestResult?.metadata ?? {};
  const result = backtestResult?.results ?? {};

  return (
    <div className="flex flex-col text-start text-xs leading-tight w-full min-w-0">
      <span className="font-semibold truncate" title={meta.filename}>
        {meta.strategyName || result.strategy_name || '—'}
      </span>
      <span className="text-muted-foreground truncate">{meta.filename || ''}</span>
      {meta.notes && (
        <span className="text-muted-foreground italic truncate">{meta.notes}</span>
      )}
      <div className="flex gap-2 mt-0.5 flex-wrap">
        {result.profit_factor != null && (
          <span>PF: {Number(result.profit_factor).toFixed(2)}</span>
        )}
        {result.profit_total != null && (
          <span className={result.profit_total >= 0 ? 'text-green-500' : 'text-red-500'}>
            {formatPercent(result.profit_total)}
          </span>
        )}
        {result.trades != null && (
          <span>{result.trades} trades</span>
        )}
      </div>
    </div>
  );
}

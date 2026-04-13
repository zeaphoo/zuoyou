import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { ScrollArea } from '@/components/ui/scroll-area';
import { BacktestResultTablePer } from './BacktestResultTablePer';
import { BacktestResultPeriodBreakdown } from './BacktestResultPeriodBreakdown';
import { generateBacktestMetricRows, generateBacktestSettingRows } from '@/utils/backtestMetrics';

function Row({ label, value }) {
  if (value === '___') {
    return <div className="border-b border-border/60 my-1" />;
  }
  return (
    <div className="flex justify-between py-0.5 text-sm border-b border-border/30">
      <span className="text-muted-foreground">{String(label).replace(/^_+\s*$/, '')}</span>
      <span className="font-medium text-right max-w-[60%] break-words">{String(value ?? '—')}</span>
    </div>
  );
}

function RowList({ rows }) {
  return (
    <div>
      {rows.map((row, i) => {
        const [label, value] = Object.entries(row)[0];
        return <Row key={i} label={label} value={value} />;
      })}
    </div>
  );
}

export function BacktestResultAnalysis({ backtestResult, stakeCurrency }) {
  if (!backtestResult) return null;

  const ccy = stakeCurrency || backtestResult.stake_currency || 'USDT';

  return (
    <div className="space-y-4">
      <h3 className="text-xl font-bold text-center">
        Backtest — {backtestResult.strategy_name}
      </h3>

      <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
        <Card>
          <CardHeader className="py-2 px-3">
            <CardTitle className="text-sm">Strategy Settings</CardTitle>
          </CardHeader>
          <CardContent className="px-3 pb-3">
            <ScrollArea className="max-h-72">
              <RowList rows={generateBacktestSettingRows(backtestResult)} />
            </ScrollArea>
          </CardContent>
        </Card>

        <Card>
          <CardHeader className="py-2 px-3">
            <CardTitle className="text-sm">Metrics</CardTitle>
          </CardHeader>
          <CardContent className="px-3 pb-3">
            <ScrollArea className="max-h-72">
              <RowList rows={generateBacktestMetricRows(backtestResult)} />
            </ScrollArea>
          </CardContent>
        </Card>
      </div>

      {backtestResult.results_per_enter_tag?.length > 0 && (
        <BacktestResultTablePer
          title="Results per Enter Tag"
          results={backtestResult.results_per_enter_tag}
          stakeCurrency={ccy}
          keyHeader="Enter Tag"
        />
      )}

      {backtestResult.exit_reason_summary?.length > 0 && (
        <BacktestResultTablePer
          title="Results per Exit Reason"
          results={backtestResult.exit_reason_summary}
          stakeCurrency={ccy}
          keyHeader="Exit Reason"
        />
      )}

      {backtestResult.mix_tag_stats?.length > 0 && (
        <BacktestResultTablePer
          title="Results — Mixed Tag"
          results={backtestResult.mix_tag_stats}
          stakeCurrency={ccy}
          keyHeaders={['Enter Tag', 'Exit Tag']}
        />
      )}

      {backtestResult.results_per_pair?.length > 0 && (
        <BacktestResultTablePer
          title="Results per Pair"
          results={backtestResult.results_per_pair}
          stakeCurrency={ccy}
          keyHeader="Pair"
        />
      )}

      {backtestResult.periodic_breakdown && (
        <Card>
          <CardHeader className="py-2 px-3">
            <CardTitle className="text-sm">Period Breakdown</CardTitle>
          </CardHeader>
          <CardContent className="px-3 pb-3">
            <BacktestResultPeriodBreakdown periodicBreakdown={backtestResult.periodic_breakdown} />
          </CardContent>
        </Card>
      )}
    </div>
  );
}

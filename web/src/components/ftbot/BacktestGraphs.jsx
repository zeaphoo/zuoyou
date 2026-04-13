import { useState, useEffect } from 'react';
import { TradesLogChart } from '@/components/dashboard/TradesLogChart';
import { TradeDurationChart } from '@/components/dashboard/TradeDurationChart';
import { CumProfitChart } from '@/components/dashboard/CumProfitChart';
import { ProfitDistributionChart } from '@/components/dashboard/ProfitDistributionChart';
import { MarketChangeChart } from '@/components/dashboard/MarketChangeChart';
import { useBotStore } from '@/stores/botStore';

function ChartSection({ title, children }) {
  return (
    <div className="space-y-1">
      <p className="text-xs text-muted-foreground text-center font-medium">{title}</p>
      <div className="h-64">{children}</div>
    </div>
  );
}

export function BacktestGraphs({ trades = [] }) {
  const { selectedBotId } = useBotStore();
  const [marketChangeData, setMarketChangeData] = useState(null);

  useEffect(() => {
    if (!selectedBotId) return;
    const { fetchBacktestMarketChange } = useBotStore.getState();
    if (fetchBacktestMarketChange) {
      fetchBacktestMarketChange(selectedBotId)
        .then((data) => setMarketChangeData(data))
        .catch(() => {});
    }
  }, [selectedBotId]);

  if (!trades.length) {
    return (
      <div className="flex items-center justify-center h-40 text-sm text-muted-foreground">
        No trades to chart
      </div>
    );
  }

  return (
    <div className="flex flex-col gap-6">
      <ChartSection title="Trades Log">
        <TradesLogChart trades={trades} />
      </ChartSection>
      <ChartSection title="Trade Duration">
        <TradeDurationChart trades={trades} showTitle={false} />
      </ChartSection>
      <ChartSection title="Cumulative Profit">
        <CumProfitChart trades={trades} />
      </ChartSection>
      {marketChangeData && (
        <ChartSection title="Market Change %">
          <MarketChangeChart marketChangeData={marketChangeData} />
        </ChartSection>
      )}
      <ChartSection title="Profit Distribution">
        <ProfitDistributionChart trades={trades} />
      </ChartSection>
    </div>
  );
}

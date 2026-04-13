import { useEffect, useMemo } from 'react';
import { Responsive, WidthProvider } from 'react-grid-layout';
import { useBotStore } from '@/stores/botStore';
import { useLayoutStore } from '@/stores/layoutStore';
import { DraggableContainer } from '@/components/dashboard/DraggableContainer';
import { TradeList } from '@/components/dashboard/TradeList';
import { CumProfitChart } from '@/components/dashboard/CumProfitChart';
import { ProfitDistributionChart } from '@/components/dashboard/ProfitDistributionChart';
import { DailyChart } from '@/components/dashboard/DailyChart';
import { BotComparisonList } from '@/components/ftbot/BotComparisonList';
import { TradesLogChart } from '@/components/dashboard/TradesLogChart';
import { HourlyChart } from '@/components/dashboard/HourlyChart';
import { TradeDurationChart } from '@/components/dashboard/TradeDurationChart';
import "react-grid-layout/css/styles.css";

const ResponsiveGridLayout = WidthProvider(Responsive);

const breakpoints = { lg: 1200, md: 996, sm: 768, xs: 480, xxs: 0 };
const cols = { lg: 12, md: 12, sm: 6, xs: 4, xxs: 2 };

const gridItems = {
  dailyChart: { i: 'dailyChart', x: 0, y: 0, w: 6, h: 8, minW: 3, minH: 4 },
  botComparison: { i: 'botComparison', x: 6, y: 0, w: 6, h: 8, minW: 3, minH: 4 },
  allOpenTrades: { i: 'allOpenTrades', x: 0, y: 8, w: 6, h: 10, minW: 3, minH: 4 },
  cumChart: { i: 'cumChart', x: 6, y: 8, w: 6, h: 8, minW: 3, minH: 4 },
  allClosedTrades: { i: 'allClosedTrades', x: 0, y: 18, w: 6, h: 10, minW: 3, minH: 4 },
  profitDistribution: { i: 'profitDistribution', x: 6, y: 16, w: 6, h: 8, minW: 3, minH: 4 },
  tradesLog: { i: 'tradesLog', x: 0, y: 28, w: 12, h: 8, minW: 4, minH: 4 },
  hourlyChart: { i: 'hourlyChart', x: 0, y: 36, w: 6, h: 8, minW: 3, minH: 4 },
  durationChart: { i: 'durationChart', x: 6, y: 36, w: 6, h: 8, minW: 3, minH: 4 },
};

export function DashboardView() {
  const { 
    bots, 
    activeBot, 
    allOpenTrades, 
    allClosedTrades, 
    allTrades,
    fetchDailyStats,
    fetchOpenTrades,
    fetchClosedTrades,
    fetchProfit,
  } = useBotStore();

  const {
    dashboardLayout,
    setDashboardLayout,
    layoutLocked,
    setBreakpoint,
  } = useLayoutStore();

  // Fetch data on mount
  useEffect(() => {
    if (activeBot) {
      fetchDailyStats(activeBot.id, 30);
      fetchOpenTrades(activeBot.id);
      fetchClosedTrades(activeBot.id);
      fetchProfit(activeBot.id);
    }
  }, [activeBot?.id]);

  // Convert layout store to react-grid-layout format
  const layout = useMemo(() => {
    return dashboardLayout.length > 0 
      ? dashboardLayout 
      : Object.values(gridItems);
  }, [dashboardLayout]);

  const handleLayoutChange = (newLayout, allLayouts) => {
    // Only save layout for current breakpoint
    setDashboardLayout(newLayout);
  };

  const handleBreakpointChange = (newBreakpoint) => {
    setBreakpoint(newBreakpoint);
  };

  const botList = Object.values(bots);

  return (
    <div className="h-full">
      <ResponsiveGridLayout
        className="layout"
        layouts={{ lg: layout }}
        breakpoints={breakpoints}
        cols={cols}
        rowHeight={30}
        isDraggable={!layoutLocked}
        isResizable={!layoutLocked}
        onLayoutChange={handleLayoutChange}
        onBreakpointChange={handleBreakpointChange}
        margin={[8, 8]}
        containerPadding={[0, 0]}
        useCSSTransforms={true}
        draggableHandle=".drag-header"
      >
        {/* Daily Profit Chart */}
        <div key="dailyChart">
          <DraggableContainer header={`Profit over time ${botList.length > 1 ? 'combined' : ''}`}>
            <DailyChart 
              dailyStats={activeBot?.dailyStats || []} 
              multiBot={botList.length > 1}
            />
          </DraggableContainer>
        </div>

        {/* Bot Comparison */}
        {botList.length > 1 && (
          <div key="botComparison">
            <DraggableContainer header="Bot Comparison">
              <BotComparisonList />
            </DraggableContainer>
          </div>
        )}

        {/* All Open Trades */}
        <div key="allOpenTrades">
          <DraggableContainer header="Open Trades">
            <TradeList 
              trades={allOpenTrades} 
              active={true}
              multiBot={botList.length > 1}
            />
          </DraggableContainer>
        </div>

        {/* Cumulative Profit Chart */}
        <div key="cumChart">
          <DraggableContainer header="Cumulative Profit">
            <CumProfitChart 
              trades={allClosedTrades}
              openTrades={allOpenTrades}
            />
          </DraggableContainer>
        </div>

        {/* All Closed Trades */}
        <div key="allClosedTrades">
          <DraggableContainer header="Closed Trades">
            <TradeList 
              trades={allClosedTrades}
              active={false}
              multiBot={botList.length > 1}
            />
          </DraggableContainer>
        </div>

        {/* Profit Distribution */}
        <div key="profitDistribution">
          <DraggableContainer header="Profit Distribution">
            <ProfitDistributionChart trades={allClosedTrades} />
          </DraggableContainer>
        </div>

        {/* Trades Log Scatter */}
        <div key="tradesLog">
          <DraggableContainer header="Trades Log">
            <TradesLogChart trades={allClosedTrades} />
          </DraggableContainer>
        </div>

        {/* Hourly Profit */}
        <div key="hourlyChart">
          <DraggableContainer header="Hourly Profit">
            <HourlyChart trades={allClosedTrades} showTitle={false} />
          </DraggableContainer>
        </div>

        {/* Trade Duration */}
        <div key="durationChart">
          <DraggableContainer header="Trade Duration">
            <TradeDurationChart trades={allClosedTrades} showTitle={false} />
          </DraggableContainer>
        </div>
      </ResponsiveGridLayout>
    </div>
  );
}

import { useState, useEffect, useMemo } from "react";

/**
 * CandleChartContainer - Wrapper component for candlestick charts.
 * Provides chart controls and renders the candlestick chart with trades overlay.
 */
export function CandleChartContainer({
  botId,
  availablePairs = [],
  timeframe = "5m",
  historicView = false,
  strategy,
  trades = [],
  sliderPosition,
}) {
  const [selectedPair, setSelectedPair] = useState(availablePairs[0] || "");
  const [candleData, setCandleData] = useState([]);
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    if (availablePairs.length > 0 && !selectedPair) {
      setSelectedPair(availablePairs[0]);
    }
  }, [availablePairs, selectedPair]);

  // Filter trades for the selected pair
  const pairTrades = useMemo(() => {
    if (!selectedPair) return [];
    return trades.filter((t) => t.pair === selectedPair);
  }, [trades, selectedPair]);

  return (
    <div className="flex flex-col h-full w-full">
      {/* Pair selector */}
      {availablePairs.length > 0 && (
        <div className="flex items-center gap-2 px-2 py-1 border-b bg-muted/30">
          <select
            value={selectedPair}
            onChange={(e) => setSelectedPair(e.target.value)}
            className="text-sm bg-transparent border rounded px-2 py-1"
          >
            {availablePairs.map((pair) => (
              <option key={pair} value={pair}>
                {pair}
              </option>
            ))}
          </select>
          <span className="text-xs text-muted-foreground">{timeframe}</span>
          {strategy && (
            <span className="text-xs text-muted-foreground ml-2">{strategy}</span>
          )}
        </div>
      )}

      {/* Chart area */}
      <div className="flex-1 flex items-center justify-center relative">
        {loading ? (
          <div className="text-muted-foreground">Loading chart...</div>
        ) : candleData.length === 0 ? (
          <div className="text-muted-foreground text-center">
            <p>Candle chart data not available.</p>
            <p className="text-sm mt-1">
              Connect to a running bot or load backtest results to view charts.
            </p>
          </div>
        ) : (
          /* When candle data is available, render the actual chart here */
          <div className="w-full h-full">
            {/* Chart rendering placeholder - integrate with a charting library */}
            <div className="text-muted-foreground text-sm p-4">
              Chart data loaded for {selectedPair} ({timeframe})
              {pairTrades.length > 0 && ` — ${pairTrades.length} trades`}
            </div>
          </div>
        )}
      </div>

      {/* Trade markers overlay info */}
      {pairTrades.length > 0 && (
        <div className="px-2 py-1 border-t bg-muted/30 text-xs text-muted-foreground">
          {pairTrades.length} trade{pairTrades.length !== 1 ? "s" : ""} on {selectedPair}
        </div>
      )}
    </div>
  );
}

export default CandleChartContainer;

import { useEffect, useRef } from 'react';
import { useBotStore } from '@/stores/botStore';
import { useSettingsStore } from '@/stores/settingsStore';

/**
 * Manages the global auto-refresh loop.
 * Call once at the app root level (AppLayout).
 */
export function useAutoRefresh() {
  const { autoRefresh, refreshInterval } = useSettingsStore();
  const { selectedBotId, bots, fetchOpenTrades, fetchProfit, fetchBotState, fetchLocks } = useBotStore();
  const timerRef = useRef(null);

  const runFrequent = async (botId) => {
    if (!botId || !bots[botId]?.isOnline) return;
    await fetchOpenTrades(botId);
    await fetchLocks(botId);
  };

  const runSlow = async (botId) => {
    if (!botId || !bots[botId]?.isOnline) return;
    await fetchBotState(botId);
    await fetchProfit(botId);
  };

  useEffect(() => {
    clearInterval(timerRef.current);
    if (!autoRefresh || !selectedBotId) return;

    const intervalMs = Math.max((refreshInterval || 30), 10) * 1000;

    // Run immediately on mount / bot change
    runFrequent(selectedBotId);

    timerRef.current = setInterval(() => {
      runFrequent(selectedBotId);
    }, intervalMs);

    // Slow refresh every 5x frequent interval
    const slowTimer = setInterval(() => {
      runSlow(selectedBotId);
    }, intervalMs * 5);

    return () => {
      clearInterval(timerRef.current);
      clearInterval(slowTimer);
    };
  }, [autoRefresh, refreshInterval, selectedBotId]);
}

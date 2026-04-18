import { create } from 'zustand';
import { persist } from 'zustand/middleware';
import { api } from '@/api/client';

const makeAuth = (bot) => ({
  auth: { username: bot.username, password: bot.password },
});

const botApiCall = async (bot, method, path, options = {}) => {
  const { auth, ...rest } = options;
  return api({
    method,
    url: `${bot.url}/api/v1${path}`,
    headers: {
      Authorization: `Basic ${btoa(`${bot.username}:${bot.password}`)}`,
    },
    ...rest,
  });
};

const updateBot = (set, botId, patch) =>
  set((state) => ({
    bots: {
      ...state.bots,
      [botId]: { ...state.bots[botId], ...patch },
    },
  }));

export const useBotStore = create(
  persist(
    (set, get) => ({
      // Bot registry
      bots: {},
      selectedBotId: null,
      isLoading: false,
      error: null,

      // ── Bot Management ──────────────────────────────────────────────────────
      addBot: (botConfig) => {
        const { id, name, url, username, password } = botConfig;
        set((state) => ({
          bots: {
            ...state.bots,
            [id]: {
              id, name, url, username, password,
              isOnline: false, isLoggedIn: false,
              botState: null, version: '',
              openTrades: [], closedTrades: [],
              balance: null, profit: null,
              dailyStats: [], weeklyStats: [], monthlyStats: [],
              performanceStats: [], entryStats: [], exitStats: [], mixTagStats: [],
              strategyList: [], strategy: null,
              candleData: {}, history: {},
              candleDataStatus: 'not_loaded', historyStatus: 'not_loaded',
              plotMultiPairs: [],
              logs: [],
              whitelist: [], blacklist: [],
              pairlist: [],
              activeLocks: [],
              detailTradeId: null,
              selectedPair: '',
              refreshRequired: true,
            },
          },
          selectedBotId: state.selectedBotId || id,
        }));
      },

      removeBot: (botId) => {
        set((state) => {
          const { [botId]: _, ...remainingBots } = state.bots;
          const botIds = Object.keys(remainingBots);
          return {
            bots: remainingBots,
            selectedBotId: state.selectedBotId === botId
              ? (botIds.length > 0 ? botIds[0] : null)
              : state.selectedBotId,
          };
        });
      },

      selectBot: (botId) => set({ selectedBotId: botId }),

      updateBotStatus: (botId, patch) => updateBot(set, botId, patch),

      // ── Connectivity ────────────────────────────────────────────────────────
      pingBot: async (botId) => {
        const bot = get().bots[botId];
        if (!bot) return false;
        try {
          await botApiCall(bot, 'get', '/ping');
          updateBot(set, botId, { isOnline: true, isLoggedIn: true });
          return true;
        } catch {
          updateBot(set, botId, { isOnline: false, isLoggedIn: false });
          return false;
        }
      },

      pingAll: async () => {
        await Promise.all(Object.keys(get().bots).map((id) => get().pingBot(id)));
      },

      // ── Bot State ───────────────────────────────────────────────────────────
      fetchBotState: async (botId) => {
        const bot = get().bots[botId];
        if (!bot) return;
        try {
          const res = await botApiCall(bot, 'get', '/show_config');
          updateBot(set, botId, { botState: res.data, version: res.data?.version || '' });
          return res.data;
        } catch (e) {
          console.error('fetchBotState failed:', e);
        }
      },

      // ── Trades ──────────────────────────────────────────────────────────────
      fetchOpenTrades: async (botId) => {
        const bot = get().bots[botId];
        if (!bot) return [];
        try {
          const res = await botApiCall(bot, 'get', '/trades', { params: { limit: 500 } });
          const trades = (res.data?.trades || []).map((t) => ({ ...t, botId: bot.id, botName: bot.name }));
          updateBot(set, botId, { openTrades: trades });
          return trades;
        } catch (e) {
          console.error('fetchOpenTrades failed:', e);
          return [];
        }
      },

      fetchClosedTrades: async (botId, limit = 500) => {
        const bot = get().bots[botId];
        if (!bot) return [];
        try {
          const res = await botApiCall(bot, 'get', '/trades', { params: { limit, offset: 0, include_open: false } });
          const trades = (res.data?.trades || []).map((t) => ({ ...t, botId: bot.id, botName: bot.name }));
          updateBot(set, botId, { closedTrades: trades });
          return trades;
        } catch (e) {
          console.error('fetchClosedTrades failed:', e);
          return [];
        }
      },

      setDetailTrade: (botId, trade) => {
        updateBot(set, botId, { detailTradeId: trade?.trade_id ?? null, tradeDetail: trade });
      },

      setSelectedPair: (botId, pair) => {
        updateBot(set, botId, { selectedPair: pair });
      },

      // ── Trade Actions ────────────────────────────────────────────────────────
      forceEnter: async (botId, payload) => {
        const bot = get().bots[botId];
        if (!bot) return;
        try {
          const res = await botApiCall(bot, 'post', '/forcebuy', { data: payload });
          await get().fetchOpenTrades(botId);
          return res.data;
        } catch (e) {
          console.error('forceEnter failed:', e);
          throw e;
        }
      },

      forceExit: async (botId, payload) => {
        const bot = get().bots[botId];
        if (!bot) return;
        try {
          const res = await botApiCall(bot, 'post', '/forcesell', { data: payload });
          await get().fetchOpenTrades(botId);
          return res.data;
        } catch (e) {
          console.error('forceExit failed:', e);
          throw e;
        }
      },

      deleteTrade: async (botId, tradeId) => {
        const bot = get().bots[botId];
        if (!bot) return;
        try {
          await botApiCall(bot, 'delete', `/trades/${tradeId}`);
          await get().fetchOpenTrades(botId);
        } catch (e) {
          console.error('deleteTrade failed:', e);
          throw e;
        }
      },

      cancelOpenOrder: async (botId, tradeId) => {
        const bot = get().bots[botId];
        if (!bot) return;
        try {
          await botApiCall(bot, 'delete', `/trades/${tradeId}/open-order`);
          await get().fetchOpenTrades(botId);
        } catch (e) {
          console.error('cancelOpenOrder failed:', e);
          throw e;
        }
      },

      reloadTrade: async (botId, tradeId) => {
        const bot = get().bots[botId];
        if (!bot) return;
        try {
          await botApiCall(bot, 'post', `/trades/${tradeId}/reload`);
          await get().fetchOpenTrades(botId);
        } catch (e) {
          console.error('reloadTrade failed:', e);
          throw e;
        }
      },

      // ── Bot Controls ─────────────────────────────────────────────────────────
      startBot: async (botId) => {
        const bot = get().bots[botId];
        if (!bot) return;
        try {
          await botApiCall(bot, 'post', '/start');
          await get().fetchBotState(botId);
        } catch (e) {
          console.error('startBot failed:', e);
          throw e;
        }
      },

      stopBot: async (botId) => {
        const bot = get().bots[botId];
        if (!bot) return;
        try {
          await botApiCall(bot, 'post', '/stop');
          await get().fetchBotState(botId);
        } catch (e) {
          console.error('stopBot failed:', e);
          throw e;
        }
      },

      stopBuy: async (botId) => {
        const bot = get().bots[botId];
        if (!bot) return;
        try {
          await botApiCall(bot, 'post', '/stopbuy');
          await get().fetchBotState(botId);
        } catch (e) {
          console.error('stopBuy failed:', e);
          throw e;
        }
      },

      reloadConfig: async (botId) => {
        const bot = get().bots[botId];
        if (!bot) return;
        try {
          await botApiCall(bot, 'post', '/reload_config');
          await get().fetchBotState(botId);
        } catch (e) {
          console.error('reloadConfig failed:', e);
          throw e;
        }
      },

      forceExitAll: async (botId) => {
        const bot = get().bots[botId];
        if (!bot) return;
        try {
          await botApiCall(bot, 'post', '/forcesell', { data: { tradeid: 'all' } });
          await get().fetchOpenTrades(botId);
        } catch (e) {
          console.error('forceExitAll failed:', e);
          throw e;
        }
      },

      // ── Balance & Profit ─────────────────────────────────────────────────────
      fetchBalance: async (botId) => {
        const bot = get().bots[botId];
        if (!bot) return null;
        try {
          const res = await botApiCall(bot, 'get', '/balance');
          updateBot(set, botId, { balance: res.data });
          return res.data;
        } catch (e) {
          console.error('fetchBalance failed:', e);
          return null;
        }
      },

      fetchProfit: async (botId) => {
        const bot = get().bots[botId];
        if (!bot) return null;
        try {
          const res = await botApiCall(bot, 'get', '/profit');
          updateBot(set, botId, { profit: res.data });
          return res.data;
        } catch (e) {
          console.error('fetchProfit failed:', e);
          return null;
        }
      },

      // ── Stats ────────────────────────────────────────────────────────────────
      fetchDailyStats: async (botId, timescale = 30) => {
        const bot = get().bots[botId];
        if (!bot) return [];
        try {
          const res = await botApiCall(bot, 'get', '/daily', { params: { timescale } });
          updateBot(set, botId, { dailyStats: res.data?.data || res.data || [] });
          return res.data;
        } catch (e) {
          console.error('fetchDailyStats failed:', e);
          return [];
        }
      },

      fetchWeeklyStats: async (botId, timescale = 8) => {
        const bot = get().bots[botId];
        if (!bot) return [];
        try {
          const res = await botApiCall(bot, 'get', '/weekly', { params: { timescale } });
          updateBot(set, botId, { weeklyStats: res.data?.data || res.data || [] });
          return res.data;
        } catch (e) {
          console.error('fetchWeeklyStats failed:', e);
          return [];
        }
      },

      fetchMonthlyStats: async (botId, timescale = 6) => {
        const bot = get().bots[botId];
        if (!bot) return [];
        try {
          const res = await botApiCall(bot, 'get', '/monthly', { params: { timescale } });
          updateBot(set, botId, { monthlyStats: res.data?.data || res.data || [] });
          return res.data;
        } catch (e) {
          console.error('fetchMonthlyStats failed:', e);
          return [];
        }
      },

      fetchPerformance: async (botId) => {
        const bot = get().bots[botId];
        if (!bot) return [];
        try {
          const res = await botApiCall(bot, 'get', '/performance');
          updateBot(set, botId, { performanceStats: res.data || [] });
          return res.data;
        } catch (e) {
          console.error('fetchPerformance failed:', e);
          return [];
        }
      },

      fetchEntryStats: async (botId) => {
        const bot = get().bots[botId];
        if (!bot) return [];
        try {
          const res = await botApiCall(bot, 'get', '/enter_tag_performance');
          updateBot(set, botId, { entryStats: res.data || [] });
          return res.data;
        } catch (e) {
          console.error('fetchEntryStats failed:', e);
          return [];
        }
      },

      fetchExitStats: async (botId) => {
        const bot = get().bots[botId];
        if (!bot) return [];
        try {
          const res = await botApiCall(bot, 'get', '/exit_reason_performance');
          updateBot(set, botId, { exitStats: res.data || [] });
          return res.data;
        } catch (e) {
          console.error('fetchExitStats failed:', e);
          return [];
        }
      },

      fetchMixTagStats: async (botId) => {
        const bot = get().bots[botId];
        if (!bot) return [];
        try {
          const res = await botApiCall(bot, 'get', '/mix_tag_performance');
          updateBot(set, botId, { mixTagStats: res.data || [] });
          return res.data;
        } catch (e) {
          console.error('fetchMixTagStats failed:', e);
          return [];
        }
      },

      // ── Pairlist ─────────────────────────────────────────────────────────────
      fetchWhitelist: async (botId) => {
        const bot = get().bots[botId];
        if (!bot) return [];
        try {
          const res = await botApiCall(bot, 'get', '/whitelist');
          updateBot(set, botId, { whitelist: res.data?.whitelist || [] });
          return res.data;
        } catch (e) {
          console.error('fetchWhitelist failed:', e);
          return [];
        }
      },

      fetchBlacklist: async (botId) => {
        const bot = get().bots[botId];
        if (!bot) return [];
        try {
          const res = await botApiCall(bot, 'get', '/blacklist');
          updateBot(set, botId, { blacklist: res.data?.blacklist || [] });
          return res.data;
        } catch (e) {
          console.error('fetchBlacklist failed:', e);
          return [];
        }
      },

      addBlacklist: async (botId, pairs) => {
        const bot = get().bots[botId];
        if (!bot) return;
        try {
          const res = await botApiCall(bot, 'post', '/blacklist', { data: { blacklist: pairs } });
          updateBot(set, botId, { blacklist: res.data?.blacklist || [] });
          return res.data;
        } catch (e) {
          console.error('addBlacklist failed:', e);
          throw e;
        }
      },

      deleteBlacklist: async (botId, pairs) => {
        const bot = get().bots[botId];
        if (!bot) return;
        try {
          const res = await botApiCall(bot, 'delete', '/blacklist', { data: { blacklist: pairs } });
          updateBot(set, botId, { blacklist: res.data?.blacklist || [] });
          return res.data;
        } catch (e) {
          console.error('deleteBlacklist failed:', e);
          throw e;
        }
      },

      // ── Locks ────────────────────────────────────────────────────────────────
      fetchLocks: async (botId) => {
        const bot = get().bots[botId];
        if (!bot) return [];
        try {
          const res = await botApiCall(bot, 'get', '/locks');
          updateBot(set, botId, { activeLocks: res.data?.locks || [] });
          return res.data;
        } catch (e) {
          console.error('fetchLocks failed:', e);
          return [];
        }
      },

      deleteLock: async (botId, lockId) => {
        const bot = get().bots[botId];
        if (!bot) return;
        try {
          await botApiCall(bot, 'delete', `/locks/${lockId}`);
          await get().fetchLocks(botId);
        } catch (e) {
          console.error('deleteLock failed:', e);
          throw e;
        }
      },

      // ── Logs ─────────────────────────────────────────────────────────────────
      fetchLogs: async (botId, limit = 500) => {
        const bot = get().bots[botId];
        if (!bot) return [];
        try {
          const res = await botApiCall(bot, 'get', '/logs', { params: { limit } });
          const logs = res.data?.logs || [];
          updateBot(set, botId, { logs });
          return logs;
        } catch (e) {
          console.error('fetchLogs failed:', e);
          return [];
        }
      },

      // ── Strategy ─────────────────────────────────────────────────────────────
      fetchStrategies: async (botId) => {
        const bot = get().bots[botId];
        if (!bot) return [];
        try {
          const res = await botApiCall(bot, 'get', '/strategies');
          return res.data?.strategies || [];
        } catch (e) {
          console.error('fetchStrategies failed:', e);
          return [];
        }
      },

      fetchStrategy: async (botId, strategy) => {
        const bot = get().bots[botId];
        if (!bot) return null;
        try {
          const res = await botApiCall(bot, 'get', `/strategy/${strategy}`);
          return res.data;
        } catch (e) {
          console.error('fetchStrategy failed:', e);
          return null;
        }
      },

      // ── Candle Data ──────────────────────────────────────────────────────────
      fetchPairCandles: async (botId, { pair, timeframe, limit = 500 }) => {
        const bot = get().bots[botId];
        if (!bot) return null;
        try {
          const res = await botApiCall(bot, 'get', '/pair_candles', {
            params: { pair, timeframe, limit },
          });
          return res.data;
        } catch (e) {
          console.error('fetchPairCandles failed:', e);
          return null;
        }
      },

      fetchPairHistory: async (botId, payload) => {
        const bot = get().bots[botId];
        if (!bot) return null;
        try {
          const res = await botApiCall(bot, 'get', '/pair_history', { params: payload });
          return res.data;
        } catch (e) {
          console.error('fetchPairHistory failed:', e);
          return null;
        }
      },

      // ── Backtesting ──────────────────────────────────────────────────────────
      startBacktest: async (botId, payload) => {
        const bot = get().bots[botId];
        if (!bot) return;
        try {
          const res = await botApiCall(bot, 'post', '/backtest', { data: payload });
          updateBot(set, botId, { backtestRunning: true, backtestProgress: 0, backtestStatus: res.data });
          return res.data;
        } catch (e) {
          console.error('startBacktest failed:', e);
          throw e;
        }
      },

      pollBacktest: async (botId) => {
        const bot = get().bots[botId];
        if (!bot) return;
        try {
          const res = await botApiCall(bot, 'get', '/backtest');
          const { status, progress, running, results } = res.data;
          updateBot(set, botId, {
            backtestRunning: running,
            backtestProgress: progress || 0,
            backtestStep: status,
            backtestResult: results || bot.backtestResult,
          });
          return res.data;
        } catch (e) {
          console.error('pollBacktest failed:', e);
        }
      },

      cancelBacktest: async (botId) => {
        const bot = get().bots[botId];
        if (!bot) return;
        try {
          await botApiCall(bot, 'delete', '/backtest');
          updateBot(set, botId, { backtestRunning: false, backtestProgress: 0 });
        } catch (e) {
          console.error('cancelBacktest failed:', e);
        }
      },

      fetchBacktestHistory: async (botId) => {
        const bot = get().bots[botId];
        if (!bot) return [];
        try {
          const res = await botApiCall(bot, 'get', '/backtest/history');
          const list = res.data || [];
          updateBot(set, botId, { backtestHistoryList: list });
          return list;
        } catch (e) {
          console.error('fetchBacktestHistory failed:', e);
          return [];
        }
      },

      loadBacktestHistoryResult: async (botId, entry) => {
        const bot = get().bots[botId];
        if (!bot) return null;
        try {
          const res = await botApiCall(bot, 'get', '/backtest/history/result', {
            params: { filename: entry.filename, strategy: entry.strategy },
          });
          const existing = bot.backtestHistory || {};
          updateBot(set, botId, {
            backtestHistory: { ...existing, [entry.run_id]: res.data },
            backtestResult: res.data?.results,
            selectedBacktestResultKey: entry.run_id,
          });
          return res.data;
        } catch (e) {
          console.error('loadBacktestHistoryResult failed:', e);
          throw e;
        }
      },

      deleteBacktestHistoryResult: async (botId, entry) => {
        const bot = get().bots[botId];
        if (!bot) return;
        try {
          await botApiCall(bot, 'delete', `/backtest/history/${entry.run_id}`);
          const list = (bot.backtestHistoryList || []).filter((r) => r.run_id !== entry.run_id);
          updateBot(set, botId, { backtestHistoryList: list });
        } catch (e) {
          console.error('deleteBacktestHistoryResult failed:', e);
          throw e;
        }
      },

      setBacktestResultKey: (botId, key) => {
        updateBot(set, botId, { selectedBacktestResultKey: key });
      },

      removeBacktestResultFromMemory: (botId, key) => {
        const bot = get().bots[botId];
        if (!bot) return;
        const { [key]: _, ...remaining } = bot.backtestHistory || {};
        const currentKey = bot.selectedBacktestResultKey;
        updateBot(set, botId, {
          backtestHistory: remaining,
          selectedBacktestResultKey: currentKey === key
            ? (Object.keys(remaining)[0] ?? '')
            : currentKey,
        });
      },

      // ── Download Data ────────────────────────────────────────────────────────
      fetchAvailablePairs: async (botId, params = {}) => {
        const bot = get().bots[botId];
        if (!bot) return [];
        try {
          const res = await botApiCall(bot, 'get', '/available_pairs', { params });
          return res.data;
        } catch (e) {
          console.error('fetchAvailablePairs failed:', e);
          return [];
        }
      },

      downloadData: async (botId, payload) => {
        const bot = get().bots[botId];
        if (!bot) return;
        try {
          const res = await botApiCall(bot, 'post', '/download_data', { data: payload });
          return res.data;
        } catch (e) {
          console.error('downloadData failed:', e);
          throw e;
        }
      },

      fetchExchanges: async (botId) => {
        const bot = get().bots[botId];
        if (!bot) return [];
        try {
          const res = await botApiCall(bot, 'get', '/exchanges');
          return res.data?.exchanges || [];
        } catch (e) {
          console.error('fetchExchanges failed:', e);
          return [];
        }
      },

      // ── Backtest market change ────────────────────────────────────────────────
      fetchBacktestMarketChange: async (botId) => {
        const bot = get().bots[botId];
        if (!bot) return null;
        try {
          const res = await botApiCall(bot, 'get', '/backtest/market_change');
          return res.data;
        } catch (e) {
          return null;
        }
      },

      // ── Strategy list / detail ────────────────────────────────────────────────
      fetchStrategyList: async (botId) => {
        const bot = get().bots[botId];
        if (!bot) return [];
        try {
          const res = await botApiCall(bot, 'get', '/strategies');
          const list = res.data?.strategies || [];
          updateBot(set, botId, { strategyList: list });
          return list;
        } catch (e) {
          console.error('fetchStrategyList failed:', e);
          return [];
        }
      },

      fetchStrategy: async (botId, strategy) => {
        const bot = get().bots[botId];
        if (!bot) return null;
        try {
          const res = await botApiCall(bot, 'get', `/strategy/${strategy}`);
          updateBot(set, botId, { strategy: res.data });
          return res.data;
        } catch (e) {
          console.error('fetchStrategy failed:', e);
          return null;
        }
      },

      getStrategyPlotConfig: async (botId) => {
        const bot = get().bots[botId];
        if (!bot) return null;
        try {
          const res = await botApiCall(bot, 'get', '/plot_config');
          return res.data;
        } catch (e) {
          console.error('getStrategyPlotConfig failed:', e);
          return null;
        }
      },

      // ── Candle Data ───────────────────────────────────────────────────────
      getPairCandles: async (botId, { pair, timeframe, columns = [] } = {}) => {
        const bot = get().bots[botId];
        if (!bot) return;
        updateBot(set, botId, { candleDataStatus: 'loading' });
        try {
          const params = { pair, timeframe, limit: 500 };
          if (columns.length) params.columns = columns.join(',');
          const res = await botApiCall(bot, 'get', '/pair_candles', { params });
          const key = `${pair}__${timeframe}`;
          updateBot(set, botId, {
            candleData: { ...get().bots[botId].candleData, [key]: { data: res.data } },
            candleDataStatus: 'success',
          });
        } catch (e) {
          console.error('getPairCandles failed:', e);
          updateBot(set, botId, { candleDataStatus: 'error' });
        }
      },

      getPairHistory: async (botId, { pair, timeframe, timerange, strategy, freqaimodel, columns = [], margin_mode, trading_mode } = {}) => {
        const bot = get().bots[botId];
        if (!bot) return;
        updateBot(set, botId, { historyStatus: 'loading' });
        try {
          const params = { pair, timeframe, timerange, strategy };
          if (freqaimodel) params.freqaimodel = freqaimodel;
          if (columns.length) params.columns = columns.join(',');
          if (margin_mode) params.margin_mode = margin_mode;
          if (trading_mode) params.trading_mode = trading_mode;
          const res = await botApiCall(bot, 'get', '/pair_history', { params });
          const key = `${pair}__${timeframe}`;
          updateBot(set, botId, {
            history: { ...get().bots[botId].history, [key]: { data: res.data } },
            historyStatus: 'success',
          });
        } catch (e) {
          console.error('getPairHistory failed:', e);
          updateBot(set, botId, { historyStatus: 'error' });
        }
      },

      setPlotMultiPairs: (botId, pairs) => {
        updateBot(set, botId, { plotMultiPairs: pairs });
      },

      // ── Background Jobs ───────────────────────────────────────────────────────
      fetchBackgroundJobs: async (botId) => {
        const bot = get().bots[botId];
        if (!bot) return [];
        try {
          const res = await botApiCall(bot, 'get', '/background');
          return res.data || [];
        } catch (e) {
          console.error('fetchBackgroundJobs failed:', e);
          return [];
        }
      },

      fetchBackgroundJob: async (botId, jobId) => {
        const bot = get().bots[botId];
        if (!bot) return null;
        try {
          const res = await botApiCall(bot, 'get', `/background/${jobId}`);
          return res.data;
        } catch (e) {
          console.error('fetchBackgroundJob failed:', e);
          return null;
        }
      },

      evaluatePairlist: async (botId, payload) => {
        const bot = get().bots[botId];
        if (!bot) return null;
        try {
          const res = await botApiCall(bot, 'post', '/pairlists/evaluate', payload);
          return res.data;
        } catch (e) {
          console.error('evaluatePairlist failed:', e);
          throw e;
        }
      },

      // ── Refresh ───────────────────────────────────────────────────────────────
      refreshBot: async (botId) => {
        const bot = get().bots[botId];
        if (!bot) return;
        set({ isLoading: true });
        try {
          const online = await get().pingBot(botId);
          if (!online) return;
          await Promise.all([
            get().fetchBotState(botId),
            get().fetchOpenTrades(botId),
            get().fetchClosedTrades(botId),
            get().fetchBalance(botId),
            get().fetchProfit(botId),
          ]);
        } finally {
          set({ isLoading: false });
        }
      },

      refreshAll: async () => {
        await Promise.all(Object.keys(get().bots).map((id) => get().refreshBot(id)));
      },

      // ── Computed getters ─────────────────────────────────────────────────────
      get activeBot() {
        const { bots, selectedBotId } = get();
        return selectedBotId ? bots[selectedBotId] : null;
      },

      get allOpenTrades() {
        return Object.values(get().bots).flatMap((bot) =>
          (bot.openTrades || []).map((t) => ({ ...t, botId: bot.id, botName: bot.name }))
        );
      },

      get allClosedTrades() {
        return Object.values(get().bots).flatMap((bot) =>
          (bot.closedTrades || []).map((t) => ({ ...t, botId: bot.id, botName: bot.name }))
        );
      },

      get allTrades() {
        return [...get().allOpenTrades, ...get().allClosedTrades];
      },

      get onlineBotCount() {
        return Object.values(get().bots).filter((b) => b.isOnline).length;
      },

      get botCount() {
        return Object.keys(get().bots).length;
      },

      get hasBots() {
        return get().botCount > 0;
      },
    }),
    {
      name: 'zuoyou-trade-storage',
      partialize: (state) => ({
        bots: Object.fromEntries(
          Object.entries(state.bots).map(([id, bot]) => [
            id,
            { id: bot.id, name: bot.name, url: bot.url, username: bot.username, password: bot.password },
          ])
        ),
        selectedBotId: state.selectedBotId,
      }),
    }
  )
);

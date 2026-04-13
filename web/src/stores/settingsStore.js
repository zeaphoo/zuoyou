import { create } from 'zustand';
import { persist } from 'zustand/middleware';

export const useSettingsStore = create(
  persist(
    (set, get) => ({
      // Theme settings
      theme: 'system',
      
      // Timezone
      timezone: Intl.DateTimeFormat().resolvedOptions().timeZone,
      
      // UI preferences
      openTradesInTitle: 'none', // 'none', 'asTitle', 'showPill'
      currency: 'USD',
      locale: 'en-US',
      
      // Profit/loss colors
      profitColor: '#22c55e',
      lossColor: '#ef4444',
      
      // Chart settings
      chartType: 'line',
      showVolume: true,
      
      // Refresh settings
      autoRefresh: true,
      refreshInterval: 30, // seconds
      
      // Notification settings
      notifications: true,
      soundAlerts: false,
      notifyEntry: true,
      notifyExit: true,
      notifyCancel: true,

      // Chart settings
      heikinAshi: false,
      candleCount: 500,
      reducedPairCalls: false,
      chartScaleSide: 'right', // 'right' | 'left'

      // Confirm dialog settings
      confirmTradeExit: true,

      // Background sync
      backgroundSync: true,

      // Multi-pane buttons
      multiPaneButtonsShowText: true,

      // Backtest additional metrics (fields to show in per-pair/tag tables)
      backtestAdditionalMetrics: [],

      // Set theme
      setTheme: (theme) => set({ theme }),

      // Set timezone
      setTimezone: (timezone) => set({ timezone }),

      // Set open trades display in title
      setOpenTradesInTitle: (value) => set({ openTradesInTitle: value }),

      // Set currency
      setCurrency: (currency) => set({ currency }),

      // Set locale
      setLocale: (locale) => set({ locale }),

      // Set profit/loss colors
      setProfitColor: (color) => set({ profitColor: color }),
      setLossColor: (color) => set({ lossColor: color }),

      // Set chart settings
      setChartType: (type) => set({ chartType: type }),
      setShowVolume: (show) => set({ showVolume: show }),

      // Set refresh settings
      setAutoRefresh: (autoRefresh) => set({ autoRefresh }),
      setRefreshInterval: (interval) => set({ refreshInterval: interval }),

      // Set notification settings
      setNotifications: (notifications) => set({ notifications }),
      setSoundAlerts: (soundAlerts) => set({ soundAlerts }),
      setNotifyEntry: (v) => set({ notifyEntry: v }),
      setNotifyExit: (v) => set({ notifyExit: v }),
      setNotifyCancel: (v) => set({ notifyCancel: v }),

      // Set chart settings
      setHeikinAshi: (v) => set({ heikinAshi: v }),
      setCandleCount: (v) => set({ candleCount: v }),
      setReducedPairCalls: (v) => set({ reducedPairCalls: v }),
      setChartScaleSide: (v) => set({ chartScaleSide: v }),

      // Confirm dialog settings
      setConfirmTradeExit: (v) => set({ confirmTradeExit: v }),

      setBackgroundSync: (v) => set({ backgroundSync: v }),
      setMultiPaneButtonsShowText: (v) => set({ multiPaneButtonsShowText: v }),
      setBacktestAdditionalMetrics: (v) => set({ backtestAdditionalMetrics: v }),

      // Update all settings at once
      updateSettings: (settings) => set(settings),

      // Reset to defaults
      resetSettings: () => {
        set({
          theme: 'system',
          timezone: Intl.DateTimeFormat().resolvedOptions().timeZone,
          openTradesInTitle: 'none',
          currency: 'USD',
          locale: 'en-US',
          profitColor: '#22c55e',
          lossColor: '#ef4444',
          chartType: 'line',
          showVolume: true,
          autoRefresh: true,
          refreshInterval: 30,
          notifications: true,
          soundAlerts: false,
          notifyEntry: true,
          notifyExit: true,
          notifyCancel: true,
          heikinAshi: false,
          candleCount: 500,
          reducedPairCalls: false,
          chartScaleSide: 'right',
          confirmTradeExit: true,
          backgroundSync: true,
          multiPaneButtonsShowText: true,
          backtestAdditionalMetrics: [],
        });
      },

      // Computed: Get CSS variables for profit/loss colors
      get cssVars() {
        return {
          '--profit-color': get().profitColor,
          '--loss-color': get().lossColor,
        };
      },

      // Get dark mode preference
      get isDarkMode() {
        const { theme } = get();
        if (theme === 'dark') return true;
        if (theme === 'light') return false;
        return window.matchMedia('(prefers-color-scheme: dark)').matches;
      },
    }),
    {
      name: 'zuoyou-settings-storage',
    }
  )
);

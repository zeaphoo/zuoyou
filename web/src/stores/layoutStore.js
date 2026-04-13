import { create } from 'zustand';
import { persist } from 'zustand/middleware';

// Default dashboard layout
const defaultDashboardLayout = [
  { i: 'dailyChart', x: 0, y: 0, w: 6, h: 8 },
  { i: 'botComparison', x: 6, y: 0, w: 6, h: 8 },
  { i: 'allOpenTrades', x: 0, y: 8, w: 6, h: 10 },
  { i: 'cumChartChart', x: 6, y: 8, w: 6, h: 8 },
  { i: 'allClosedTrades', x: 0, y: 18, w: 6, h: 10 },
  { i: 'profitDistributionChart', x: 6, y: 16, w: 6, h: 8 },
  { i: 'tradesLogChart', x: 0, y: 28, w: 12, h: 8 },
];

const defaultTradingLayout = [
  { i: 'tradeChart', x: 0, y: 0, w: 8, h: 12 },
  { i: 'openTrades', x: 8, y: 0, w: 4, h: 6 },
  { i: 'tradeHistory', x: 8, y: 6, w: 4, h: 6 },
  { i: 'pairlist', x: 0, y: 12, w: 8, h: 6 },
];

export const useLayoutStore = create(
  persist(
    (set, get) => ({
      // Dashboard layout
      dashboardLayout: defaultDashboardLayout,
      
      // Trading layout
      tradingLayout: defaultTradingLayout,
      
      // Layout lock state
      layoutLocked: false,
      
      // Current breakpoint
      currentBreakpoint: 'lg',

      // Update dashboard layout
      setDashboardLayout: (layout) => {
        set({ dashboardLayout: layout });
      },

      // Update trading layout
      setTradingLayout: (layout) => {
        set({ tradingLayout: layout });
      },

      // Toggle layout lock
      toggleLayoutLock: () => {
        set((state) => ({ layoutLocked: !state.layoutLocked }));
      },

      // Set layout locked state
      setLayoutLocked: (locked) => {
        set({ layoutLocked: locked });
      },

      // Set current breakpoint
      setBreakpoint: (breakpoint) => {
        set({ currentBreakpoint: breakpoint });
      },

      // Reset dashboard layout to default
      resetDashboardLayout: () => {
        set({ dashboardLayout: defaultDashboardLayout });
      },

      // Reset trading layout to default
      resetTradingLayout: () => {
        set({ tradingLayout: defaultTradingLayout });
      },

      // Check if layout is editable (not locked and on desktop breakpoint)
      get isLayoutEditable() {
        return !get().layoutLocked && ['lg', 'md', 'xl'].includes(get().currentBreakpoint);
      },

      // Get layout for grid item
      getGridItemLayout: (layoutType, itemId) => {
        const layout = layoutType === 'dashboard' 
          ? get().dashboardLayout 
          : get().tradingLayout;
        return layout.find((item) => item.i === itemId) || { x: 0, y: 0, w: 6, h: 6 };
      },
    }),
    {
      name: 'zuoyou-layout-storage',
    }
  )
);

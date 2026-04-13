import { create } from 'zustand';
import { persist } from 'zustand/middleware';

export const useBtStore = create(
  persist(
    (set, get) => ({
      strategy: '',
      selectedTimeframe: '',
      selectedDetailTimeframe: '',
      timerange: '',
      maxOpenTrades: null,
      stakeAmount: null,
      startingCapital: null,
      allowCache: true,
      enableProtections: false,
      stakeAmountUnlimited: false,
      freqAI: {
        enabled: false,
        model: '',
        identifier: '',
      },

      canRunBacktest: () => get().strategy !== '',

      setStrategy: (v) => set({ strategy: v }),
      setSelectedTimeframe: (v) => set({ selectedTimeframe: v }),
      setSelectedDetailTimeframe: (v) => set({ selectedDetailTimeframe: v }),
      setTimerange: (v) => set({ timerange: v }),
      setMaxOpenTrades: (v) => set({ maxOpenTrades: v }),
      setStakeAmount: (v) => set({ stakeAmount: v }),
      setStartingCapital: (v) => set({ startingCapital: v }),
      setAllowCache: (v) => set({ allowCache: v }),
      setEnableProtections: (v) => set({ enableProtections: v }),
      setStakeAmountUnlimited: (v) => set({ stakeAmountUnlimited: v }),
      setFreqAI: (patch) => set((s) => ({ freqAI: { ...s.freqAI, ...patch } })),
    }),
    { name: 'bt-store' },
  ),
);

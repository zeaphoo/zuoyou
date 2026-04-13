import { create } from 'zustand';
import { persist } from 'zustand/middleware';

export const useChartConfigStore = create(
  persist(
    (set) => ({
      strategy: '',
      useLiveData: false,
      selectedTimeframe: '1h',
      timerange: '',

      setStrategy: (v) => set({ strategy: v }),
      setUseLiveData: (v) => set({ useLiveData: v }),
      setSelectedTimeframe: (v) => set({ selectedTimeframe: v }),
      setTimerange: (v) => set({ timerange: v }),
    }),
    {
      name: 'ftUIChartSettings',
      partialize: (s) => ({ useLiveData: s.useLiveData }),
    },
  ),
);

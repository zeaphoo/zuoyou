import { create } from 'zustand';
import { persist } from 'zustand/middleware';

export const ColorPreferences = {
  GREEN_UP: 'greenUp',
  RED_UP: 'redUp',
};

export const useColorStore = create(
  persist(
    (set, get) => ({
      colorPreference: ColorPreferences.GREEN_UP,
      colorUp: '#26A69A',
      colorDown: '#EF5350',
      colorProfit: '#12bb7b',
      colorLoss: '#ef5350',

      cssVars: () => ({
        '--color-profit': get().colorProfit,
        '--color-loss': get().colorLoss,
      }),

      setColorPreference: (pref) => {
        const [colorUp, colorDown] =
          pref === ColorPreferences.GREEN_UP
            ? ['#26A69A', '#ef5350']
            : ['#ef5350', '#26A69A'];
        set({ colorPreference: pref, colorUp, colorDown });
      },

      setColorUp: (v) => set({ colorUp: v }),
      setColorDown: (v) => set({ colorDown: v }),
      setColorProfit: (v) => set({ colorProfit: v }),
      setColorLoss: (v) => set({ colorLoss: v }),
    }),
    {
      name: 'ftUIColorSettings',
      partialize: (s) => ({ colorPreference: s.colorPreference }),
      onRehydrateStorage: () => (state) => {
        if (state) {
          const [colorUp, colorDown] =
            state.colorPreference === ColorPreferences.RED_UP
              ? ['#ef5350', '#26A69A']
              : ['#26A69A', '#ef5350'];
          state.colorUp = colorUp;
          state.colorDown = colorDown;
        }
      },
    },
  ),
);

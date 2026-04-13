import { create } from 'zustand';
import { persist } from 'zustand/middleware';

export const EMPTY_PLOTCONFIG = { main_plot: {}, subplots: {} };

function deepClone(obj) {
  return JSON.parse(JSON.stringify(obj));
}

function plotConfigColumns(plotConfig) {
  const cols = [];
  if (plotConfig?.main_plot) {
    cols.push(...Object.keys(plotConfig.main_plot));
  }
  if (plotConfig?.subplots) {
    for (const sub of Object.values(plotConfig.subplots)) {
      cols.push(...Object.keys(sub));
    }
  }
  return [...new Set(cols)];
}

export const usePlotConfigStore = create(
  persist(
    (set, get) => ({
      customPlotConfigs: { default: deepClone(EMPTY_PLOTCONFIG) },
      plotConfigName: 'default',
      isEditing: false,
      editablePlotConfig: deepClone(EMPTY_PLOTCONFIG),

      // ── Getters (computed via selectors) ──────────────────────────────────
      get plotConfig() {
        const s = get();
        return (s.isEditing ? s.editablePlotConfig : s.customPlotConfigs[s.plotConfigName])
          ?? deepClone(EMPTY_PLOTCONFIG);
      },
      get availablePlotConfigNames() {
        return Object.keys(get().customPlotConfigs);
      },
      get usedColumns() {
        return plotConfigColumns(get().plotConfig ?? deepClone(EMPTY_PLOTCONFIG));
      },

      // ── Actions ───────────────────────────────────────────────────────────
      saveCustomPlotConfig: (name, plotConfig) => {
        set((s) => ({
          customPlotConfigs: { ...s.customPlotConfigs, [name]: deepClone(plotConfig) },
        }));
      },

      deletePlotConfig: (name) => {
        set((s) => {
          const configs = { ...s.customPlotConfigs };
          delete configs[name];
          const remaining = Object.keys(configs);
          return {
            customPlotConfigs: configs,
            plotConfigName: s.plotConfigName === name
              ? (remaining[remaining.length - 1] ?? 'default')
              : s.plotConfigName,
          };
        });
      },

      renamePlotConfig: (oldName, newName) => {
        set((s) => {
          const configs = { ...s.customPlotConfigs };
          configs[newName] = configs[oldName] ?? deepClone(EMPTY_PLOTCONFIG);
          delete configs[oldName];
          return {
            customPlotConfigs: configs,
            plotConfigName: newName,
          };
        });
      },

      duplicatePlotConfig: (oldName, newName) => {
        set((s) => ({
          customPlotConfigs: {
            ...s.customPlotConfigs,
            [newName]: deepClone(s.customPlotConfigs[oldName] ?? EMPTY_PLOTCONFIG),
          },
          plotConfigName: newName,
        }));
      },

      newPlotConfig: (name) => {
        const empty = deepClone(EMPTY_PLOTCONFIG);
        set((s) => ({
          customPlotConfigs: { ...s.customPlotConfigs, [name]: empty },
          plotConfigName: name,
          editablePlotConfig: deepClone(empty),
        }));
      },

      setPlotConfigName: (name) => set({ plotConfigName: name }),

      setEditablePlotConfig: (config) => set({ editablePlotConfig: deepClone(config) }),

      setIsEditing: (editing) => {
        if (editing) {
          const current = get().customPlotConfigs[get().plotConfigName];
          set({ isEditing: true, editablePlotConfig: deepClone(current ?? EMPTY_PLOTCONFIG) });
        } else {
          set({ isEditing: false });
        }
      },

      plotConfigChanged: (name = '') => {
        const s = get();
        const targetName = name || s.plotConfigName;
        if (name) set({ plotConfigName: name });
        if (s.isEditing) {
          const old = s.customPlotConfigs[targetName];
          if (old) set({ editablePlotConfig: deepClone(old) });
        }
      },
    }),
    {
      name: 'ftPlotConfig',
      partialize: (s) => ({
        customPlotConfigs: s.customPlotConfigs,
        plotConfigName: s.plotConfigName,
      }),
      onRehydrateStorage: () => (state) => {
        if (state && Object.keys(state.customPlotConfigs).length === 0) {
          state.customPlotConfigs = { default: deepClone(EMPTY_PLOTCONFIG) };
        }
      },
    }
  )
);

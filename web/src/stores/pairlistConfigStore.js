import { create } from 'zustand';
import { persist } from 'zustand/middleware';

function makeConfig({ name = '', pairlists = [], blacklist = [] } = {}) {
  return { name, pairlists, blacklist };
}

function deepClone(obj) {
  return JSON.parse(JSON.stringify(obj));
}

export const usePairlistConfigStore = create(
  persist(
    (set, get) => ({
      config: makeConfig(),
      savedConfigs: [],
      configName: '',
      evaluating: false,
      whitelist: [],
      customExchange: false,
      selectedExchange: { exchange: '', trade_mode: { trading_mode: 'spot', margin_mode: '' } },
      stakeCurrency: 'USDT',

      // ── Computed helpers ─────────────────────────────────────────────────
      get firstPairlistIsGenerator() {
        return get().config.pairlists[0]?.is_pairlist_generator === true;
      },
      get pairlistValid() {
        const s = get();
        return s.firstPairlistIsGenerator && s.config.pairlists.length > 0;
      },
      get configJSON() {
        const s = get();
        const items = s.config.pairlists.map((pl) => {
          const out = { method: pl.name || pl.method };
          for (const [k, v] of Object.entries(pl.params ?? {})) {
            if (v?.value !== undefined && v.value !== '') out[k] = v.value;
          }
          return out;
        });
        return JSON.stringify({ pairlists: items }, null, 2);
      },

      // ── Actions ───────────────────────────────────────────────────────────
      setStakeCurrency: (v) => set({ stakeCurrency: v }),
      setCustomExchange: (v) => set({ customExchange: v }),
      setSelectedExchange: (v) => set({ selectedExchange: v }),
      setEvaluating: (v) => set({ evaluating: v }),
      setWhitelist: (v) => set({ whitelist: v }),

      addToConfig: (pairlist, index) => {
        set((s) => {
          const pl = deepClone(pairlist);
          pl.showParameters = false;
          if (!pl.id) pl.id = Date.now().toString(36) + Math.random().toString(36).slice(2);
          for (const key in pl.params ?? {}) {
            if (pl.params[key]) {
              pl.params[key].value = pl.params[key].default ?? '';
            }
          }
          const list = [...s.config.pairlists];
          list.splice(index, 0, pl);
          return { config: { ...s.config, pairlists: list } };
        });
      },

      removeFromConfig: (index) => {
        set((s) => {
          const list = s.config.pairlists.filter((_, i) => i !== index);
          return { config: { ...s.config, pairlists: list } };
        });
      },

      updateInConfig: (index, updated) => {
        set((s) => {
          const list = s.config.pairlists.map((pl, i) => (i === index ? updated : pl));
          return { config: { ...s.config, pairlists: list } };
        });
      },

      moveInConfig: (from, to) => {
        set((s) => {
          const list = [...s.config.pairlists];
          const [item] = list.splice(from, 1);
          list.splice(to, 0, item);
          return { config: { ...s.config, pairlists: list } };
        });
      },

      addToBlacklist: () => {
        set((s) => ({ config: { ...s.config, blacklist: [...s.config.blacklist, ''] } }));
      },

      removeFromBlacklist: (index) => {
        set((s) => ({
          config: { ...s.config, blacklist: s.config.blacklist.filter((_, i) => i !== index) },
        }));
      },

      updateBlacklist: (index, value) => {
        set((s) => {
          const bl = [...s.config.blacklist];
          bl[index] = value;
          return { config: { ...s.config, blacklist: bl } };
        });
      },

      saveConfig: (name = '') => {
        set((s) => {
          const updatedConfig = { ...s.config, name: name || s.config.name };
          const idx = s.savedConfigs.findIndex((c) => c.name === updatedConfig.name);
          const saved = [...s.savedConfigs];
          if (idx > -1) saved[idx] = deepClone(updatedConfig);
          else saved.push(deepClone(updatedConfig));
          return { config: updatedConfig, savedConfigs: saved, configName: updatedConfig.name };
        });
      },

      newConfig: (name) => {
        set((s) => {
          const c = makeConfig({ name });
          return { config: deepClone(c), savedConfigs: [...s.savedConfigs, c], configName: name };
        });
      },

      duplicateConfig: (name = '') => {
        set((s) => {
          const c = makeConfig({ name, pairlists: deepClone(s.config.pairlists), blacklist: deepClone(s.config.blacklist) });
          return { config: deepClone(c), savedConfigs: [...s.savedConfigs, c], configName: name };
        });
      },

      deleteConfig: () => {
        set((s) => {
          const saved = s.savedConfigs.filter((c) => c.name !== s.config.name);
          const nextName = saved.length > 0 ? saved[0].name : 'default';
          const nextConfig = saved.find((c) => c.name === nextName) ?? makeConfig({ name: nextName });
          return { savedConfigs: saved, config: deepClone(nextConfig), configName: nextName };
        });
      },

      selectOrCreateConfig: (name) => {
        set((s) => {
          const found = s.savedConfigs.find((c) => c.name === name);
          if (found) return { config: deepClone(found), configName: name };
          const c = makeConfig({ name });
          return { config: deepClone(c), savedConfigs: [...s.savedConfigs, c], configName: name };
        });
      },

      isSavedConfig: (name) => get().savedConfigs.some((c) => c.name === name),
    }),
    {
      name: 'ftPairlistConfig',
      partialize: (s) => ({ savedConfigs: s.savedConfigs, configName: s.configName }),
    },
  ),
);

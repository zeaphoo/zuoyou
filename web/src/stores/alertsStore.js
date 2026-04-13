import { create } from 'zustand';

export const useAlertsStore = create((set, get) => ({
  activeMessages: [],

  addAlert: ({ title = '', message = '', severity = 'info', timeout = 5000 }) => {
    const id = Date.now() + Math.random();
    const alert = { id, title, message, severity, timeout };
    set((s) => ({ activeMessages: [...s.activeMessages, alert] }));
    if (timeout > 0) {
      setTimeout(() => get().removeAlert(id), timeout);
    }
    return id;
  },

  removeAlert: (id) => {
    set((s) => ({ activeMessages: s.activeMessages.filter((a) => a.id !== id) }));
  },

  clearAlerts: () => set({ activeMessages: [] }),
}));

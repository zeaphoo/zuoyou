import { create } from 'zustand';
import * as mgrApi from '@/api/mgrApi';

export const useMgrStore = create((set) => ({
  // ── Dashboard ─────────────────────────────────────────────────────────────
  dashboard: null,
  fetchDashboard: async () => {
    const dashboard = await mgrApi.getDashboard();
    set({ dashboard });
  },

  // ── Agents ────────────────────────────────────────────────────────────────
  agents: [],
  fetchAgents: async () => {
    const agents = await mgrApi.getAgents();
    set({ agents });
  },

  createAgent: async (data) => {
    await mgrApi.createAgent(data);
    const agents = await mgrApi.getAgents();
    set({ agents });
  },

  updateAgent: async (id, data) => {
    await mgrApi.updateAgent(id, data);
    const agents = await mgrApi.getAgents();
    set({ agents });
  },

  deleteAgent: async (id) => {
    await mgrApi.deleteAgent(id);
    const agents = await mgrApi.getAgents();
    set({ agents });
  },

  // ── Trades ────────────────────────────────────────────────────────────────
  trades: [],
  fetchTrades: async () => {
    const trades = await mgrApi.getTrades();
    set({ trades });
  },
}));

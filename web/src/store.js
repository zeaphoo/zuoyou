import { create } from 'zustand';
import { api } from './api';

export const useStore = create((set) => ({
  // Dashboard data
  dashboard: null,
  loading: false,
  error: null,

  // Fetch dashboard data
  fetchDashboard: async () => {
    set({ loading: true, error: null });
    try {
      const response = await api.getDashboard();
      set({ dashboard: response.data, loading: false });
    } catch (error) {
      set({ error: error.message, loading: false });
    }
  },

  // Agents
  agents: [],
  fetchAgents: async () => {
    set({ loading: true });
    try {
      const response = await api.getAgents();
      set({ agents: response.data, loading: false });
    } catch (error) {
      set({ error: error.message, loading: false });
    }
  },

  createAgent: async (data) => {
    try {
      await api.createAgent(data);
      const response = await api.getAgents();
      set({ agents: response.data });
    } catch (error) {
      set({ error: error.message });
    }
  },

  updateAgent: async (id, data) => {
    try {
      await api.updateAgent(id, data);
      const response = await api.getAgents();
      set({ agents: response.data });
    } catch (error) {
      set({ error: error.message });
    }
  },

  deleteAgent: async (id) => {
    try {
      await api.deleteAgent(id);
      const response = await api.getAgents();
      set({ agents: response.data });
    } catch (error) {
      set({ error: error.message });
    }
  },

  // Trades
  trades: [],
  fetchTrades: async () => {
    set({ loading: true });
    try {
      const response = await api.getTrades();
      set({ trades: response.data, loading: false });
    } catch (error) {
      set({ error: error.message, loading: false });
    }
  },
}));

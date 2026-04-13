import axios from 'axios';

const API_BASE = '/api';

export const api = {
  // Dashboard
  getDashboard: () => axios.get(`${API_BASE}/dashboard`),

  // Agents
  getAgents: () => axios.get(`${API_BASE}/agents`),
  getAgent: (id) => axios.get(`${API_BASE}/agents/${id}`),
  createAgent: (data) => axios.post(`${API_BASE}/agents`, data),
  updateAgent: (id, data) => axios.put(`${API_BASE}/agents/${id}`, data),
  deleteAgent: (id) => axios.delete(`${API_BASE}/agents/${id}`),

  // Trades
  getTrades: () => axios.get(`${API_BASE}/trades`),
  getAgentTrades: (id) => axios.get(`${API_BASE}/agents/${id}/trades`),
  getAgentPerformance: (id) => axios.get(`${API_BASE}/agents/${id}/performance`),
};

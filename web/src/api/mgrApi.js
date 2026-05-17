import { api } from '@/api/client';

// ── Auth ──────────────────────────────────────────────────────────────────────
export const login = (username, password) =>
  api.post('/api/auth/login', { username, password }).then((r) => r.data);

export const logout = () => api.post('/api/auth/logout');

export const getMe = () => api.get('/api/auth/me').then((r) => r.data);

// ── Dashboard ─────────────────────────────────────────────────────────────────
export const getDashboard = () => api.get('/api/dashboard').then((r) => r.data);

// ── Agents ────────────────────────────────────────────────────────────────────
export const getAgents = () => api.get('/api/agents').then((r) => r.data);

export const getAgent = (id) => api.get(`/api/agents/${id}`).then((r) => r.data);

export const createAgent = (data) =>
  api.post('/api/agents', data).then((r) => r.data);

export const updateAgent = (id, data) =>
  api.put(`/api/agents/${id}`, data).then((r) => r.data);

export const deleteAgent = (id) => api.delete(`/api/agents/${id}`);

// ── Trades ────────────────────────────────────────────────────────────────────
export const getTrades = () => api.get('/api/trades').then((r) => r.data);

export const getAgentTrades = (id) =>
  api.get(`/api/agents/${id}/trades`).then((r) => r.data);

export const getAgentPerformance = (id) =>
  api.get(`/api/agents/${id}/performance`).then((r) => r.data);

// ── Freqtrade helpers (proxied via mgr) ───────────────────────────────────────
export const ftStart = (id) => api.post(`/api/agents/${id}/freqtrade/start`).then((r) => r.data);

export const ftStop = (id) => api.post(`/api/agents/${id}/freqtrade/stop`).then((r) => r.data);

export const ftStatus = (id) => api.get(`/api/agents/${id}/freqtrade/status`).then((r) => r.data);

export const ftLogs = (id, limit = 100) =>
  api.get(`/api/agents/${id}/logs`, { params: { limit } }).then((r) => r.data);

export const ftOpenTrades = (id) =>
  api.get(`/api/agents/${id}/open_trades`).then((r) => r.data);

export const ftBalance = (id) =>
  api.get(`/api/agents/${id}/balance`).then((r) => r.data);

export const ftProfit = (id) =>
  api.get(`/api/agents/${id}/profit`).then((r) => r.data);

export const ftClosedTrades = (id, limit = 50, offset = 0) =>
  api.get(`/api/agents/${id}/closed_trades`, { params: { limit, offset } }).then((r) => r.data);

export const ftForceExit = (id, tradeId, ordertype, amount) =>
  api.post(`/api/agents/${id}/forceexit`, { trade_id: tradeId, ordertype, amount }).then((r) => r.data);

export const ftPerformance = (id) =>
  api.get(`/api/agents/${id}/ft_performance`).then((r) => r.data);

export const ftWhitelist = (id) =>
  api.get(`/api/agents/${id}/whitelist`).then((r) => r.data);

export const ftShowConfig = (id) =>
  api.get(`/api/agents/${id}/show_config`).then((r) => r.data);

export const ftReloadConfig = (id) =>
  api.post(`/api/agents/${id}/reload_config`).then((r) => r.data);

export const ftPairCandles = (id, { pair, timeframe, limit = 500 }) =>
  api.get(`/api/agents/${id}/pair_candles`, { params: { pair, timeframe, limit } }).then((r) => r.data);

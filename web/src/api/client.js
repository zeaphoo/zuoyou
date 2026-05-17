import axios from 'axios';

// Create axios instance with default config
const api = axios.create({
  timeout: 30000,
  headers: {
    'Content-Type': 'application/json',
  },
});

// Request interceptor: attach JWT token
api.interceptors.request.use(
  (config) => {
    const token = localStorage.getItem('token');
    if (token) {
      config.headers.Authorization = `Bearer ${token}`;
    }
    return config;
  },
  (error) => {
    return Promise.reject(error);
  }
);

// Response interceptor: 401 auto-redirect to login
api.interceptors.response.use(
  (response) => response,
  (error) => {
    if (error.response?.status === 401) {
      localStorage.removeItem('token');
      localStorage.removeItem('user');
      window.location.href = '/login';
    }
    return Promise.reject(error);
  }
);

// Export the api instance
export { api };

// Helper functions for common operations
export const fetchWithAuth = async (url, options = {}) => {
  const { auth, ...rest } = options;
  const headers = {
    ...(auth && {
      Authorization: `Basic ${btoa(`${auth.username}:${auth.password}`)}`,
    }),
    ...rest.headers,
  };

  return api({
    url,
    headers,
    ...rest,
  });
};

// WebSocket helper
export const createWebSocket = (url, onMessage, onError, onClose) => {
  const ws = new WebSocket(url);
  
  ws.onopen = () => {
    console.log('WebSocket connected:', url);
  };
  
  ws.onmessage = (event) => {
    const data = JSON.parse(event.data);
    onMessage?.(data);
  };
  
  ws.onerror = (error) => {
    console.error('WebSocket error:', error);
    onError?.(error);
  };
  
  ws.onclose = () => {
    console.log('WebSocket closed:', url);
    onClose?.();
  };
  
  return ws;
};

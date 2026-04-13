import axios from 'axios';

// Create axios instance with default config
const api = axios.create({
  timeout: 30000,
  headers: {
    'Content-Type': 'application/json',
  },
});

// Request interceptor for logging and auth
api.interceptors.request.use(
  (config) => {
    console.log(`API Request: ${config.method?.toUpperCase()} ${config.url}`);
    return config;
  },
  (error) => {
    return Promise.reject(error);
  }
);

// Response interceptor for error handling
api.interceptors.response.use(
  (response) => response,
  (error) => {
    if (error.response) {
      // Server responded with error status
      console.error('API Error:', error.response.status, error.response.data);
    } else if (error.request) {
      // Request was made but no response received
      console.error('API Error: No response received');
    } else {
      // Error in setting up the request
      console.error('API Error:', error.message);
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

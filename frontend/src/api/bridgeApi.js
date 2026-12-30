const DEFAULT_API_URL = import.meta.env.VITE_BRIDGE_URL || 'http://127.0.0.1:8765';
const TOKEN_KEY = 'vivio_bridge_token';

export function getBridgeToken() {
  return localStorage.getItem(TOKEN_KEY) || '';
}

export function setBridgeToken(token) {
  if (token) {
    localStorage.setItem(TOKEN_KEY, token);
  } else {
    localStorage.removeItem(TOKEN_KEY);
  }
}

async function request(path, options = {}) {
  const token = getBridgeToken();
  const headers = {
    'Content-Type': 'application/json',
    ...(token ? { Authorization: `Bearer ${token}` } : {}),
    ...(options.headers || {}),
  };

  const response = await fetch(`${DEFAULT_API_URL}${path}`, {
    ...options,
    headers,
  });

  if (response.status === 204) return null;
  const data = await response.json().catch(() => null);
  if (!response.ok) {
    throw new Error(data?.error || `HTTP ${response.status}`);
  }
  return data;
}

export const bridgeApi = {
  login: async (email, password) => {
    const res = await request('/api/auth/login', {
      method: 'POST',
      body: JSON.stringify({ email, password }),
    });
    setBridgeToken(res.token);
    return res;
  },
  me: () => request('/api/auth/me'),
  logout: async () => {
    await request('/api/auth/logout', { method: 'POST' });
    setBridgeToken('');
  },
  getPatients: () => request('/api/patients'),
  createPatient: (patient) =>
    request('/api/patients', { method: 'POST', body: JSON.stringify(patient) }),
  updatePatient: (id, patient) =>
    request(`/api/patients/${encodeURIComponent(id)}`, {
      method: 'PUT',
      body: JSON.stringify(patient),
    }),
  deletePatient: (id) =>
    request(`/api/patients/${encodeURIComponent(id)}`, { method: 'DELETE' }),
  getSessions: () => request('/api/sessions'),
  createSession: (session) =>
    request('/api/sessions', { method: 'POST', body: JSON.stringify(session) }),
  updateSession: (id, session) =>
    request(`/api/sessions/${encodeURIComponent(id)}`, {
      method: 'PUT',
      body: JSON.stringify(session),
    }),
  deleteSession: (id) =>
    request(`/api/sessions/${encodeURIComponent(id)}`, { method: 'DELETE' }),
};

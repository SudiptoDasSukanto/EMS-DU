// Tiny fetch wrapper: adds the login token, unwraps `{ error }` responses.

const TOKEN_KEY = 'ems_token';

export function getToken(): string | null {
  try { return typeof window === 'undefined' ? null : localStorage.getItem(TOKEN_KEY); } catch { return null; }
}
export function setToken(t: string | null) {
  try { if (t) localStorage.setItem(TOKEN_KEY, t); else localStorage.removeItem(TOKEN_KEY); } catch { /* private mode */ }
}

export class ApiError extends Error {
  status: number;
  constructor(msg: string, status: number) { super(msg); this.status = status; }
}

export async function api<T = any>(path: string, method = 'GET', body?: unknown): Promise<T> {
  const token = getToken();
  const res = await fetch('/api' + path, {
    method,
    headers: { 'Content-Type': 'application/json', ...(token ? { Authorization: `Bearer ${token}` } : {}) },
    body: body === undefined ? undefined : JSON.stringify(body),
    cache: 'no-store',
  });
  const data = await res.json().catch(() => ({}));
  if (res.status === 401 && typeof window !== 'undefined' && !location.pathname.startsWith('/login')) {
    setToken(null);
    location.href = '/login';
  }
  if (!res.ok) throw new ApiError((data && data.error) || res.statusText || 'Request failed', res.status);
  return data as T;
}

export const get = <T = any>(p: string) => api<T>(p);
export const post = <T = any>(p: string, b: unknown = {}) => api<T>(p, 'POST', b);
export const put = <T = any>(p: string, b: unknown = {}) => api<T>(p, 'PUT', b);
export const patch = <T = any>(p: string, b: unknown = {}) => api<T>(p, 'PATCH', b);
export const del = <T = any>(p: string) => api<T>(p, 'DELETE');

'use client';
// App-wide state: logged-in user, reference data, modal, toast, and a
// "version" counter – every mutation bumps it so all visible data reloads.

import { createContext, useCallback, useContext, useEffect, useState, type ReactNode } from 'react';
import { get } from '@/lib/api';

export type Me = {
  user: { id: number; username: string; display_name: string; role: string; department_id?: number; faculty_id?: number; hall_id?: number; teacher_id?: number; student_id?: number };
  role_tag: string;
  demo_mode: boolean;
  duties: null | { chair: number; tab: number; scripts: number; courses: number; invig: number };
};

export type Refs = { faculties: any[]; departments: any[]; halls: any[]; teachers: any[] };

type Ctx = {
  me: Me;
  refs: Refs;
  version: number;
  bump: () => void;
  toast: (msg: string, tone?: string) => void;
  openModal: (title: string, body: ReactNode) => void;
  closeModal: () => void;
  /** run a mutation: confirm → call → toast message → close modal → reload everything */
  run: (fn: () => Promise<any>, opts?: { confirm?: string; after?: (res: any) => void; keepModal?: boolean }) => Promise<void>;
};

export const AppCtx = createContext<Ctx>(null as any);
export const useApp = () => useContext(AppCtx);

/** GET `path` and reload it after every mutation. `path = null` skips the request. */
export function useData<T = any>(path: string | null) {
  const { version } = useApp();
  const [data, setData] = useState<T | null>(null);
  const [error, setError] = useState<string | null>(null);
  const load = useCallback(() => {
    if (!path) return;
    let live = true;
    get<T>(path)
      .then((d) => { if (live) { setData(d); setError(null); } })
      .catch((e) => { if (live) setError(e.message); });
    return () => { live = false; };
  }, [path]);
  useEffect(() => load(), [load, version]);
  return { data, error };
}

/* ---------- reference-data lookups (same helpers as the prototype) ---------- */
export function useLookups() {
  const { refs } = useApp();
  const T = (id?: number | null) => refs.teachers.find((t) => t.id === id);
  const dept = (id?: number | null) => refs.departments.find((d) => d.id === id) || { name: '—', code: '—' };
  const fac = (id?: number | null) => refs.faculties.find((f) => f.id === id) || { name: '—' };
  const hall = (id?: number | null) => refs.halls.find((h) => h.id === id) || { name: '—' };
  const tName = (id?: number | null) => T(id)?.name || '—';
  const tDesc = (id?: number | null) => {
    const t = T(id);
    if (!t) return '—';
    return `${t.designation}, ${t.department_id ? dept(t.department_id).code : t.organization}`;
  };
  const tOrg = (t: any) => (t.department_id ? dept(t.department_id).name : t.organization);
  return { T, dept, fac, hall, tName, tDesc, tOrg };
}

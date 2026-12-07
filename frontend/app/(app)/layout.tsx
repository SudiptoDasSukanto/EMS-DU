'use client';
// Signed-in shell: top bar (Simulate as / Reset data), sidebar, modal, toast.

import { useCallback, useEffect, useRef, useState, type ReactNode } from 'react';
import Link from 'next/link';
import { usePathname, useRouter } from 'next/navigation';
import { get, getToken, post, setToken } from '@/lib/api';
import { AppCtx, type Me, type Refs } from '@/components/ctx';
import { groupUsers, navFor } from '@/components/nav';

export default function AppLayout({ children }: { children: ReactNode }) {
  const router = useRouter();
  const path = usePathname();
  const [me, setMe] = useState<Me | null>(null);
  const [refs, setRefs] = useState<Refs | null>(null);
  const [users, setUsers] = useState<any[]>([]);
  const [version, setVersion] = useState(0);
  const [modal, setModal] = useState<{ title: string; body: ReactNode } | null>(null);
  const [toastMsg, setToastMsg] = useState<{ msg: string; tone: string; show: boolean }>({ msg: '', tone: 'ok', show: false });
  const [navOpen, setNavOpen] = useState(false);
  const timer = useRef<any>(null);

  const toast = useCallback((msg: string, tone = 'ok') => {
    setToastMsg({ msg, tone, show: true });
    clearTimeout(timer.current);
    timer.current = setTimeout(() => setToastMsg((t) => ({ ...t, show: false })), 2600);
  }, []);

  const loadMe = useCallback(async () => {
    const [m, r] = await Promise.all([get<Me>('/auth/me'), get<Refs>('/refs')]);
    setMe(m); setRefs(r);
    if (m.demo_mode) get('/auth/users').then(setUsers).catch(() => {});
  }, []);

  useEffect(() => {
    if (!getToken()) { router.replace('/login'); return; }
    loadMe().catch(() => {});
  }, [loadMe, router]);

  // menu, duties and teacher list can change after any action
  useEffect(() => { if (version) loadMe().catch(() => {}); }, [version, loadMe]);
  useEffect(() => { setNavOpen(false); window.scrollTo(0, 0); }, [path]);
  useEffect(() => {
    const k = (e: KeyboardEvent) => { if (e.key === 'Escape') setModal(null); };
    document.addEventListener('keydown', k);
    return () => document.removeEventListener('keydown', k);
  }, []);

  const bump = useCallback(() => setVersion((v) => v + 1), []);
  const openModal = useCallback((title: string, body: ReactNode) => setModal({ title, body }), []);
  const closeModal = useCallback(() => setModal(null), []);
  const run = useCallback(async (fn: () => Promise<any>, opts: { confirm?: string; after?: (r: any) => void; keepModal?: boolean } = {}) => {
    if (opts.confirm && !window.confirm(opts.confirm)) return;
    try {
      const res = await fn();
      if (!opts.keepModal) setModal(null);
      if (res?.message) toast(res.message);
      bump();
      opts.after?.(res);
    } catch (e: any) {
      toast(e.message, 'bad');
      bump(); // e.g. "draft saved" errors still changed data
    }
  }, [toast, bump]);

  async function switchUser(id: string) {
    try {
      const r = await post('/auth/switch', { user_id: Number(id) });
      setToken(r.token);
      router.push('/');
      await loadMe();
      bump();
      toast('Now simulating: ' + r.user.display_name);
    } catch (e: any) { toast(e.message, 'bad'); }
  }
  async function reset() {
    if (!window.confirm('Restore the original test data? All changes in the database will be lost.')) return;
    try { await post('/admin/reset'); router.push('/'); await loadMe(); bump(); toast('Test data restored'); }
    catch (e: any) { toast(e.message, 'bad'); }
  }
  function logout() { setToken(null); location.href = '/login'; }

  if (!me || !refs) return <div className="loading">Loading…</div>;

  const nav = navFor(me).map(([href, label, icon]) => {
    const active = href === path || (href !== '/' && path.startsWith(href));
    return <Link key={href} href={href} className={active ? 'active' : ''}><span className="ico">{icon}</span>{label}</Link>;
  });

  return (
    <AppCtx.Provider value={{ me, refs, version, bump, toast, openModal, closeModal, run }}>
      <header className="topbar">
        <button className="menu-btn" aria-label="Menu" onClick={() => setNavOpen((o) => !o)}>☰</button>
        <div className="brand"><span className="logo">EMS</span><span className="brand-text">Exam Management System<small>Rust · Actix · PostgreSQL · Next.js</small></span></div>
        <div className="who">
          {me.demo_mode ? (
            <>
              <label htmlFor="userSel">Simulate as</label>
              <select id="userSel" value={String(me.user.id)} onChange={(e) => switchUser(e.target.value)}>
                {groupUsers(users).map(([g, list]) => (
                  <optgroup key={g} label={g}>{list.map((u) => <option key={u.id} value={u.id}>{u.display_name}</option>)}</optgroup>
                ))}
              </select>
              <button className="btn ghost sm" title="Restore the original test data" onClick={reset}>Reset data</button>
            </>
          ) : (
            <span className="uname">{me.user.display_name}</span>
          )}
          <button className="btn ghost sm" onClick={logout}>Log out</button>
        </div>
      </header>
      <div className="shell">
        <nav className={'side' + (navOpen ? ' open' : '')}>
          <div className="role-tag">{me.role_tag}</div>
          {nav}
          <div className="side-foot">Data is stored in PostgreSQL.</div>
        </nav>
        <main className="main">{children}</main>
      </div>
      <div className={'modal' + (modal ? ' show' : '')} onClick={(e) => { if (e.target === e.currentTarget) setModal(null); }}>
        {modal && (
          <div className="modal-box" role="dialog" aria-modal="true">
            <div className="modal-head"><h3>{modal.title}</h3><button className="x" aria-label="Close" onClick={() => setModal(null)}>×</button></div>
            <div className="modal-body">{modal.body}</div>
          </div>
        )}
      </div>
      <div className={`toast ${toastMsg.show ? 'show' : ''} ${toastMsg.tone}`} role="status" aria-live="polite">{toastMsg.msg}</div>
    </AppCtx.Provider>
  );
}

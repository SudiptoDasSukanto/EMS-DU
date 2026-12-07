'use client';
import { useEffect, useState } from 'react';
import { get, post, setToken } from '@/lib/api';
import { groupUsers } from '@/components/nav';

export default function LoginPage() {
  const [demo, setDemo] = useState(false);
  const [users, setUsers] = useState<any[]>([]);
  const [err, setErr] = useState('');
  const [busy, setBusy] = useState(false);

  useEffect(() => {
    get('/config')
      .then((c) => {
        setDemo(c.demo_mode);
        if (c.demo_mode) get('/auth/users').then(setUsers).catch(() => {});
      })
      .catch(() => setErr('Cannot reach the API. Is the backend running on port 8080?'));
  }, []);

  const done = (r: any) => { setToken(r.token); location.href = '/'; };

  async function login(e: React.FormEvent<HTMLFormElement>) {
    e.preventDefault();
    const f = new FormData(e.currentTarget);
    setBusy(true); setErr('');
    try { done(await post('/auth/login', { username: f.get('username'), password: f.get('password') })); }
    catch (x: any) { setErr(x.message); setBusy(false); }
  }
  async function asUser(id: number) {
    try { done(await post('/auth/switch', { user_id: id })); } catch (x: any) { setErr(x.message); }
  }

  return (
    <div className="login-wrap">
      <div className="login-box">
        <form className="card" onSubmit={login}>
          <div className="login-brand"><span className="logo">EMS</span><div><b>Exam Management System</b><div className="muted">University of Dhaka · sign in</div></div></div>
          {err && <div className="note bad">{err}</div>}
          <div className="fields" style={{ gridTemplateColumns: '1fr' }}>
            <label className="f">Username<input name="username" required autoFocus placeholder="e.g. dept_demet" /></label>
            <label className="f">Password<input name="password" type="password" required placeholder="password" /></label>
          </div>
          <div className="btn-row"><button className="btn" disabled={busy}>{busy ? 'Signing in…' : 'Sign in'}</button></div>
          <p className="muted" style={{ marginTop: 14 }}>All demo accounts use the password <b>password</b>.</p>
        </form>
        {demo && (
          <div className="card">
            <h3>Demo mode – sign in as</h3>
            <div className="demo-users">
              {groupUsers(users).map(([g, list]) => (
                <div key={g}>
                  <div className="grp">{g}</div>
                  {list.map((u) => (
                    <button key={u.id} type="button" onClick={() => asUser(u.id)} style={{ width: '100%', marginBottom: 4 }}>
                      {u.display_name} <span className="muted">({u.username})</span>
                    </button>
                  ))}
                </div>
              ))}
            </div>
          </div>
        )}
      </div>
    </div>
  );
}

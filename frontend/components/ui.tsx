'use client';
// UI building blocks – same markup/classes as the prototype's pageHead(), table(), badge() …

import Link from 'next/link';
import type { ReactNode } from 'react';
import { TONE, label, fmtDate } from '@/lib/format';

export function Badge({ s, text }: { s: string; text?: string }) {
  return <span className={'badge ' + (TONE[s] || 'warn')}>{text ?? label(s)}</span>;
}

export function PageHead({ title, sub, actions }: { title: ReactNode; sub?: ReactNode; actions?: ReactNode }) {
  return (
    <div className="page-head">
      <div><h1>{title}</h1>{sub ? <p className="sub">{sub}</p> : null}</div>
      <div className="actions">{actions}</div>
    </div>
  );
}

export function Table({ headers, rows, empty = 'Nothing here yet.' }: { headers: ReactNode[]; rows: ReactNode[][]; empty?: string }) {
  if (!rows.length) return <div className="empty-row">{empty}</div>;
  return (
    <div className="table-wrap">
      <table>
        <thead><tr>{headers.map((h, i) => <th key={i}>{h}</th>)}</tr></thead>
        <tbody>{rows.map((r, i) => <tr key={i}>{r.map((c, j) => <td key={j}>{c ?? ''}</td>)}</tr>)}</tbody>
      </table>
    </div>
  );
}

export function StatCard({ label: l, value, href, alert }: { label: string; value: ReactNode; href: string; alert?: boolean }) {
  return <Link className={'stat ' + (alert ? 'alert' : '')} href={href}><div className="stat-v">{value}</div><div className="stat-l">{l}</div></Link>;
}

export function Timeline({ log }: { log: any[] }) {
  if (!log || !log.length) return <div className="empty-row">No activity yet.</div>;
  return (
    <ol className="timeline">
      {log.slice().reverse().map((l, i) => (
        <li key={i}><div className="tl-date">{fmtDate(l.at)}</div><div><b>{l.action}</b><div className="muted">{l.by_name}</div></div></li>
      ))}
    </ol>
  );
}

export function MiniFlow({ exam }: { exam: any }) {
  return <div className="mini-flow" title="Progress">{exam.steps.map((s: any, i: number) => <span key={i} className={s.state} />)}</div>;
}

export function NextStep({ exam }: { exam: any }) {
  const s = exam.next_step;
  return s ? <>{s.title} <span className="muted">· {s.who}</span></> : <b>Complete</b>;
}

export function ExamHeader({ e }: { e: any }) {
  return (
    <div className="exam-head card">
      <div>
        <div className="eyebrow">{e.department.name}</div>
        <h2>{e.title}</h2>
        <div className="muted">{e.program} · {e.year_sem} · Session {e.session}</div>
      </div>
      <div className="chips">
        <div><small>Committee</small><Badge s={e.committee_status} /></div>
        <div><small>Routine</small><Badge s={e.routine_status} /></div>
        <div><small>Form fill-up</small><Badge s={e.ff_status} /></div>
        <div><small>Result</small><Badge s={e.result_status} /></div>
      </div>
    </div>
  );
}

/** wraps a page: shows loading / error until data is there */
export function Load({ data, error, children }: { data: any; error: string | null; children: () => ReactNode }) {
  if (error) return <div className="card empty"><h2>Not available</h2><p>{error}</p><p><Link href="/">Back to the dashboard</Link></p></div>;
  if (!data) return <div className="loading">Loading…</div>;
  return <>{children()}</>;
}

export function NotFound() {
  return <div className="card empty"><h2>Not available for this role</h2><p>Switch user in the top bar, or go to the <Link href="/">dashboard</Link>.</p></div>;
}

/** cancel button for modal forms */
export function Cancel({ onClick }: { onClick: () => void }) {
  return <button type="button" className="btn ghost" onClick={onClick}>Cancel</button>;
}

export function PrintBtn({ ghost }: { ghost?: boolean }) {
  return <button className={'btn ' + (ghost ? 'ghost' : '')} onClick={() => window.print()}>Print</button>;
}

/** <select> of teachers: "Name — Designation, DEPT" */
export function TeacherSelect({ name = 'teacher_id', ids, T, dept, placeholder = 'Select teacher', required = true }:
  { name?: string; ids: number[]; T: (id: number) => any; dept: (id: number) => any; placeholder?: string; required?: boolean }) {
  return (
    <select name={name} required={required} defaultValue="">
      <option value="">{placeholder}</option>
      {ids.map((id) => { const t = T(id); if (!t) return null;
        return <option key={id} value={id}>{t.name} — {t.designation}, {t.department_id ? dept(t.department_id).code : t.organization}</option>; })}
    </select>
  );
}

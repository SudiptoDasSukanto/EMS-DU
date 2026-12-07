'use client';
// Hall (provost office) and student views.

import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { useApp, useData } from '../ctx';
import { Badge, Load, PageHead, Table } from '../ui';
import { AdmitCard, useLoadModal } from '../docs';
import { fmtDate, label } from '@/lib/format';
import { get, post } from '@/lib/api';

function useAdmitCard() {
  const loadModal = useLoadModal();
  return (appId: number) => loadModal('Admit card', () => get(`/applications/${appId}/admit-card`), (a) => <AdmitCard a={a} />);
}

/* ============ HALL ============ */
export function HallDashboard() {
  const { data, error } = useData<any>('/hall/applications');
  const { run } = useApp();
  return (
    <Load data={data} error={error}>{() => <>
      <PageHead title={'Form Fill-up Approval – ' + (data.hall?.name || '')} sub="Confirm hall residency and clearance of dues for students attached to this hall." />
      {data.exams.length ? data.exams.map((x: any) => (
        <div className="card" key={x.exam_id}>
          <div className="card-head"><h2>{x.exam_title}</h2><button className="btn sm ok" onClick={() => run(() => post(`/hall/exams/${x.exam_id}/approve-all`))}>Approve all pending</button></div>
          <Table headers={['Roll', 'Registration', 'Student', 'Dept', 'Department decision', 'Hall', '']} rows={x.applications.map((a: any) => [
            a.roll, a.student.registration_no, <b>{a.student.name}</b>, a.student.department_code, <Badge s={a.dept_status} />, <Badge s={a.hall_status} />,
            a.hall_status === 'Pending'
              ? <div className="actions"><button className="btn sm ok" onClick={() => run(() => post(`/hall/applications/${a.id}/decision`, { status: 'Approved' }))}>Approve</button>
                <button className="btn sm danger" onClick={() => run(() => post(`/hall/applications/${a.id}/decision`, { status: 'Rejected' }), { confirm: 'Reject this application (e.g. hall dues unpaid)?' })}>Reject</button></div>
              : <button className="btn sm ghost" onClick={() => run(() => post(`/hall/applications/${a.id}/decision`, { status: 'Pending' }))}>Undo</button>])} />
        </div>
      )) : <div className="card empty-row">No form fill-up applications from students of this hall yet.</div>}
    </>}</Load>
  );
}

export function HallAdmit() {
  const { data, error } = useData<any[]>('/hall/admit-cards');
  const admit = useAdmitCard();
  return (
    <Load data={data} error={error}>{() => <>
      <PageHead title="Admit Cards" sub="Available for eligible students once the routine is approved." />
      <div className="card"><Table headers={['Roll', 'Student', 'Exam', '']} empty="No eligible students yet." rows={data.map((r) => [
        r.roll, <b>{r.student_name}</b>, r.exam_title, <button className="btn sm ghost" onClick={() => admit(r.application_id)}>Admit card</button>])} /></div>
    </>}</Load>
  );
}

/* ============ STUDENT ============ */
export function StudentDashboard() {
  const { data, error } = useData<any>('/student/dashboard');
  const admit = useAdmitCard();
  return (
    <Load data={data} error={error}>{() => { const p = data.profile, s = p.student, e = data.exam, a = data.application;
      let body: React.ReactNode;
      if (!e) body = <div className="card empty-row">Your department has not created an exam yet.</div>;
      else {
        const steps: [string, string, string][] = [
          ['Form fill-up window', e.ff_status === 'Approved' ? `${fmtDate(e.ff_start)} – ${fmtDate(e.ff_close)}` : 'Not open yet', e.ff_status === 'Approved' ? 'Open' : 'Pending'],
          ['Application submitted', a ? fmtDate(a.applied_at) : '—', a ? 'Submitted' : 'Pending'],
          [`Department (attendance ${s.attendance}%)`, a ? label(a.dept_status) : '—', a ? a.dept_status : 'Pending'],
          ['Hall clearance', a ? label(a.hall_status) : '—', a ? a.hall_status : 'Pending'],
          ['Fine (non/dis-collegiate)', a ? label(a.fee_status || 'Not_Required') : '—', a ? a.fee_status || 'Pending' : 'Pending'],
        ];
        let action: React.ReactNode = null;
        if (data.can_apply) action = <Link className="btn ok" href={`/s/apply/${e.id}`}>Fill up the form</Link>;
        else if (data.window_closed) action = <div className="note warn">The form fill-up window is closed.</div>;
        else if (!a) action = <div className="note">Form fill-up is not open yet. You will be able to apply once the Exam Controller Office opens it.</div>;
        body = (
          <div className="card">
            <div className="card-head"><div><div className="eyebrow">{p.program}</div><h2>{e.title}</h2></div>
              {a && <div><small>Exam roll</small><div style={{ fontSize: 22, fontWeight: 700 }}>{a.roll}</div></div>}</div>
            <Table headers={['Step', 'Detail', 'Status']} rows={steps.map(([x, y, z]) => [x, y, <Badge s={z} />])} />
            <div className="btn-row">{action}
              {data.admit_card && <button className="btn ghost" onClick={() => admit(a.id)}>Admit card</button>}
              {data.result && <Link className="btn" href={`/s/result/${e.id}`}>View result</Link>}</div>
            {a?.fee_status === 'Due' && <div className="note warn" style={{ marginTop: 12 }}>You are non/dis-collegiate. Pay the fine at the bank; the ECO records the payment.</div>}
          </div>
        );
      }
      return <><PageHead title={s.name} sub={`${s.registration_no} · ${p.hall_name}`} />{body}</>; }}</Load>
  );
}

export function StudentApply({ id }: { id: string }) {
  const { data, error } = useData<any>(`/student/apply/${id}`);
  const { run } = useApp();
  const router = useRouter();
  return (
    <Load data={data} error={error}>{() => { const s = data.student, n = data.courses.length; return <>
      <PageHead title="Form Fill-up" sub={data.exam_title} actions={<Link className="btn ghost" href="/">Back</Link>} />
      <form className="card" onSubmit={(ev) => { ev.preventDefault(); run(() => post(`/student/apply/${id}`), { after: () => router.push('/') }); }}>
        <div className="kv"><b>Name</b><span>{s.name}</span><b>Registration</b><span>{s.registration_no}</span><b>Hall</b><span>{data.hall_name}</span><b>Attendance</b><span>{s.attendance}%</span></div>
        <Table headers={['Course', 'Title', 'Credit']} rows={data.courses.map((c: any) => [c.code, c.title, c.credit])} />
        <div className="kv" style={{ marginTop: 14 }}><b>Exam fee</b><span>Tk {data.fee} (Tk 50 × {n} courses + Tk 200 centre fee)</span></div>
        <label className="f"><span><input type="checkbox" name="agree" required /> I confirm the information above is correct.</span></label>
        <div className="btn-row"><button className="btn ok">Submit form</button></div>
      </form>
    </>; }}</Load>
  );
}

export function StudentResult({ id }: { id: string }) {
  const { data, error } = useData<any>(`/student/result/${id}`);
  return (
    <Load data={data} error={error}>{() => <>
      <PageHead title="Result" sub={data.exam_title} actions={<Link className="btn ghost" href="/">Back</Link>} />
      <div className="card">
        <div className="kv"><b>Exam roll</b><span>{data.roll}</span><b>Name</b><span>{data.name}</span><b>GPA</b><span style={{ fontSize: 20, fontWeight: 700 }}>{data.gpa ?? '—'}</span></div>
        <Table headers={['Course', 'Title', 'Credit', 'Grade', 'Grade point']} rows={data.courses.map((c: any) => [c.code, c.title, c.credit, c.letter ?? '—', c.gp ?? '—'])} />
      </div>
    </>}</Load>
  );
}

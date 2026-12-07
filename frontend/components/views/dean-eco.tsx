'use client';
// Dean and Exam Controller Office (ECO) views.

import Link from 'next/link';
import { useApp, useData, useLookups } from '../ctx';
import { Badge, Cancel, ExamHeader, Load, PageHead, PrintBtn, StatCard, Table, Timeline } from '../ui';
import { CommitteeTable, PanelMembersTable, RoutineDoc, TabSheet, useLoadModal } from '../docs';
import { ExamProgressTable } from './common';
import { fmtDate, formValues, label, submitter, todayStr } from '@/lib/format';
import { get, post } from '@/lib/api';

/* ============ DEAN ============ */
export function DeanDashboard() {
  const { data, error } = useData<any>('/dean/dashboard');
  return (
    <Load data={data} error={error}>{() => <>
      <PageHead title={'Dean – ' + (data.faculty?.name || '')} sub="Approve departmental examiner panels and recommend exam committees to the Academic Committee." />
      <div className="stats">
        <StatCard label="Examiner panels awaiting approval" value={data.panels_waiting} href="/dean/panel" alert={data.panels_waiting > 0} />
        <StatCard label="Committees to recommend" value={data.committees_to_recommend} href="/dean/committees" alert={data.committees_to_recommend > 0} />
        <StatCard label="Awaiting Academic Committee decision" value={data.awaiting_ac} href="/dean/committees" alert={data.awaiting_ac > 0} />
      </div>
      <div className="card"><h2>Exams in this faculty</h2><ExamProgressTable exams={data.exams} dept /></div>
    </>}</Load>
  );
}

export function DeanPanel() {
  const { data, error } = useData<any>('/dean/panel');
  const { run, openModal } = useApp();
  const loadModal = useLoadModal();
  const viewPanel = (sid: number, d: any) => loadModal(`${d.name} – examiner panel`,
    () => get(`/panel-sessions/${sid}/members?department_id=${d.id}`), (r) => <PanelMembersTable members={r.members} />);
  const printPanel = (s: any) => loadModal('Examiner panel list', () => get(`/panel-sessions/${s.id}/members?faculty_id=${data.faculty.id}`), (r) => <>
    <div className="doc"><div className="doc-head"><h2>University of Dhaka</h2><p>{data.faculty.name}</p><p><b>Examiner Panel – Session {s.year}–{s.year + 1}</b></p></div>
      <PanelMembersTable members={r.members} /></div>
    <div className="btn-row no-print"><PrintBtn /></div></>);
  const returnPanel = (id: number) => openModal('Return panel to department', <ReasonForm label="Return" placeholder="e.g. Add at least two external examiners"
    onSubmit={(note) => run(() => post(`/dean/panel-departments/${id}/return`, { note }))} />);
  return (
    <Load data={data} error={error}>{() => <>
      <PageHead title="Examiner Panel Approval" sub="Approve each department's panel, then forward the whole faculty panel to the Exam Controller Office." />
      {data.sessions.map(({ session: s, faculty_row: pf, departments, all_approved }) => (
        <div className="card" key={s.id}>
          <div className="card-head"><h2>Session {s.year}–{s.year + 1} {s.active && <span className="badge ok">Current</span>}</h2>
            <div className="actions"><span className="muted">To ECO:</span> {pf && <Badge s={pf.dean_status} />} <span className="muted">ECO:</span> {pf && <Badge s={pf.eco_status} />}
              {pf?.dean_status === 'Pending' && <button className="btn sm ok" disabled={!all_approved} title={all_approved ? '' : 'Approve every department first'}
                onClick={() => run(() => post(`/dean/panel-faculty/${pf.id}/forward`))}>Forward faculty panel to ECO</button>}
              <button className="btn sm ghost" onClick={() => printPanel(s)}>Print list</button></div></div>
          <Table headers={['Department', 'Members', 'Status', '']} rows={departments.map(({ row: p, department: d, members }: any) => [
            <b>{d.name}</b>, members, <Badge s={p.status} />,
            <div className="actions">
              <button className="btn sm ghost" onClick={() => viewPanel(s.id, d)}>Members</button>
              {p.status === 'Submitted' && <><button className="btn sm ok" onClick={() => run(() => post(`/dean/panel-departments/${p.id}/approve`))}>Approve</button>
                <button className="btn sm danger" onClick={() => returnPanel(p.id)}>Return</button></>}
              {p.status === 'Approved' && pf?.dean_status === 'Pending' && <button className="btn sm ghost"
                onClick={() => run(() => post(`/dean/panel-departments/${p.id}/reopen`), { confirm: "Re-open this department's panel for changes?" })}>Re-open</button>}
            </div>])} />
        </div>
      ))}
    </>}</Load>
  );
}

function ReasonForm({ label: l, placeholder, onSubmit }: { label: string; placeholder?: string; onSubmit: (note: string) => void }) {
  const { closeModal } = useApp();
  return (
    <form onSubmit={(e) => { e.preventDefault(); onSubmit(formValues(e.currentTarget).note); }}>
      <label className="f">Reason<textarea name="note" required placeholder={placeholder} /></label>
      <div className="btn-row"><button className="btn danger">{l}</button><Cancel onClick={closeModal} /></div>
    </form>
  );
}

function useReturnCommittee() {
  const { openModal, run } = useApp();
  return (id: number | string) => openModal('Return committee to department',
    <ReasonForm label="Return" onSubmit={(note) => run(() => post(`/committees/${id}/return`, { note }))} />);
}

export function DeanCommittees() {
  const { data, error } = useData<any[]>('/dean/committees');
  return (
    <Load data={data} error={error}>{() => <>
      <PageHead title="Exam Committee Approval" sub="Committees forwarded by department chairmen. Recommend to the Academic Committee, record its decision, and it moves on to the ECO." />
      <div className="card"><Table headers={['Exam', 'Dept', 'Chairman', 'Status', '']} empty="No committees forwarded yet." rows={data.map((e) => {
        const act = ['Forwarded_to_Dean', 'Dean_Approved'].includes(e.committee_status);
        return [<b>{e.title}</b>, e.department.code, e.chairman?.name || '—', <Badge s={e.committee_status} />,
          <Link className={'btn sm ' + (act ? '' : 'ghost')} href={`/dean/committee/${e.id}`}>{act ? 'Review' : 'View'}</Link>]; })} /></div>
    </>}</Load>
  );
}

export function DeanCommittee({ id }: { id: string }) {
  const { data, error } = useData<any>(`/committees/${id}`);
  const { run } = useApp();
  const returnCommittee = useReturnCommittee();
  return (
    <Load data={data} error={error}>{() => { const e = data.exam; return <>
      <PageHead title="Exam Committee" actions={<Link className="btn ghost" href="/dean/committees">Back</Link>} />
      <ExamHeader e={e} />
      <div className="grid two">
        <div className="card"><div className="card-head"><h2>Members</h2><Badge s={e.committee_status} /></div>
          <CommitteeTable members={data.members} />
          {e.committee_status === 'Forwarded_to_Dean' && <div className="btn-row">
            <button className="btn ok" onClick={() => run(() => post(`/dean/committees/${id}/recommend`), { confirm: 'Recommend this committee to the Academic Committee?' })}>Recommend to Academic Committee</button>
            <button className="btn danger" onClick={() => returnCommittee(id)}>Return to department</button></div>}
          {e.committee_status === 'Dean_Approved' && <>
            <h3 style={{ marginTop: 16 }}>Record Academic Committee decision</h3>
            <form onSubmit={(ev) => { ev.preventDefault(); const d = formValues(ev.currentTarget);
              run(() => post(`/dean/committees/${id}/ac-decision`, { ...d, decision: submitter(ev) || 'approve' })); }}>
              <div className="fields">
                <label className="f">Meeting no.<input name="meeting" required placeholder="e.g. 14/2026" /></label>
                <label className="f">Meeting date<input name="date" type="date" required defaultValue={todayStr()} /></label>
                <label className="f">Resolution no.<input name="resolution" required /></label>
              </div>
              <div className="btn-row"><button className="btn ok" name="decision" value="approve">Approved – send to ECO</button>
                <button className="btn danger" name="decision" value="return">Not approved – return to department</button></div>
            </form></>}
        </div>
        <div className="card"><h2>Approval trail</h2><Timeline log={data.log} /></div>
      </div>
    </>; }}</Load>
  );
}

/* ============ ECO ============ */
export function EcoDashboard() {
  const { data, error } = useData<any>('/eco/dashboard');
  return (
    <Load data={data} error={error}>{() => <>
      <PageHead title="Exam Controller Office" sub="Final approvals for examiner panels, exam committees, routines and form fill-up; sheets and results." />
      <div className="stats">
        <StatCard label="Faculty panels to approve" value={data.panels_to_approve} href="/eco/panel" alert={data.panels_to_approve > 0} />
        <StatCard label="Committees to approve" value={data.committees_to_approve} href="/eco/committees" alert={data.committees_to_approve > 0} />
        <StatCard label="Routines to approve" value={data.routines_to_approve} href="/eco/routines" alert={data.routines_to_approve > 0} />
        <StatCard label="Form fill-ups to open" value={data.ff_to_open} href="/eco/ff" alert={data.ff_to_open > 0} />
        <StatCard label="Fines awaiting payment" value={data.fines_due} href="/eco/students" alert={data.fines_due > 0} />
        <StatCard label="Results to publish" value={data.results_to_publish} href="/eco/results" alert={data.results_to_publish > 0} />
      </div>
      <div className="card"><h2>All exams</h2><ExamProgressTable exams={data.exams} dept /></div>
    </>}</Load>
  );
}

export function EcoPanel() {
  const { data, error } = useData<any[]>('/eco/panel');
  const { run, openModal, closeModal } = useApp();
  const loadModal = useLoadModal();
  const newSession = () => openModal('New examiner panel session', (
    <form onSubmit={(e) => { e.preventDefault(); const d = formValues(e.currentTarget);
      run(() => post('/eco/panel-sessions', { year: Number(d.year), start_date: d.start_date, active: !!d.active })); }}>
      <div className="fields">
        <label className="f">Session year<input name="year" type="number" required defaultValue={new Date().getFullYear() + 1} /></label>
        <label className="f">Effective from<input name="start_date" type="date" required defaultValue={todayStr()} /></label>
      </div>
      <label className="f" style={{ marginTop: 10 }}><span><input type="checkbox" name="active" defaultChecked /> Make this the current session</span></label>
      <div className="btn-row"><button className="btn">Create session</button><Cancel onClick={closeModal} /></div>
    </form>));
  return (
    <Load data={data} error={error}>{() => <>
      <PageHead title="Examiner Panel" sub="Create a panel session (status rows for every faculty and department are created automatically) and approve faculty panels forwarded by Deans."
        actions={<button className="btn" onClick={newSession}>+ New panel session</button>} />
      {data.map(({ session: s, faculties }) => (
        <div className="card" key={s.id}>
          <div className="card-head"><h2>Session {s.year}–{s.year + 1} {s.active && <span className="badge ok">Current</span>}</h2><span className="muted">Effective from {fmtDate(s.start_date)}</span></div>
          <Table headers={['Faculty', 'Members', 'Dean', 'ECO', '']} rows={faculties.map(({ row: pf, faculty: f, department_statuses, members }: any) => [
            <><b>{f?.name}</b><div className="muted">{department_statuses.map((d: any) => `${d.code}: ${label(d.status)}`).join(' · ')}</div></>,
            members, <Badge s={pf.dean_status} />, <Badge s={pf.eco_status} />,
            <div className="actions">
              <button className="btn sm ghost" onClick={() => loadModal(f?.name, () => get(`/panel-sessions/${s.id}/members?faculty_id=${pf.faculty_id}`), (r) => <PanelMembersTable members={r.members} />)}>Members</button>
              {pf.dean_status === 'Forwarded' && pf.eco_status === 'Pending' && <button className="btn sm ok" onClick={() => run(() => post(`/eco/panel-faculty/${pf.id}/approve`))}>Approve</button>}
            </div>])} />
        </div>
      ))}
    </>}</Load>
  );
}

export function EcoCommittees() {
  const { data, error } = useData<any[]>('/eco/committees');
  return (
    <Load data={data} error={error}>{() => <>
      <PageHead title="Exam Committees" sub="Committees approved by the Academic Committee arrive here for final approval." />
      <div className="card"><Table headers={['Exam', 'Dept', 'Chairman', 'Status', '']} empty="Nothing has reached the ECO yet." rows={data.map((e) => {
        const act = e.committee_status === 'AC_Approved';
        return [<b>{e.title}</b>, e.department.code, e.chairman?.name || '—', <Badge s={e.committee_status} />,
          <Link className={'btn sm ' + (act ? '' : 'ghost')} href={`/eco/committee/${e.id}`}>{act ? 'Review' : 'View'}</Link>]; })} /></div>
    </>}</Load>
  );
}

export function EcoCommittee({ id }: { id: string }) {
  const { data, error } = useData<any>(`/committees/${id}`);
  const { run, openModal } = useApp();
  const returnCommittee = useReturnCommittee();
  const print = () => openModal('Exam committee', <>
    <div className="doc"><div className="doc-head"><h2>Office of the Controller of Examinations</h2><p>University of Dhaka</p>
      <p><b>Exam Committee – {data.exam.title}</b></p><p>{data.exam.department.name}</p></div><CommitteeTable members={data.members} /></div>
    <div className="btn-row no-print"><PrintBtn /></div></>);
  return (
    <Load data={data} error={error}>{() => { const e = data.exam; return <>
      <PageHead title="Exam Committee" actions={<><Link className="btn ghost" href="/eco/committees">Back</Link> <button className="btn ghost" onClick={print}>Print</button></>} />
      <ExamHeader e={e} />
      <div className="grid two">
        <div className="card"><div className="card-head"><h2>Members</h2><Badge s={e.committee_status} /></div>
          <CommitteeTable members={data.members} />
          {e.committee_status === 'AC_Approved' && <div className="btn-row">
            <button className="btn ok" onClick={() => run(() => post(`/eco/committees/${id}/approve`), { confirm: 'Approve this exam committee? The Chairman gets access to committee tasks.' })}>Approve committee</button>
            <button className="btn danger" onClick={() => returnCommittee(id)}>Return to department</button></div>}
        </div>
        <div className="card"><h2>Approval trail</h2><Timeline log={data.log} /></div>
      </div>
    </>; }}</Load>
  );
}

export function EcoRoutines() {
  const { data, error } = useData<any[]>('/eco/routines');
  return (
    <Load data={data} error={error}>{() => <>
      <PageHead title="Exam Routines" sub="Routines forwarded by committee chairmen. Set venue and final timings, then approve." />
      <div className="card"><Table headers={['Exam', 'Dept', 'Exams', 'Status', '']} empty="No routines forwarded yet." rows={data.map((e) => {
        const act = e.routine_status === 'Approval_Pending';
        return [<b>{e.title}</b>, e.department.code, e.routine_count, <Badge s={e.routine_status} />,
          <Link className={'btn sm ' + (act ? '' : 'ghost')} href={`/eco/routine/${e.id}`}>{act ? 'Review' : 'View'}</Link>]; })} /></div>
    </>}</Load>
  );
}

export function EcoRoutine({ id }: { id: string }) {
  const { data, error } = useData<any>(`/exams/${id}/routine`);
  const { run } = useApp();
  return (
    <Load data={data} error={error}>{() => { const e = data.exam;
      if (e.routine_status !== 'Approval_Pending') return <>
        <PageHead title="Exam Routine" actions={<><Link className="btn ghost" href="/eco/routines">Back</Link> <PrintBtn ghost /></>} />
        <RoutineDoc exam={e} rows={data.rows} venue={data.venue} /></>;
      return <>
        <PageHead title="Review Exam Routine" actions={<Link className="btn ghost" href="/eco/routines">Back</Link>} />
        <ExamHeader e={e} />
        <form className="card" onSubmit={(ev) => { ev.preventDefault(); const d = formValues(ev.currentTarget); const go = submitter(ev);
          const rows = data.rows.map((r: any, i: number) => ({ course_id: r.course_id, date: d['date[]'][i], time: d['time[]'][i], duration: Number(d['duration[]'][i]) }));
          run(() => post(`/eco/routines/${id}`, { rows, venue: d.venue, decision: go })); }}>
          <h2>Proposed routine</h2>
          <Table headers={['Course', 'Date', 'Start time', 'Hours']} rows={data.rows.map((r: any) => [
            <><b>{r.course_code}</b> {r.course_title}</>, <input type="date" name="date[]" defaultValue={r.date} required />,
            <input type="time" name="time[]" defaultValue={r.time} required />, <input type="number" name="duration[]" defaultValue={r.duration} min={1} max={6} required />])} />
          <div className="fields" style={{ marginTop: 14 }}><label className="f">Venue<input name="venue" required defaultValue={data.venue} placeholder="Building and room" /></label></div>
          <div className="btn-row"><button className="btn ok" name="go" value="approve">Approve routine</button>
            <button className="btn danger" name="go" value="return" formNoValidate>Return to chairman</button></div>
        </form></>; }}</Load>
  );
}

export function EcoFormFillup() {
  const { data, error } = useData<any[]>('/eco/form-fillup');
  const { openModal, closeModal, run } = useApp();
  const openFF = (e: any) => openModal('Form fill-up window', (
    <form onSubmit={(ev) => { ev.preventDefault(); run(() => post(`/eco/form-fillup/${e.id}`, formValues(ev.currentTarget))); }}>
      <p><b>{e.title}</b></p>
      <div className="fields">
        <label className="f">Opens on<input type="date" name="ff_start" required defaultValue={e.ff_start || todayStr()} /></label>
        <label className="f">Closes on<input type="date" name="ff_close" required defaultValue={e.ff_close || ''} /></label>
      </div>
      <div className="btn-row"><button className="btn ok">Save & approve</button><Cancel onClick={closeModal} /></div>
    </form>));
  return (
    <Load data={data} error={error}>{() => <>
      <PageHead title="Form Fill-up" sub="Form fill-up initiated by committee chairmen. Approving it opens the window for students." />
      <div className="card"><Table headers={['Exam', 'Dept', 'Routine', 'Status', 'Window', 'Applied', '']} empty="No form fill-up initiated yet." rows={data.map((e) => [
        <b>{e.title}</b>, e.department.code, <Badge s={e.routine_status} />, <Badge s={e.ff_status} />,
        e.ff_status === 'Approved' ? <>{fmtDate(e.ff_start)} – {fmtDate(e.ff_close)} <Badge s={e.ff_window_open ? 'Open' : 'Closed'} /></> : '—',
        e.applied_count,
        e.ff_status === 'Initiated'
          ? <button className="btn sm" onClick={() => openFF(e)} disabled={e.routine_status !== 'Approved'} title={e.routine_status === 'Approved' ? '' : 'Approve the routine first'}>Approve & set dates</button>
          : <button className="btn sm ghost" onClick={() => openFF(e)}>Change dates</button>])} /></div>
    </>}</Load>
  );
}

export function EcoStudents() {
  const { data, error } = useData<any[]>('/eco/students');
  const { openModal, closeModal, run } = useApp();
  const fee = (a: any) => openModal('Record fine payment', (
    <form onSubmit={(ev) => { ev.preventDefault(); run(() => post(`/eco/applications/${a.id}/fee`, formValues(ev.currentTarget))); }}>
      <div className="fields">
        <label className="f">Payment date<input type="date" name="date" required defaultValue={todayStr()} /></label>
        <label className="f">Receipt / transaction no.<input name="receipt" required /></label>
      </div>
      <div className="btn-row"><button className="btn ok">Save</button><Cancel onClick={closeModal} /></div>
    </form>));
  return (
    <Load data={data} error={error}>{() => <>
      <PageHead title="Students & Fees" sub="Eligible = hall approved and collegiate, or non/dis-collegiate with the fine paid." />
      {data.length ? data.map(({ exam: e, applications, eligible }) => (
        <div className="card" key={e.id}>
          <div className="card-head"><h2>{e.title}</h2><span className="muted">{eligible} of {applications.length} eligible</span></div>
          <Table headers={['Roll', 'Registration', 'Student', 'Hall', 'Department', 'Hall', 'Fine', 'Eligible', '']} rows={applications.map((a: any) => [
            a.roll, a.student.registration_no, <b>{a.student.name}</b>, a.student.hall_name, <Badge s={a.dept_status} />, <Badge s={a.hall_status} />, <Badge s={a.fee_status} />,
            a.eligible ? <Badge s="Approved" text="Eligible" /> : <span className="badge mute">Not yet</span>,
            a.fee_status === 'Due' ? <button className="btn sm" onClick={() => fee(a)}>Record fine payment</button> : ''])} />
        </div>
      )) : <div className="card empty-row">No applications yet.</div>}
    </>}</Load>
  );
}

export function EcoSheets() {
  const { data, error } = useData<any[]>('/eco/sheets');
  const loadModal = useLoadModal();
  const sheet = (id: number, kind: string) => loadModal(kind === 'roll' ? 'Roll sheet' : 'Attendance sheet', () => get(`/eco/sheets/${id}?kind=${kind}`), (r) => {
    const roll = r.kind === 'roll';
    return <>
      <div className="doc"><div className="doc-head"><h2>University of Dhaka</h2><p><b>{roll ? 'Roll Sheet' : 'Attendance Sheet'} – {r.exam.title}</b></p>
        <p>{r.exam.department.name} · Venue: {r.exam.venue || '—'}</p></div>
        <Table headers={roll ? ['Roll', 'Registration', 'Name', 'Hall'] : ['Roll', 'Registration', 'Name', 'Answer script no.', 'Signature']}
          rows={r.rows.map((x: any) => roll ? [x.roll, x.registration_no, x.name, x.hall] : [x.roll, x.registration_no, x.name, '', ''])} /></div>
      <div className="btn-row no-print"><PrintBtn /></div></>;
  });
  return (
    <Load data={data} error={error}>{() => <>
      <PageHead title="Attendance & Roll Sheets" sub="Printable sheets for eligible students of exams with an approved routine." />
      <div className="card"><Table headers={['Exam', 'Dept', 'Eligible students', '']} empty="No exam has an approved routine and applications yet." rows={data.map((e) => [
        <b>{e.title}</b>, e.department.code, e.eligible_count,
        <div className="actions"><button className="btn sm ghost" onClick={() => sheet(e.id, 'attendance')}>Attendance sheet</button>
          <button className="btn sm ghost" onClick={() => sheet(e.id, 'roll')}>Roll sheet</button></div>])} /></div>
    </>}</Load>
  );
}

export function EcoResults() {
  const { data, error } = useData<any[]>('/eco/results');
  const { run } = useApp();
  return (
    <Load data={data} error={error}>{() => <>
      <PageHead title="Results" sub="Tabulation submitted by committee chairmen. Publishing makes the result visible to students." />
      <div className="card"><Table headers={['Exam', 'Dept', 'Status', '']} empty="No tabulation submitted yet." rows={data.map((e) => [
        <b>{e.title}</b>, e.department.code, <Badge s={e.result_status} />,
        <div className="actions"><Link className="btn sm ghost" href={`/eco/result/${e.id}`}>Tabulation sheet</Link>
          {e.result_status === 'Tabulated' && <button className="btn sm ok" onClick={() => run(() => post(`/eco/results/${e.id}/publish`), { confirm: 'Publish this result? Students will see their grades.' })}>Publish</button>}</div>])} /></div>
    </>}</Load>
  );
}

export function EcoResult({ id }: { id: string }) {
  const { data, error } = useData<any>(`/exams/${id}/tabsheet`);
  return (
    <Load data={data} error={error}>{() => <>
      <PageHead title="Tabulation Sheet" actions={<><Link className="btn ghost" href="/eco/results">Back</Link> <PrintBtn ghost /></>} />
      <ExamHeader e={data.exam} />
      <TabSheet sheet={data.sheet} />
    </>}</Load>
  );
}


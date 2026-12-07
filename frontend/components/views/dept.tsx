'use client';
// Department (Chairman office) views.

import Link from 'next/link';
import { useRouter } from 'next/navigation';
import { useApp, useData, useLookups } from '../ctx';
import { Badge, Cancel, ExamHeader, Load, PageHead, StatCard, Table, TeacherSelect, Timeline } from '../ui';
import { CommitteeTable } from '../docs';
import { ExamProgressTable } from './common';
import { LABELS, MEMBER_TYPES, fmtDate, formValues, label } from '@/lib/format';
import { del, patch, post } from '@/lib/api';

export function DeptDashboard() {
  const { data, error } = useData<any>('/dept/dashboard');
  return (
    <Load data={data} error={error}>{() => <>
      <PageHead title={'Department Chairman – ' + data.department.name}
        sub={`${data.chairman_name} · sets up exams, forms the exam committee and forwards it to the Dean, decides student eligibility.`} />
      <div className="stats">
        <StatCard label="Academic operations" value={data.operations} href="/ops" />
        <StatCard label="Examiner panel (current session)" value={data.panel_status ? label(data.panel_status) : '—'} href="/panel"
          alert={['Pending', 'Returned'].includes(data.panel_status)} />
        <StatCard label="Committees to form / fix" value={data.committees_to_fix} href="/exams" alert={data.committees_to_fix > 0} />
        <StatCard label="Form fill-ups awaiting decision" value={data.ff_pending} href="/ff-dept" alert={data.ff_pending > 0} />
      </div>
      <div className="card"><div className="card-head"><h2>Exams</h2><Link className="btn sm" href="/exams">Manage exams</Link></div>
        <ExamProgressTable exams={data.exams} /></div>
    </>}</Load>
  );
}

/* ---------- academic operations ---------- */
export function Operations() {
  const { data, error } = useData<any[]>('/dept/operations');
  const { openModal, closeModal, run } = useApp();
  const router = useRouter();
  const newOp = () => openModal('New academic operation', (
    <form onSubmit={(e) => { e.preventDefault(); const d = formValues(e.currentTarget);
      run(() => post('/dept/operations', { ...d, exam_year: Number(d.exam_year) }), { after: (r) => router.push('/op/' + r.id) }); }}>
      <div className="fields">
        <label className="f">Name of final exam<input name="exam_name" required placeholder="BS (Honours) 4th Year 1st Semester Final Examination" /></label>
        <label className="f">Exam year<input name="exam_year" type="number" required defaultValue={new Date().getFullYear()} /></label>
        <label className="f">Program<input name="program" required placeholder="BS (Honours) in Meteorology" /></label>
        <label className="f">Year / Semester<input name="year_sem" required placeholder="4th Year 1st Semester" /></label>
        <label className="f">Session<input name="session" required placeholder="2022-23" /></label>
        <label className="f">Start date<input name="start_date" type="date" required /></label>
        <label className="f">End date<input name="end_date" type="date" required /></label>
      </div>
      <div className="btn-row"><button className="btn">Create</button><Cancel onClick={closeModal} /></div>
    </form>));
  return (
    <Load data={data} error={error}>{() => <>
      <PageHead title="Academic Operations" sub="One academic operation = one exam cycle of a program and semester."
        actions={<button className="btn" onClick={newOp}>+ New academic operation</button>} />
      <div className="card">
        <Table headers={['Operation', 'Year / Semester', 'Session', 'Courses', 'Students', 'Exam']} empty="No academic operations yet."
          rows={data.map(({ operation: o, courses, students, has_exam }) => [
            <><Link href={`/op/${o.id}`}><b>{o.exam_name} {o.exam_year}</b></Link><div className="muted">{o.program}</div></>,
            o.year_sem, o.session, courses, students, has_exam ? <Badge s="Approved" text="Exam created" /> : <Badge s="Not_Created" />])} />
      </div>
    </>}</Load>
  );
}

export function OperationDetail({ id }: { id: string }) {
  const { data, error } = useData<any>(`/dept/operations/${id}`);
  const { refs, run, toast } = useApp();
  const quiet = (p: Promise<any>) => p.then((r) => toast(r.message)).catch((e) => toast(e.message, 'bad'));
  return (
    <Load data={data} error={error}>{() => { const o = data.operation; return <>
      <PageHead title={`${o.exam_name} ${o.exam_year}`} sub={`${o.program} · ${o.year_sem} · Session ${o.session} · ${fmtDate(o.start_date)} – ${fmtDate(o.end_date)}`}
        actions={<Link className="btn ghost" href="/ops">Back</Link>} />
      <div className="card"><div className="card-head"><h2>Courses</h2></div>
        <Table headers={['Code', 'Title', 'Credit', 'Type', 'Course teacher', '']} rows={data.courses.map((c: any) => [
          c.code, c.title, c.credit, c.course_type,
          c.course_type === 'Viva' ? <span className="muted">Viva board</span> : (
            <select key={`${c.id}:${c.teacher_id}`} defaultValue={c.teacher_id ?? ''} onChange={(e) => quiet(patch(`/dept/courses/${c.id}`, { teacher_id: e.target.value ? Number(e.target.value) : null }))}>
              <option value="">—</option>
              {data.department_teachers.map((t: any) => <option key={t.id} value={t.id}>{t.name}</option>)}
            </select>),
          <button className="btn danger sm" onClick={() => run(() => del(`/dept/courses/${c.id}`), { confirm: 'Remove this course?' })}>Remove</button>])} />
        <form className="inline-form" style={{ marginTop: 12 }} onSubmit={(e) => { e.preventDefault(); const f = e.currentTarget; const d = formValues(f);
          run(() => post(`/dept/operations/${id}/courses`, { code: d.code, title: d.title, credit: Number(d.credit), course_type: d.type }), { after: () => f.reset() }); }}>
          <input name="code" placeholder="Code e.g. MET-307" required /><input name="title" placeholder="Course title" required />
          <input name="credit" type="number" step="0.5" min="0.5" placeholder="Credit" required style={{ minWidth: 90, maxWidth: 110 }} />
          <select name="type"><option>Theory</option><option>Lab</option><option>Viva</option></select><button className="btn sm">+ Add course</button>
        </form>
      </div>
      <div className="card"><div className="card-head"><h2>Students</h2><span className="muted">Attendance comes from LMS classes; editable here for the simulation.</span></div>
        <Table headers={['Registration', 'Name', 'Hall', 'Attendance', '']} rows={data.students.map((s: any) => [
          s.registration_no, s.name, refs.halls.find((h) => h.id === s.hall_id)?.name,
          <><input key={s.id} type="number" min={0} max={100} defaultValue={s.attendance} style={{ maxWidth: 90 }}
            onChange={(e) => quiet(patch(`/dept/students/${s.id}`, { attendance: Math.max(0, Math.min(100, Number(e.target.value))) }))} /> %</>,
          <button className="btn danger sm" onClick={() => run(() => del(`/dept/students/${s.id}`), { confirm: 'Remove this student?' })}>Remove</button>])} />
        <form className="inline-form" style={{ marginTop: 12 }} onSubmit={(e) => { e.preventDefault(); const f = e.currentTarget; const d = formValues(f);
          run(() => post(`/dept/operations/${id}/students`, { registration_no: d.reg, name: d.name, hall_id: Number(d.hall), attendance: Number(d.attendance), gender: d.gender }), { after: () => f.reset() }); }}>
          <input name="reg" placeholder="Registration no." required /><input name="name" placeholder="Student name" required />
          <select name="hall">{refs.halls.map((h) => <option key={h.id} value={h.id}>{h.name}</option>)}</select>
          <select name="gender" style={{ minWidth: 100 }}><option value="M">Male</option><option value="F">Female</option></select>
          <input name="attendance" type="number" min={0} max={100} placeholder="Attendance %" required style={{ minWidth: 110, maxWidth: 130 }} />
          <button className="btn sm">+ Add student</button>
        </form>
      </div>
    </>; }}</Load>
  );
}

/* ---------- examiner panel ---------- */
export function PanelList() {
  const { data, error } = useData<any[]>('/dept/panel');
  return (
    <Load data={data} error={error}>{() => <>
      <PageHead title="Examiner Panel" sub="Pool of internal and external teachers who may serve on exam committees, as examiners or tabulators. Submitted to the Dean for approval." />
      <div className="card">
        <Table headers={['Session', 'Effective from', 'Members', 'Status', '']} rows={data.map(({ session: s, status, members }) => [
          <><Link href={`/panel/${s.id}`}><b>Session {s.year}–{s.year + 1}</b></Link>{s.active && <> <span className="badge ok">Current</span></>}</>,
          fmtDate(s.start_date), members, status ? <Badge s={status} /> : '—', <Link className="btn sm ghost" href={`/panel/${s.id}`}>Open</Link>])} />
      </div>
    </>}</Load>
  );
}

export function PanelDetail({ sid }: { sid: string }) {
  const { data, error } = useData<any>(`/dept/panel/${sid}`);
  const { me, run, openModal, closeModal, toast } = useApp();
  const { T, dept, tOrg } = useLookups();
  const addMember = (e: React.FormEvent<HTMLFormElement>) => { e.preventDefault(); const d = formValues(e.currentTarget);
    if (!d.teacher) return toast('Select a teacher', 'bad');
    run(() => post(`/dept/panel/${sid}/members`, { teacher_id: Number(d.teacher) })); };
  const newExternal = () => openModal('New external teacher', (
    <form onSubmit={(e) => { e.preventDefault(); run(() => post(`/dept/panel/${sid}/external`, formValues(e.currentTarget))); }}>
      <div className="fields">
        <label className="f">NID / Passport no.<input name="nid" required /></label><label className="f">Full name<input name="name" required /></label>
        <label className="f">Designation<input name="designation" required defaultValue="Professor" /></label><label className="f">University / Organisation<input name="organization" required /></label>
        <label className="f">Mobile<input name="mobile" /></label><label className="f">Email<input name="email" type="email" /></label>
      </div>
      <div className="btn-row"><button className="btn">Add to panel</button><Cancel onClick={closeModal} /></div>
    </form>));
  return (
    <Load data={data} error={error}>{() => { const s = data.session, pd = data.panel, editable = data.editable; return <>
      <PageHead title={`Examiner Panel ${s.year}–${s.year + 1}`} sub={dept(me.user.department_id).name} actions={<Link className="btn ghost" href="/panel">Back</Link>} />
      {pd?.status === 'Returned' && <div className="note bad"><b>Returned by the Dean:</b> {pd.note || 'Please revise.'}</div>}
      {pd?.status === 'Submitted' && <div className="note">Submitted to the Dean. Waiting for approval.</div>}
      {pd?.status === 'Approved' && <div className="note">Approved by the Dean – these teachers can now be selected for exam committees.</div>}
      <div className="card"><div className="card-head"><h2>Members <span className="muted">({data.members.length})</span></h2><div>{pd && <Badge s={pd.status} />}</div></div>
        <Table headers={['#', 'Name', 'Designation', 'Department / Organisation', 'Type', '']} empty="No members added yet."
          rows={data.members.map((m: any, i: number) => { const t = T(m.teacher_id) || {}; return [i + 1, <b>{t.name}</b>, t.designation, t.name ? tOrg(t) : '', m.member_type,
            editable ? <button className="btn danger sm" onClick={() => run(() => del(`/dept/panel-members/${m.id}`))}>Remove</button> : '']; })} />
        {editable && <div className="btn-row"><button className="btn ok" disabled={!data.members.length}
          onClick={() => run(() => post(`/dept/panel/${sid}/submit`), { confirm: 'Submit this examiner panel to the Dean?' })}>Submit to Dean</button></div>}
      </div>
      {editable && <div className="grid two">
        <div className="card"><h3>Add internal teacher</h3><form className="inline-form" onSubmit={addMember}>
          <select name="teacher" required defaultValue=""><option value="">Select teacher</option>
            <optgroup label="Own department">{data.own.map((id: number) => <option key={id} value={id}>{T(id)?.name} – {T(id)?.designation}</option>)}</optgroup>
            <optgroup label="Other departments">{data.other.map((id: number) => <option key={id} value={id}>{T(id)?.name} – {dept(T(id)?.department_id).code}</option>)}</optgroup>
          </select><button className="btn sm">Add</button></form></div>
        <div className="card"><h3>Add external teacher</h3><form className="inline-form" onSubmit={addMember}>
          <select name="teacher" defaultValue=""><option value="">Existing external teacher…</option>
            {data.external.map((id: number) => <option key={id} value={id}>{T(id)?.name} – {T(id)?.organization}</option>)}</select>
          <button className="btn sm">Add</button><button type="button" className="btn ghost sm" onClick={newExternal}>New external (by NID / passport)</button></form></div>
      </div>}
    </>; }}</Load>
  );
}

/* ---------- exams & committee ---------- */
const canEditCommittee = (e: any) => ['Pending', 'Returned'].includes(e.committee_status);

export function DeptExams() {
  const { data, error } = useData<any>('/dept/exams');
  const { openModal, closeModal, run } = useApp();
  const router = useRouter();
  const newExam = () => openModal('Add exam', (
    <form onSubmit={(e) => { e.preventDefault(); const d = formValues(e.currentTarget);
      run(() => post('/dept/exams', { operation_id: Number(d.op) }), { after: (r) => router.push('/committee/' + r.id) }); }}>
      <label className="f">Academic operation<select name="op" required>
        {data.free_operations.map((o: any) => <option key={o.id} value={o.id}>{o.exam_name} {o.exam_year} ({o.session})</option>)}</select></label>
      <p className="muted">Exam name, year, program and semester are copied from the academic operation. One exam per operation.</p>
      <div className="btn-row"><button className="btn">Create exam</button><Cancel onClick={closeModal} /></div>
    </form>));
  return (
    <Load data={data} error={error}>{() => <>
      <PageHead title="Exams & Exam Committee" sub="Create the exam for an academic operation, then form its exam committee and forward it to the Dean."
        actions={<button className="btn" onClick={newExam} disabled={!data.free_operations.length}
          title={data.free_operations.length ? '' : 'Every academic operation already has an exam'}>+ Add exam</button>} />
      <div className="card">
        <Table headers={['Exam', 'Committee', 'Routine', 'Form fill-up', 'Result', '']} empty="No exams yet." rows={data.exams.map((e: any) => [
          <><b>{e.title}</b><div className="muted">{e.program}</div></>,
          <Badge s={e.committee_status} />, <Badge s={e.routine_status} />, <Badge s={e.ff_status} />, <Badge s={e.result_status} />,
          <><Link className={'btn sm ' + (canEditCommittee(e) ? '' : 'ghost')} href={`/committee/${e.id}`}>{canEditCommittee(e) ? 'Form committee' : 'View committee'}</Link>{' '}
            <Link className="btn sm ghost" href={`/flow/${e.id}`}>Track</Link>
            {e.template_status === 'Completed' && <> <Link className="btn sm ghost" href={`/tabsheet/${e.id}`}>Tabulation sheet</Link></>}</>])} />
      </div>
    </>}</Load>
  );
}

export function DeptCommittee({ id }: { id: string }) {
  const { data, error } = useData<any>(`/dept/committee/${id}`);
  const { run, toast } = useApp();
  const { T, dept } = useLookups();
  return (
    <Load data={data} error={error}>{() => { const e = data.exam; return <>
      <PageHead title="Exam Committee" actions={<Link className="btn ghost" href="/exams">Back</Link>} />
      <ExamHeader e={e} />
      {data.returned && <div className="note bad"><b>{data.returned.action}</b> — {data.returned.by_name}</div>}
      <div className="grid two">
        <div className="card"><div className="card-head"><h2>Members</h2><Badge s={e.committee_status} /></div>
          <CommitteeTable members={data.members} onRemove={data.editable ? (m) => run(() => del(`/dept/committee-members/${m.id}`)) : undefined} />
          {data.editable ? <>
            <form className="inline-form" style={{ marginTop: 12 }} onSubmit={(ev) => { ev.preventDefault(); const f = ev.currentTarget; const d = formValues(f);
              if (!d.teacher_id) return toast('Select a teacher', 'bad');
              run(() => post(`/dept/committee/${id}/members`, { teacher_id: Number(d.teacher_id), member_type: Number(d.type) }), { after: () => f.reset() }); }}>
              <TeacherSelect ids={data.candidates} T={T} dept={dept}
                placeholder={data.candidates.length ? 'Select from approved examiner panel' : 'No approved panel members available'} />
              <select name="type">{Object.entries(MEMBER_TYPES).map(([k, v]) => <option key={k} value={k}>{v}</option>)}</select><button className="btn sm">Add</button>
            </form>
            {data.problems.length > 0 && <div className="note warn" style={{ marginTop: 12 }}>Before forwarding the committee needs {data.problems.join(', ')}.</div>}
            <div className="btn-row"><button className="btn ok" disabled={data.problems.length > 0}
              onClick={() => run(() => post(`/dept/committee/${id}/forward`), { confirm: 'Forward this exam committee to the Dean?' })}>Forward to Dean</button></div>
          </> : <p className="muted" style={{ marginTop: 12 }}>Approval path: Department Chairman → Dean → Academic Committee → Exam Controller Office.</p>}
        </div>
        <div className="card"><h2>Approval trail</h2><Timeline log={data.log} /></div>
      </div>
    </>; }}</Load>
  );
}

/* ---------- student form fill-up (collegiate decision) ---------- */
export function DeptFormFillup() {
  const { data, error } = useData<any[]>('/dept/form-fillup');
  const { run } = useApp();
  return (
    <Load data={data} error={error}>{() => <>
      <PageHead title="Student Form Fill-up" sub="Decide collegiate status from class attendance: ≥75% Collegiate, 60–74% Non-collegiate (fine payable), below 60% Dis-collegiate." />
      {data.length ? data.map(({ exam: e, applications }) => (
        <div className="card" key={e.id}>
          <div className="card-head"><h2>{e.title}</h2>
            <button className="btn sm ok" onClick={() => run(() => post(`/dept/exams/${e.id}/accept-all`))}>Apply suggestion to all pending</button></div>
          <Table headers={['Roll', 'Registration', 'Student', 'Attendance', 'Suggested', 'Decision', 'Set']} rows={applications.map((a: any) => [
            a.roll, a.student.registration_no, <b>{a.student.name}</b>, `${a.student.attendance}%`, <Badge s={a.suggested} />, <Badge s={a.dept_status} />,
            <div className="actions">{['Collegiate', 'Non_Collegiate', 'Dis_Collegiate'].map((st) => (
              <button key={st} className={'btn sm ' + (st === a.suggested ? '' : 'ghost')} disabled={a.dept_status === st}
                onClick={() => run(() => post(`/dept/applications/${a.id}/decision`, { status: st }))}>{LABELS[st]}</button>))}</div>])} />
        </div>
      )) : <div className="card empty-row">No form fill-up applications yet. Students apply once the ECO opens the form fill-up window.</div>}
    </>}</Load>
  );
}

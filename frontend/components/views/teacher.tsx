'use client';
// Teacher views: course teacher, script examiner, tabulator, invigilator.
// Committee-chairman pages are in ./chair.tsx.

import Link from 'next/link';
import { useApp, useData } from '../ctx';
import { Badge, Load, MiniFlow, NextStep, PageHead, StatCard, Table } from '../ui';
import { fmtDate, formValues, fx, submitter } from '@/lib/format';
import { post } from '@/lib/api';

export function TeacherDashboard() {
  const { data, error } = useData<any>('/teacher/dashboard');
  return (
    <Load data={data} error={error}>{() => { const d = data; const cards = [];
      if (d.chair) cards.push(<StatCard key="c" label="Exams where you are Chairman" value={d.chair} href="/t/chair" />);
      if (d.courses) cards.push(<StatCard key="i" label="In-course marks to submit" value={d.courses_to_submit} href="/t/courses" alert={d.courses_to_submit > 0} />);
      if (d.scripts) cards.push(<StatCard key="s" label="Script bundles to evaluate" value={d.scripts_to_do} href="/t/scripts" alert={d.scripts_to_do > 0} />);
      if (d.tab) cards.push(<StatCard key="t" label="Tabulation duties" value={d.tab} href="/t/tabulator" />);
      if (d.invig) cards.push(<StatCard key="v" label="Invigilation duties" value={d.invig} href="/t/invig" />);
      return <>
        <PageHead title={d.teacher.name} sub={`${d.teacher.designation}, ${d.organisation}`} />
        {cards.length ? <div className="stats">{cards}</div> : <div className="card empty-row">No exam duties assigned to you yet.</div>}
        <div className="note">Duties appear automatically: you see <b>Exam Committee</b> when you are approved as Chairman, <b>Script Evaluation</b> when scripts are handed to you, and so on.</div>
      </>; }}</Load>
  );
}

/* ---------- course teacher: in-course marks ---------- */
export function MyCourses() {
  const { data, error } = useData<any[]>('/teacher/courses');
  return (
    <Load data={data} error={error}>{() => <>
      <PageHead title="My Courses – In-course Marks" sub="Enter in-course assessment marks while the committee chairman keeps the internal evaluation window open." />
      <div className="card"><Table headers={['Course', 'Exam', 'Window', 'Status', '']} rows={data.map((r) => {
        const go = r.can_enter && !r.submitted;
        return [<><b>{r.course.code}</b> {r.course.title}</>, r.exam_title,
          r.ie_status === 'Open' ? <><Badge s="Open" /> until {fmtDate(r.ie_end)}</> : <Badge s="Closed" />,
          r.submitted ? <Badge s="Submitted" /> : <Badge s="Pending" />,
          r.has_teacher_head ? <Link className={'btn sm ' + (go ? '' : 'ghost')} href={`/t/internal/${r.exam_id}/${r.course.id}`}>{go ? 'Enter marks' : 'View'}</Link>
            : <span className="muted">No template yet</span>]; })} /></div>
    </>}</Load>
  );
}

/** shared mark-entry page for Teacher and Tabulator heads */
export function MarksEntry({ exam, course, provider, back }: { exam: string; course: string; provider: 'Teacher' | 'Tabulator'; back: string }) {
  const { data, error } = useData<any>(`/teacher/marks/${exam}/${course}?provider=${provider}`);
  const { run } = useApp();
  return (
    <Load data={data} error={error}>{() => { const att = data.attendance_head; const locked = data.locked;
      const save = (ev: React.FormEvent<HTMLFormElement>) => { ev.preventDefault(); const go = submitter(ev);
        const fd = new FormData(ev.currentTarget); const entries: any[] = [];
        fd.forEach((v, k) => { if (!k.startsWith('m|')) return; const [, s, i] = k.split('|'); const t = String(v).trim();
          entries.push({ student_id: Number(s), head_index: Number(i), value: t === '' ? null : Number(t) }); });
        run(() => post(`/teacher/marks/${exam}/${course}`, { provider, entries, final: go === 'final' }));
      };
      return <>
        <PageHead title={`${data.course.code} ${data.course.title}`} sub={data.exam_title} actions={<Link className="btn ghost" href={back}>Back</Link>} />
        {data.submitted ? <div className="note">Final submission done – marks are locked.</div> : !data.open ? <div className="note warn">The internal evaluation window is closed.</div> : null}
        <form className="card" onSubmit={save}>
          <Table empty="No students." headers={['Registration', 'Student', ...(att ? [`${att.name} (auto, ${fx(att.marks)})`] : []), ...data.heads.map((h: any) => `${h.name} (${fx(h.marks)})`)]}
            rows={data.students.map((s: any) => [s.registration_no, <b>{s.name}</b>,
              ...(att ? [`${s.attendance}% → ${fx(s.attendance_mark)}`] : []),
              ...data.heads.map((h: any) => { const v = s.values[String(h.index)];
                return locked ? (v ?? '—') : <input key={`${s.id}|${h.index}|${v}`} type="number" name={`m|${s.id}|${h.index}`} min={0} max={h.marks} step={0.5} defaultValue={v ?? ''} style={{ maxWidth: 110 }} />; })])} />
          {!locked && <div className="btn-row"><button className="btn ghost" name="go" value="draft">Save draft</button><button className="btn ok" name="go" value="final">Save & final submit</button></div>}
        </form>
      </>; }}</Load>
  );
}

/* ---------- script examiner ---------- */
export function MyScripts() {
  const { data, error } = useData<any[]>('/teacher/scripts');
  return (
    <Load data={data} error={error}>{() => <>
      <PageHead title="Script Evaluation" sub="Scripts are identified by exam roll only." />
      <div className="card"><Table headers={['Course', 'Exam', 'Role', 'Status', '']} rows={data.map(({ topsheet: t, course: c, exam_title }) => [
        <><b>{c.code}</b> {c.title}</>, exam_title, t.role + ' examiner', <Badge s={t.status} />,
        t.status === 'New' ? <span className="muted">Scripts not handed over yet</span>
          : <Link className={'btn sm ' + (t.status === 'Finalized' ? 'ghost' : '')} href={`/t/script/${t.id}`}>{t.status === 'Finalized' ? 'View' : 'Enter marks'}</Link>])} /></div>
    </>}</Load>
  );
}

export function ScriptEntry({ id }: { id: string }) {
  const { data, error } = useData<any>(`/teacher/scripts/${id}`);
  const { run } = useApp();
  return (
    <Load data={data} error={error}>{() => { const t = data.topsheet, c = data.course, max = data.max;
      const save = (ev: React.FormEvent<HTMLFormElement>) => { ev.preventDefault(); const go = submitter(ev); const d = formValues(ev.currentTarget);
        const entries = Object.entries(d).filter(([k]) => k.startsWith('s|')).map(([k, v]) => ({ student_id: Number(k.slice(2)), value: v === '' ? null : Math.min(max, Number(v)) }));
        run(() => post(`/teacher/scripts/${id}`, { entries, final: go === 'final' }));
      };
      return <>
        <PageHead title={`${c.code} – ${t.role} examiner`} sub={`${data.exam_title} · marks out of ${fx(max)}`} actions={<Link className="btn ghost" href="/t/scripts">Back</Link>} />
        <form className="card" onSubmit={save}>
          <Table headers={['Exam roll', `Marks (out of ${fx(max)})`]} empty="No scripts in this bundle." rows={data.rows.map((r: any) => [<b>{r.roll}</b>,
            data.locked ? (r.value ?? '—') : <input key={`${r.student_id}|${r.value}`} type="number" name={`s|${r.student_id}`} min={0} max={max} step={0.5} defaultValue={r.value ?? ''} style={{ maxWidth: 120 }} />])} />
          {data.locked ? <div className="note" style={{ marginTop: 12 }}>Finalized – returned to the Exam Controller Office.</div>
            : <div className="btn-row"><button className="btn ghost" name="go" value="draft">Save draft</button><button className="btn ok" name="go" value="final">Finalize & return scripts</button></div>}
        </form>
      </>; }}</Load>
  );
}

/* ---------- tabulator ---------- */
export function TabulatorDuties() {
  const { data, error } = useData<any[]>('/teacher/tabulator');
  return (
    <Load data={data} error={error}>{() => <>
      <PageHead title="Tabulation Duties" sub="Mark heads assigned to tabulators in the template (e.g. viva voce, lab final)." />
      <div className="card"><Table headers={['Exam', 'Course', 'Status', '']} empty="No tabulator heads in the templates yet." rows={data.map((r) => [
        r.exam_title, <><b>{r.course.code}</b> {r.course.title}</>, r.submitted ? <Badge s="Submitted" /> : <Badge s="Pending" />,
        <Link className="btn sm" href={`/t/tabulate/${r.exam_id}/${r.course.id}`}>Open</Link>])} /></div>
    </>}</Load>
  );
}

export function Invigilation() {
  const { data, error } = useData<any[]>('/teacher/invigilation');
  return (
    <Load data={data} error={error}>{() => <>
      <PageHead title="Invigilation Duties" />
      <div className="card"><Table headers={['Date', 'Time', 'Course', 'Exam', 'Venue', 'Role']} rows={data.map((r) => [
        r.date ? fmtDate(r.date) : '—', r.time || '', <><b>{r.course?.code}</b> {r.course?.title}</>, r.exam_title, r.venue || '—',
        r.chief ? <span className="badge ok">Chief</span> : 'Invigilator'])} /></div>
    </>}</Load>
  );
}

/* ---------- chairman: list of committees ---------- */
export function ChairList() {
  const { data, error } = useData<any[]>('/teacher/chair');
  return (
    <Load data={data} error={error}>{() => <>
      <PageHead title="Exam Committee Chairman" sub="Exams whose exam committee you chair. Visible only after the ECO approves the committee." />
      <div className="grid three">{data.map((e) => (
        <Link key={e.id} className="task" href={`/chair/${e.id}`}><div className="eyebrow">{e.department.code}</div><h3>{e.title}</h3><MiniFlow exam={e} />
          <div className="muted">Next: <NextStep exam={e} /></div></Link>))}</div>
    </>}</Load>
  );
}

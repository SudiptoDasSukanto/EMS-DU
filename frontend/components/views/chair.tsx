'use client';
// Exam Committee Chairman: task board and every committee task.

import Link from 'next/link';

import { useApp, useData, useLookups } from '../ctx';
import { Badge, ExamHeader, Load, PageHead, PrintBtn, Table, TeacherSelect } from '../ui';
import { RoutineDoc, TabSheet } from '../docs';
import { LABELS, PROVIDERS, fmtDate, formValues, fx, submitter, todayStr } from '@/lib/format';
import { del, post, put } from '@/lib/api';

const Back = ({ id }: { id: string }) => <Link className="btn ghost" href={`/chair/${id}`}>Back</Link>;

export function ChairOverview({ id }: { id: string }) {
  const { data, error } = useData<any>(`/chair/${id}`);
  return (
    <Load data={data} error={error}>{() => { const e = data.exam;
      const tasks: [string, string, string, React.ReactNode, boolean][] = [
        ['routine', 'Exam routine', 'Propose dates and times; forward to ECO.', <Badge s={e.routine_status} />, true],
        ['ff', 'Form fill-up initiation', 'Ask the ECO to open form fill-up.', <Badge s={e.ff_status} />, e.routine_status !== 'Not_Created'],
        ['invig', 'Invigilators', 'Per exam; first added is chief invigilator.', `${data.invigilators} assigned`, true],
        ['tabulators', 'Tabulators', 'Add or remove tabulators.', `${data.tabulators} tabulator(s)`, true],
        ['examiners', 'Question setters & script examiners', 'First, second and third examiners per course.', <Badge s={data.examiners_ok ? 'Completed' : 'Pending'} />, true],
        ['template', 'Tabulation sheet template', 'Mark heads per course and who provides them.', <Badge s={e.template_status} />, true],
        ['ie', 'Internal evaluation window', 'Let course teachers enter in-course marks.', <Badge s={e.ie_status} />, e.template_status === 'Completed'],
        ['scripts', 'Script evaluation status', 'Hand over scripts and follow the top sheets.', `${data.topsheets_finalized}/${data.topsheets_total} finalized`, data.examiners_ok],
        ['tabsheet', 'Tabulation sheet & result', 'Check every mark, submit to ECO for publication.', <Badge s={e.result_status} />, e.template_status === 'Completed'],
      ];
      return <>
        <PageHead title="Tasks as Exam Committee Chairman" actions={<><Link className="btn ghost" href="/t/chair">My committees</Link> <Link className="btn ghost" href={`/flow/${id}`}>Track</Link></>} />
        <ExamHeader e={e} />
        <div className="tasks">{tasks.map(([k, t, d, st, ok], i) => (
          <Link key={k} className={'task ' + (ok ? '' : 'locked')} href={`/chair/${id}/${k}`}><div className="n">{i + 1}</div><h3>{t}</h3><div className="muted">{d}</div><div>{st}</div></Link>))}</div>
      </>; }}</Load>
  );
}

export function ChairRoutine({ id }: { id: string }) {
  const { data, error } = useData<any>(`/chair/${id}/routine`);
  const { run, toast } = useApp();
  return (
    <Load data={data} error={error}>{() => { const e = data.exam;
      if (!data.editable) return <>
        <PageHead title="Exam Routine" actions={<Back id={id} />} />
        <ExamHeader e={e} />
        {e.routine_status === 'Approval_Pending' && <div className="note">Forwarded to the ECO – waiting for approval.</div>}
        <RoutineDoc exam={e} rows={data.rows} venue={data.venue} />
        {e.routine_status === 'Approved' && <div className="btn-row"><button className="btn ghost" onClick={() => run(() => post(`/chair/${id}/routine/change-request`))}>Request a change</button></div>}
      </>;
      const save = (ev: React.FormEvent<HTMLFormElement>) => { ev.preventDefault(); const go = submitter(ev); const d = formValues(ev.currentTarget);
        const dates: string[] = d['date[]'] || [];
        if (new Set(dates).size !== dates.length) return toast('Two exams are on the same date', 'bad');
        const rows = data.rows.map((r: any, i: number) => ({ course_id: r.course_id, date: dates[i], time: d['time[]'][i], duration: Number(d['duration[]'][i]) }));
        run(() => post(`/chair/${id}/routine`, { rows, forward: go === 'forward' }));
      };
      return <>
        <PageHead title="Propose Exam Routine" sub="Written (theory) courses only. Lab and viva are scheduled by the department." actions={<Back id={id} />} />
        <ExamHeader e={e} />
        <form className="card" onSubmit={save}>
          <Table headers={['Course', 'Date', 'Start time', 'Hours']} rows={data.rows.map((r: any) => [
            <><b>{r.course_code}</b> {r.course_title}</>, <input type="date" name="date[]" defaultValue={r.date || ''} required />,
            <input type="time" name="time[]" defaultValue={r.time || '10:00'} required />, <input type="number" name="duration[]" min={1} max={6} defaultValue={r.duration || 4} required />])} />
          <div className="btn-row"><button className="btn ghost" name="go" value="draft">Save draft</button><button className="btn ok" name="go" value="forward">Save & forward to ECO</button></div>
        </form>
      </>; }}</Load>
  );
}

export function ChairFormFillup({ id }: { id: string }) {
  const { data, error } = useData<any>(`/chair/${id}`);
  const { run } = useApp();
  return (
    <Load data={data} error={error}>{() => { const e = data.exam; return <>
      <PageHead title="Form Fill-up Initiation" actions={<Back id={id} />} />
      <ExamHeader e={e} />
      <div className="card">{e.ff_status === 'Pending' ? <>
        <p>Initiating sends a request to the Exam Controller Office. The ECO sets the window dates (after approving the routine) and students can then apply.</p>
        <button className="btn ok" onClick={() => run(() => post(`/chair/${id}/form-fillup/initiate`), { confirm: 'Initiate form fill-up for this exam?' })}>Initiate form fill-up</button>
      </> : (
        <div className="kv"><b>Status</b><span><Badge s={e.ff_status} /></span>
          <b>Window</b><span>{e.ff_start ? `${fmtDate(e.ff_start)} – ${fmtDate(e.ff_close)}` : 'Set by ECO on approval'}</span>
          <b>Applications</b><span>{e.applied_count}</span><b>Eligible</b><span>{e.eligible_count}</span></div>
      )}</div>
    </>; }}</Load>
  );
}

export function ChairInvigilators({ id }: { id: string }) {
  const { data, error } = useData<any>(`/chair/${id}/invigilators`);
  const { run } = useApp();
  const { T, dept, tName, tDesc } = useLookups();
  return (
    <Load data={data} error={error}>{() => <>
      <PageHead title="Invigilators" sub="The first invigilator added for an exam becomes chief invigilator." actions={<Back id={id} />} />
      <ExamHeader e={data.exam} />
      {data.courses.map(({ course: c, routine: r, invigilators, available }: any) => (
        <div className="card" key={c.id}>
          <div className="card-head"><h3>{c.code} {c.title}</h3><span className="muted">{r ? `${fmtDate(r.exam_date)} · ${r.start_time}` : 'Not in routine yet'}</span></div>
          <Table headers={['Invigilator', 'Designation', 'Role', '']} empty="No invigilators yet." rows={invigilators.map((i: any) => [
            tName(i.teacher_id), tDesc(i.teacher_id),
            i.is_chief ? <span className="badge ok">Chief</span> : <button className="btn sm ghost" onClick={() => run(() => post(`/chair/${id}/invigilators/${i.id}/chief`))}>Make chief</button>,
            <button className="btn danger sm" onClick={() => run(() => del(`/chair/${id}/invigilators/${i.id}`))}>Remove</button>])} />
          <form className="inline-form" style={{ marginTop: 10 }} onSubmit={(ev) => { ev.preventDefault(); const d = formValues(ev.currentTarget); if (!d.teacher_id) return;
            run(() => post(`/chair/${id}/invigilators`, { course_id: c.id, teacher_id: Number(d.teacher_id) })); }}>
            <TeacherSelect key={available.join(',')} ids={available} T={T} dept={dept} /><button className="btn sm">Add</button>
          </form>
        </div>
      ))}
    </>}</Load>
  );
}

export function ChairTabulators({ id }: { id: string }) {
  const { data, error } = useData<any>(`/chair/${id}/tabulators`);
  const { run } = useApp();
  const { T, dept, tName, tDesc } = useLookups();
  return (
    <Load data={data} error={error}>{() => { const tabs = data.tabulators; return <>
      <PageHead title="Tabulators" sub="Tabulators come from the approved examiner panel." actions={<Back id={id} />} />
      <ExamHeader e={data.exam} />
      <div className="card">
        <Table headers={['Tabulator', 'Designation', '']} rows={tabs.map((m: any) => [tName(m.teacher_id), tDesc(m.teacher_id),
          <button className="btn danger sm" disabled={tabs.length <= 1} title={tabs.length > 1 ? '' : 'At least one tabulator is required'}
            onClick={() => run(() => del(`/chair/${id}/tabulators/${m.id}`))}>Remove</button>])} />
        <form className="inline-form" style={{ marginTop: 12 }} onSubmit={(ev) => { ev.preventDefault(); const d = formValues(ev.currentTarget); if (!d.teacher_id) return;
          run(() => post(`/chair/${id}/tabulators`, { teacher_id: Number(d.teacher_id) })); }}>
          <TeacherSelect key={data.candidates.join(',')} ids={data.candidates} T={T} dept={dept} /><button className="btn sm">Add tabulator</button>
        </form>
      </div>
    </>; }}</Load>
  );
}

const ROLES: [string, string][] = [['QS', 'Question setter'], ['First', 'First examiner'], ['Second', 'Second examiner'], ['Third', 'Third examiner (if needed)']];

export function ChairExaminers({ id }: { id: string }) {
  const { data, error } = useData<any>(`/chair/${id}/examiners`);
  const { run } = useApp();
  const { T, tName } = useLookups();
  return (
    <Load data={data} error={error}>{() => {
      const save = (ev: React.FormEvent<HTMLFormElement>) => { ev.preventDefault(); const d = formValues(ev.currentTarget);
        const assignments = Object.entries(d).map(([k, v]) => { const [course, role] = k.split('|'); return { course_id: Number(course), role, teacher_id: v ? Number(v) : null }; });
        run(() => put(`/chair/${id}/examiners`, { assignments }));
      };
      return <>
        <PageHead title="Question Setters & Script Examiners" sub="First and second examiners mark every script. If their marks differ by more than 20%, a third examiner marks it." actions={<Back id={id} />} />
        <ExamHeader e={data.exam} />
        <form className="card" onSubmit={save}>
          <Table headers={['Course', ...ROLES.map((r) => r[1])]} rows={data.courses.map(({ course: c, roles }: any) => [
            <><b>{c.code}</b><div className="muted">{c.title}</div></>,
            ...ROLES.map(([r]) => { const cell = roles[r];
              return cell.locked ? <>{tName(cell.teacher_id)}<div className="muted">{LABELS[cell.topsheet_status]}</div></> : (
                <select key={`${c.id}|${r}|${cell.teacher_id}`} name={`${c.id}|${r}`} defaultValue={cell.teacher_id ?? ''}>
                  <option value="">—</option>{data.pool.map((t: number) => <option key={t} value={t}>{T(t)?.name}</option>)}
                </select>); })])} />
          <div className="btn-row"><button className="btn ok">Save</button></div>
        </form>
      </>; }}</Load>
  );
}

export function ChairTemplate({ id }: { id: string }) {
  const { data, error } = useData<any>(`/chair/${id}/templates`);
  const { run, toast } = useApp();
  return (
    <Load data={data} error={error}>{() => { const locked = data.locked; return <>
      <PageHead title="Tabulation Sheet Template" sub="Defines the mark heads of every course and who enters each one. Completed when every course has a template." actions={<Back id={id} />} />
      <ExamHeader e={data.exam} />
      {data.exam.ie_status === 'Open' && <div className="note warn">Templates are locked while the internal evaluation window is open.</div>}
      {data.courses.map(({ course: c, saved, heads }: any) => {
        const all = locked ? heads : [...heads, { name: '', marks: '', provider: '' }];
        const save = (ev: React.FormEvent<HTMLFormElement>) => { ev.preventDefault(); const d = formValues(ev.currentTarget);
          const hs = (d['name[]'] || []).map((n: string, i: number) => ({ name: n, marks: Number(d['marks[]'][i] || 0), provider: d['provider[]'][i] })).filter((h: any) => h.name && h.provider);
          const total = hs.reduce((a: number, h: any) => a + h.marks, 0);
          if (total !== 100) return toast(`Heads add up to ${total}, not 100`, 'bad');
          if (hs.filter((h: any) => h.provider === 'Script').length > 1) return toast('Only one final-exam (script) head per course', 'bad');
          run(() => put(`/chair/${id}/templates/${c.id}`, { heads: hs }));
        };
        return (
          <form className="card" key={c.id + ':' + JSON.stringify(heads)} onSubmit={save}>
            <div className="card-head"><h3>{c.code} {c.title} <span className="muted">({c.course_type})</span></h3>{saved ? <Badge s="Completed" text="Saved" /> : <Badge s="Pending" />}</div>
            <Table headers={['Mark head', 'Marks', 'Provided by']} rows={all.map((h: any) => locked ? [h.name, fx(h.marks), PROVIDERS[h.provider] || ''] : [
              <input name="name[]" defaultValue={h.name} placeholder="Head name" />,
              <input type="number" name="marks[]" defaultValue={h.marks} min={0} max={100} style={{ maxWidth: 100 }} />,
              <select name="provider[]" defaultValue={h.provider}><option value="">—</option>{Object.entries(PROVIDERS).map(([k, v]) => <option key={k} value={k}>{v}</option>)}</select>])} />
            {!locked && <div className="btn-row"><button className="btn sm ok">Save template</button><span className="muted">Total must be 100. Leave a row empty to drop it.</span></div>}
          </form>
        );
      })}
    </>; }}</Load>
  );
}

export function ChairIe({ id }: { id: string }) {
  const { data, error } = useData<any>(`/chair/${id}/ie`);
  const { run, toast } = useApp();
  return (
    <Load data={data} error={error}>{() => { const e = data.exam; const open = e.ie_status === 'Open';
      const save = (ev: React.FormEvent<HTMLFormElement>) => { ev.preventDefault(); const go = submitter(ev); const d = formValues(ev.currentTarget);
        if (go !== 'close' && d.ie_end < d.ie_start) return toast('End date must be after the start date', 'bad');
        run(() => post(`/chair/${id}/ie`, { ie_start: d.ie_start, ie_end: d.ie_end, action: go === 'close' ? 'close' : 'open' }));
      };
      return <>
        <PageHead title="Internal Evaluation Window" sub="While open, course teachers can enter in-course marks." actions={<Back id={id} />} />
        <ExamHeader e={e} />
        <div className="grid two">
          <form className="card" key={`${e.ie_start}|${e.ie_end}`} onSubmit={save}>
            <h3>Window <Badge s={e.ie_status} /></h3>
            <div className="fields">
              <label className="f">Start date<input type="date" name="ie_start" defaultValue={e.ie_start || todayStr()} required /></label>
              <label className="f">End date<input type="date" name="ie_end" defaultValue={e.ie_end || ''} required /></label>
            </div>
            <div className="btn-row"><button className="btn ok" name="go" value="open">{open ? 'Update dates' : 'Open window'}</button>
              {open && <button className="btn danger" name="go" value="close" formNoValidate>Close window</button>}</div>
          </form>
          <div className="card"><h3>Course teachers</h3>
            <Table headers={['Course', 'Teacher', 'Marks']} rows={data.courses.map((r: any) => [<><b>{r.course.code}</b> {r.course.title}</>, r.teacher_name,
              r.submitted ? <Badge s="Submitted" /> : <Badge s="Pending" />])} /></div>
        </div>
      </>; }}</Load>
  );
}

export function ChairScripts({ id }: { id: string }) {
  const { data, error } = useData<any>(`/chair/${id}/scripts`);
  const { run } = useApp();
  const { tName } = useLookups();
  return (
    <Load data={data} error={error}>{() => <>
      <PageHead title="Script Evaluation Status" sub="Scripts are handed to each examiner as a top sheet; they draft and finalize marks." actions={<Back id={id} />} />
      <ExamHeader e={data.exam} />
      {data.third_needed.map((x: any) => (
        <div className="note warn" key={x.course_code}><b>{x.course_code}:</b> {x.count} script(s) differ by more than 20% between first and second examiner.{' '}
          {x.third_assigned ? 'Third examiner assigned.' : <><Link href={`/chair/${id}/examiners`}>Assign a third examiner</Link>.</>}</div>))}
      <div className="card">
        <Table headers={['Course', 'Role', 'Examiner', 'Scripts', 'Status', '']} empty="Assign examiners first." rows={data.topsheets.map(({ topsheet: t, course_code }: any) => [
          <b>{course_code}</b>, t.role + ' examiner', tName(t.teacher_id), data.eligible, <Badge s={t.status} />,
          t.status === 'New' ? <button className="btn sm" disabled={!data.eligible} title={data.eligible ? '' : 'No eligible students yet'}
            onClick={() => run(() => post(`/chair/${id}/topsheets/${t.id}/handover`))}>Hand over scripts</button> : ''])} />
      </div>
    </>}</Load>
  );
}

export function ChairTabsheet({ id }: { id: string }) {
  const { data, error } = useData<any>(`/chair/${id}/tabsheet`);
  const { run } = useApp();
  return (
    <Load data={data} error={error}>{() => { const e = data.exam; return <>
      <PageHead title="Tabulation Sheet" sub="Totals and grades per course (University grading: A+ ≥80 … D ≥40)." actions={<><Back id={id} /> <PrintBtn ghost /></>} />
      <ExamHeader e={e} />
      {data.missing.length > 0 && <div className="note warn"><b>Not ready:</b><ul style={{ margin: '6px 0 0' }}>{data.missing.map((m: string) => <li key={m}>{m}</li>)}</ul></div>}
      <TabSheet sheet={data.sheet} />
      {e.result_status === 'Not_Ready' && <div className="btn-row no-print"><button className="btn ok" disabled={!data.ready}
        onClick={() => run(() => post(`/chair/${id}/submit-result`), { confirm: 'Submit the tabulation to the ECO for publication?' })}>Submit to ECO for publication</button></div>}
    </>; }}</Load>
  );
}


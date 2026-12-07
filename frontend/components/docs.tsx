'use client';
// Printable documents: tabulation sheet (official format), routine, admit card,
// committee table, examiner-panel list.

import { Fragment } from 'react';
import { useApp, useLookups } from './ctx';
import { Table, PrintBtn } from './ui';
import { MEMBER_TYPES, fmtDate, fx } from '@/lib/format';

const GRADES: [string, string, string][] = [['80 and above', 'A+', '4.00'], ['75 to 79', 'A', '3.75'], ['70 to 74', 'A-', '3.50'], ['65 to 69', 'B+', '3.25'],
  ['60 to 64', 'B', '3.00'], ['55 to 59', 'B-', '2.75'], ['50 to 54', 'C+', '2.50'], ['45 to 49', 'C', '2.25'],
  ['40 to 44', 'D', '2.00'], ['Below 40', 'F', '0.00'], ['', 'I', 'Incomplete'], ['', 'W', 'Withdrawn']];

export function TabSheet({ sheet: s }: { sheet: any }) {
  const span = (c: any) => c.heads.length + 3;
  const statRow = (l: string, x: any) => <tr><td>{l}</td><td>{x.enrolment}</td><td>{x.present}</td><td>{x.absent}</td><td>{x.passed}</td><td>{x.percentage}</td></tr>;
  let k = 0;
  return (
    <div className="tsx">
      <table className="tsx-top"><tbody><tr>
        <td className="tsx-side"><table className="tsx-box"><tbody>
          <tr><th colSpan={3}>INSTRUCTIONS</th></tr><tr><th>Numerical Marks</th><th>Letter Grade</th><th>Grade Points</th></tr>
          {GRADES.map(([r, l, p]) => <tr key={l}><td>{r}</td><td>{l}</td><td>{p}</td></tr>)}
          <tr><td colSpan={3}>Minimum CGPA required for promotion: 2.00</td></tr>
        </tbody></table></td>
        <td className="tsx-title"><div className="tsx-logo">DU</div><div className="tsx-uni">UNIVERSITY OF DHAKA</div>
          <div className="tsx-name">{s.heading}</div>
          <div>(Session of Registration: {s.session})</div><div>Examination Held in: {s.held_in}</div><div>Subject: {s.subject}</div></td>
        <td className="tsx-side tsx-bottom"><table className="tsx-box"><tbody>
          <tr><th colSpan={6}>STATISTICS OF THE RESULTS</th></tr>
          <tr><th></th><th>Enrolment</th><th>Present</th><th>Absent</th><th>Passed</th><th>Percentage</th></tr>
          {statRow('Male', s.stats_male)}{statRow('Female', s.stats_female)}{statRow('Total', s.stats_total)}
        </tbody></table></td>
      </tr></tbody></table>

      <div className="tsx-wrap"><table className="tsx-main"><thead>
        <tr>
          <th rowSpan={4} className="v"><span>Name of Hall</span></th><th rowSpan={4} className="v"><span>Registration No.</span></th><th rowSpan={4} className="v"><span>Session</span></th>
          <th rowSpan={4} className="v"><span>Class Roll No.</span></th><th rowSpan={4} className="v"><span>Exam Roll No.</span></th><th rowSpan={4}>Name of the Candidates</th><th rowSpan={4}>Appeared Courses</th>
          {s.courses.map((c: any) => <th key={c.id} colSpan={span(c)}>{c.code}</th>)}
          <th rowSpan={4} className="v"><span>Total Credit</span></th><th rowSpan={4} className="v"><span>Total GP</span></th>
          <th rowSpan={4} className="v"><span>{s.year_sem} GPA</span></th><th rowSpan={4} className="v"><span>Results</span></th><th rowSpan={4}>Remarks</th>
        </tr>
        <tr>{s.courses.map((c: any) => <th key={c.id} colSpan={span(c)}>{c.title}</th>)}</tr>
        <tr>{s.courses.map((c: any) => <th key={c.id} colSpan={span(c)}>{c.credit} Credit / Full Marks - {fx(c.full_marks)}</th>)}</tr>
        <tr>{s.courses.map((c: any) => (
          <Fragment key={c.id}>
            {c.heads.map((h: any, i: number) => <th key={i} className="v"><span>{h.name} ({fx(h.marks)})</span></th>)}
            <th className="v"><span>Total Marks</span></th><th className="v"><span>Letter Grade</span></th><th className="v"><span>Grade Point</span></th>
          </Fragment>
        ))}</tr>
      </thead>
      <tbody>
        {s.rows.length ? s.rows.map((r: any) => (
          <tr key={r.roll}>
            <td>{r.hall}</td><td className="c nw">{r.registration_no}</td><td className="c nw">{r.session}</td><td className="c">{r.class_roll}</td>
            <td className="c b">{r.roll}</td><td>{r.name}</td><td className="sm">{r.appeared}</td>
            {r.cells.map((cell: any, ci: number) => {
              const c = s.courses[ci];
              if (!cell.has_template) return <Fragment key={ci}><td></td><td></td><td></td></Fragment>;
              return (
                <Fragment key={ci}>
                  {c.heads.length > 0 && cell.values.map((v: any, i: number) => (
                    <td key={i} className="c">{fx(v)}{c.heads[i]?.provider === 'Script' && cell.third ? <sup>*</sup> : null}</td>
                  ))}
                  <td className="c b">{fx(cell.total)}</td>
                  <td className={'c b ' + (cell.letter === 'F' ? 'f' : '')}>{cell.letter || ''}</td>
                  <td className="c">{cell.gp === null || cell.gp === undefined ? '' : Number(cell.gp).toFixed(2)}</td>
                </Fragment>
              );
            })}
            <td className="c">{r.total_credit ?? ''}</td><td className="c">{r.total_gp === null ? '' : Number(r.total_gp).toFixed(2)}</td>
            <td className="c b">{r.gpa === null ? '' : Number(r.gpa).toFixed(2)}</td>
            <td className="c">{r.result === 'Failed' ? <b className="f">Failed</b> : r.result}</td><td className="sm">{r.remarks}</td>
          </tr>
        )) : <tr><td colSpan={40}>No eligible students.</td></tr>}
      </tbody></table></div>
      {s.any_third && <div className="tsx-note"><sup>*</sup> Final exam mark includes the third examiner (first and second examiners differed by more than 20%).</div>}

      <table className="tsx-foot"><tbody><tr>
        <td><table><tbody><tr><td className="tsx-lbl">Full Name of Tabulators</td><td><table><tbody>
          {s.tabulators.map((n: string, i: number) => <tr key={i}><td>{i + 1}. {n}</td></tr>)}
          <tr><td className="tsx-dot">Dated, the ......................</td></tr>
        </tbody></table></td></tr></tbody></table></td>
        <td><table><tbody><tr><td className="tsx-lbl">Name and Signature of Chairman and Members of the Examination Committee</td><td><table><tbody>
          {s.signers.map((m: any, i: number) => { k += 1; return <tr key={i}><td>{k}. {m.name}</td><td>- {m.role}</td><td>{k}. Signature ......................</td></tr>; })}
        </tbody></table></td></tr></tbody></table></td>
        <td className="tsx-auth"><div className="tsx-line"></div>Controller of Examinations<br />University of Dhaka<div className="tsx-dot">Date ......................</div></td>
        <td className="tsx-auth"><div className="tsx-line"></div>Pro-Vice Chancellor<div className="tsx-dot">Date ......................</div></td>
      </tr></tbody></table>
      <div className="tsx-pub">Date of result published: {s.published_on ? fmtDate(s.published_on) : '......................'}</div>
    </div>
  );
}

/** routine rows from the API: {course_code, course_title, date, weekday, time, duration} */
export function RoutineDoc({ exam, rows, venue }: { exam: any; rows: any[]; venue: string }) {
  return (
    <div className="doc">
      <div className="doc-head"><h2>University of Dhaka</h2><p>{exam.department.name}</p><p><b>Routine – {exam.title}</b></p></div>
      <Table headers={['Date', 'Day', 'Course', 'Title', 'Time', 'Duration']}
        rows={rows.map((r) => [fmtDate(r.date), r.weekday, r.course_code, r.course_title, r.time, r.duration + ' h'])} />
      <p><b>Venue:</b> {venue || '—'}</p>
    </div>
  );
}

export function AdmitCard({ a }: { a: any }) {
  return (
    <>
      <div className="doc admit">
        <div className="doc-head"><h2>University of Dhaka</h2><p><b>ADMIT CARD</b></p><p>{a.exam_title}</p></div>
        <div className="kv">
          <b>Exam roll</b><span><b>{a.roll}</b></span><b>Name</b><span>{a.name}</span><b>Registration</b><span>{a.registration_no}</span>
          <b>Department</b><span>{a.department}</span><b>Hall</b><span>{a.hall}</span><b>Status</b><span>{a.status}</span><b>Venue</b><span>{a.venue || '—'}</span>
        </div>
        <Table headers={['Date', 'Time', 'Course', 'Title']} rows={a.routine.map((r: any) => [fmtDate(r.date), r.time, r.course_code, r.course_title])} />
        <p className="muted" style={{ marginTop: 14 }}>Bring this card and your university ID to every exam.</p>
      </div>
      <div className="btn-row no-print"><PrintBtn /></div>
    </>
  );
}

export function CommitteeTable({ members, onRemove }: { members: any[]; onRemove?: (m: any) => void }) {
  const { tName, tDesc } = useLookups();
  const rows = members.slice().sort((a, b) => a.member_type - b.member_type).map((m) => [
    <b>{MEMBER_TYPES[m.member_type]}</b>, tName(m.teacher_id), tDesc(m.teacher_id),
    onRemove ? <button className="btn danger sm" onClick={() => onRemove(m)}>Remove</button> : '',
  ]);
  return <Table headers={['Role', 'Name', 'Designation / Organisation', '']} rows={rows} empty="No members yet." />;
}

/** members from GET /panel-sessions/{sid}/members */
export function PanelMembersTable({ members }: { members: any[] }) {
  const { T, tOrg } = useLookups();
  const rows = members.map((m, i) => { const t = T(m.teacher_id) || {};
    return [i + 1, m.department_code, <b>{t.name}</b>, t.designation, t.name ? tOrg(t) : '', m.member_type]; });
  return <Table headers={['#', 'For dept', 'Name', 'Designation', 'Department / Organisation', 'Type']} rows={rows} empty="No members." />;
}

/** opens a modal after loading something from the API */
export function useLoadModal() {
  const { openModal, toast } = useApp();
  return async (title: string, load: () => Promise<any>, render: (d: any) => React.ReactNode) => {
    try { const d = await load(); openModal(title, render(d)); } catch (e: any) { toast(e.message, 'bad'); }
  };
}

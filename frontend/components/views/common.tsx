'use client';
// Shared views: process tracker, role dashboards switch, tabulation sheet page.

import Link from 'next/link';
import { useApp, useData } from '../ctx';
import { Badge, ExamHeader, Load, MiniFlow, NextStep, PageHead, PrintBtn, Table, Timeline } from '../ui';
import { TabSheet } from '../docs';
import { DeptDashboard } from './dept';
import { DeanDashboard, EcoDashboard } from './dean-eco';
import { TeacherDashboard } from './teacher';
import { HallDashboard, StudentDashboard } from './hall-student';

export function Home() {
  const { me } = useApp();
  switch (me.user.role) {
    case 'department': return <DeptDashboard />;
    case 'dean': return <DeanDashboard />;
    case 'eco': return <EcoDashboard />;
    case 'teacher': return <TeacherDashboard />;
    case 'hall': return <HallDashboard />;
    case 'student': return <StudentDashboard />;
    default: return null;
  }
}

/** exam rows used on dashboards: title link, (dept), mini flow, next step */
export function ExamProgressTable({ exams, dept }: { exams: any[]; dept?: boolean }) {
  return (
    <Table headers={dept ? ['Exam', 'Department', 'Progress', 'Next step'] : ['Exam', 'Progress', 'Next step']}
      rows={exams.map((e) => [<Link href={`/flow/${e.id}`}>{e.title}</Link>, ...(dept ? [e.department.code] : []), <MiniFlow exam={e} />, <NextStep exam={e} />])}
      empty="No exams yet." />
  );
}

export function FlowList() {
  const { data, error } = useData<any[]>('/flow');
  return (
    <Load data={data} error={error}>{() => <>
      <PageHead title="Process Tracker" sub="Where every exam stands in the end-to-end flow, and who has to act next." />
      <div className="card">
        <Table headers={['Exam', 'Progress', 'Next step']} rows={data.map((e) => [
          <><Link href={`/flow/${e.id}`}><b>{e.title}</b></Link><div className="muted">{e.department.name}</div></>, <MiniFlow exam={e} />, <NextStep exam={e} />])} />
      </div>
      <div className="grid two">
        <div className="card"><h3>Department Chairman</h3><p className="muted">Head of the department (office login). Permanent role.</p><ul>
          <li>Academic operation: courses, course teachers, students</li><li>Examiner panel – submits to the Dean</li>
          <li>Creates the exam and <b>forms the exam committee</b>, forwards it to the Dean</li><li>Collegiate decision on student form fill-up</li></ul></div>
        <div className="card"><h3>Exam Committee Chairman</h3><p className="muted">A teacher appointed for one exam. Gets this role only after the ECO approves the committee.</p><ul>
          <li>Exam routine and form fill-up initiation</li><li>Invigilators, tabulators, question setters, script examiners</li>
          <li>Tabulation template and internal evaluation window</li><li>Script evaluation follow-up, tabulation sheet, submits result to ECO</li></ul></div>
      </div>
    </>}</Load>
  );
}

export function FlowDetail({ id }: { id: string }) {
  const { data, error } = useData<any>(`/flow/${id}`);
  return (
    <Load data={data} error={error}>{() => { const e = data.exam; return <>
      <PageHead title="Process Tracker" actions={<>
        <Link className="btn ghost" href="/flow">All exams</Link>
        {data.can_view_tabsheet && <Link className="btn ghost" href={`/tabsheet/${e.id}`}>Tabulation sheet</Link>}
      </>} />
      <ExamHeader e={e} />
      <div className="grid two">
        <div className="card"><h2>Steps</h2><div className="flow">
          {e.steps.map((s: any, i: number) => (
            <div key={i} className={'step ' + s.state}>
              <div className="dot">{s.state === 'done' ? '✓' : i + 1}</div>
              <div><h3>{s.title}</h3><div className="muted">{s.detail}</div>{s.state === 'current' && <div className="who-next">Waiting on: {s.who}</div>}</div>
              <div className="muted">{s.who}</div>
            </div>
          ))}
        </div></div>
        <div className="card"><h2>Activity log</h2><Timeline log={data.log} /></div>
      </div>
    </>; }}</Load>
  );
}

export function TabsheetPage({ id }: { id: string }) {
  const { data, error } = useData<any>(`/exams/${id}/tabsheet`);
  return (
    <Load data={data} error={error}>{() => <>
      <PageHead title="Tabulation Sheet" sub={data.exam.title} actions={<><Link className="btn ghost" href={`/flow/${id}`}>Track</Link> <PrintBtn /></>} />
      <TabSheet sheet={data.sheet} />
    </>}</Load>
  );
}


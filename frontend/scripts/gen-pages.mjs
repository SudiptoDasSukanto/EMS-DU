// Generates the thin route files in app/(app)/ – one per prototype route.
// Run: node scripts/gen-pages.mjs
import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';

// [route, component, module, props (from params)]
const R = [
  ['', 'Home', 'common', ''],
  ['flow', 'FlowList', 'common', ''],
  ['flow/[id]', 'FlowDetail', 'common', 'id'],
  ['tabsheet/[id]', 'TabsheetPage', 'common', 'id'],
  ['ops', 'Operations', 'dept', ''],
  ['op/[id]', 'OperationDetail', 'dept', 'id'],
  ['panel', 'PanelList', 'dept', ''],
  ['panel/[sid]', 'PanelDetail', 'dept', 'sid'],
  ['exams', 'DeptExams', 'dept', ''],
  ['committee/[id]', 'DeptCommittee', 'dept', 'id'],
  ['ff-dept', 'DeptFormFillup', 'dept', ''],
  ['dean/panel', 'DeanPanel', 'dean-eco', ''],
  ['dean/committees', 'DeanCommittees', 'dean-eco', ''],
  ['dean/committee/[id]', 'DeanCommittee', 'dean-eco', 'id'],
  ['eco/panel', 'EcoPanel', 'dean-eco', ''],
  ['eco/committees', 'EcoCommittees', 'dean-eco', ''],
  ['eco/committee/[id]', 'EcoCommittee', 'dean-eco', 'id'],
  ['eco/routines', 'EcoRoutines', 'dean-eco', ''],
  ['eco/routine/[id]', 'EcoRoutine', 'dean-eco', 'id'],
  ['eco/ff', 'EcoFormFillup', 'dean-eco', ''],
  ['eco/students', 'EcoStudents', 'dean-eco', ''],
  ['eco/sheets', 'EcoSheets', 'dean-eco', ''],
  ['eco/results', 'EcoResults', 'dean-eco', ''],
  ['eco/result/[id]', 'EcoResult', 'dean-eco', 'id'],
  ['t/courses', 'MyCourses', 'teacher', ''],
  ['t/internal/[e]/[c]', 'MarksEntry', 'teacher', 'exam=e,course=c,provider:Teacher,back:/t/courses'],
  ['t/chair', 'ChairList', 'teacher', ''],
  ['t/scripts', 'MyScripts', 'teacher', ''],
  ['t/script/[id]', 'ScriptEntry', 'teacher', 'id'],
  ['t/tabulator', 'TabulatorDuties', 'teacher', ''],
  ['t/tabulate/[e]/[c]', 'MarksEntry', 'teacher', 'exam=e,course=c,provider:Tabulator,back:/t/tabulator'],
  ['t/invig', 'Invigilation', 'teacher', ''],
  ['chair/[id]', 'ChairOverview', 'chair', 'id'],
  ['chair/[id]/routine', 'ChairRoutine', 'chair', 'id'],
  ['chair/[id]/ff', 'ChairFormFillup', 'chair', 'id'],
  ['chair/[id]/invig', 'ChairInvigilators', 'chair', 'id'],
  ['chair/[id]/tabulators', 'ChairTabulators', 'chair', 'id'],
  ['chair/[id]/examiners', 'ChairExaminers', 'chair', 'id'],
  ['chair/[id]/template', 'ChairTemplate', 'chair', 'id'],
  ['chair/[id]/ie', 'ChairIe', 'chair', 'id'],
  ['chair/[id]/scripts', 'ChairScripts', 'chair', 'id'],
  ['chair/[id]/tabsheet', 'ChairTabsheet', 'chair', 'id'],
  ['hall/admit', 'HallAdmit', 'hall-student', ''],
  ['s/apply/[id]', 'StudentApply', 'hall-student', 'id'],
  ['s/result/[id]', 'StudentResult', 'hall-student', 'id'],
];

const props = (spec) => spec ? spec.split(',').map((p) => {
  if (p.includes(':')) { const [k, v] = p.split(':'); return `${k}="${v}"`; }
  const [k, v = k] = p.split('='); return `${k}={params.${v}}`;
}).join(' ') : '';

for (const [route, comp, mod, spec] of R) {
  const file = join('app', '(app)', route, 'page.tsx');
  mkdirSync(dirname(file), { recursive: true });
  const sig = spec ? '{ params }: { params: any }' : '';
  writeFileSync(file, `'use client';\nimport { ${comp} } from '@/components/views/${mod}';\n\nexport default function Page(${sig}) {\n  return <${comp} ${props(spec)} />;\n}\n`);
}
console.log(`generated ${R.length} pages`);

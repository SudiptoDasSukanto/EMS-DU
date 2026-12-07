// End-to-end API smoke test (Node 18+, no dependencies).
//
//   node scripts/smoke-test.mjs                 # API at http://127.0.0.1:8080
//   API=http://localhost:8080 node scripts/smoke-test.mjs
//
// 1. resets the database to the seed data (needs DEMO_MODE=true)
// 2. calls every read endpoint as every role
// 3. walks exam 1 (fresh exam) from committee formation to the first
//    eligible student, checking each status change on the way
// 4. resets the database again so you start clean

const API = (process.env.API || 'http://127.0.0.1:8080') + '/api';
let pass = 0, fail = 0;

const plus = (n) => { const d = new Date(); d.setDate(d.getDate() + n); return d.toISOString().slice(0, 10); };

async function call(token, method, path, body) {
  const res = await fetch(API + path, {
    method,
    headers: { 'Content-Type': 'application/json', ...(token ? { Authorization: 'Bearer ' + token } : {}) },
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  const data = await res.json().catch(() => ({}));
  return { status: res.status, data };
}

function check(name, cond, extra = '') {
  if (cond) { pass++; console.log('  ✔ ' + name); }
  else { fail++; console.log('  ✘ ' + name + (extra ? '  →  ' + extra : '')); }
}

async function login(username) {
  const r = await call(null, 'POST', '/auth/login', { username, password: 'password' });
  if (r.status !== 200) throw new Error(`login ${username} failed: ${JSON.stringify(r.data)}`);
  return r.data.token;
}

/** GET that must return 200 */
async function ok(token, path, name = 'GET ' + path) {
  const r = await call(token, 'GET', path);
  check(name, r.status === 200, `${r.status} ${JSON.stringify(r.data)}`);
  return r.data;
}
/** mutation that must return 200 + {ok:true} */
async function act(token, method, path, body, name) {
  const r = await call(token, method, path, body);
  check(name || `${method} ${path}`, r.status === 200 && r.data.ok, `${r.status} ${JSON.stringify(r.data)}`);
  return r.data;
}

async function main() {
  console.log(`API: ${API}\n`);

  console.log('Health & auth');
  await ok(null, '/health');
  const cfg = await ok(null, '/config');
  check('demo mode is on (needed for reset)', cfg.demo_mode === true);
  const bad = await call(null, 'POST', '/auth/login', { username: 'eco', password: 'wrong' });
  check('wrong password is rejected', bad.status === 400);
  const noAuth = await call(null, 'GET', '/flow');
  check('API needs a token', noAuth.status === 401);

  const eco = await login('eco');
  await act(eco, 'POST', '/admin/reset', {}, 'reset to seed data');

  const T = {};
  for (const u of ['dept_demet', 'dept_ocn', 'dean_f1', 'eco', 'hall_h1', 'hall_h2', 't_T1', 't_T2', 't_T3', 't_T4', 't_T5', 't_X1', 's_S101', 's_S102', 's_S201', 's_S401'])
    T[u] = await login(u);
  const users = await ok(null, '/auth/users');
  check('demo user list has 16+ users', users.length >= 16);
  const sw = await call(null, 'POST', '/auth/switch', { user_id: users[0].id });
  check('switch user (demo) returns a token', sw.status === 200 && !!sw.data.token);

  console.log('\nRead endpoints – every role');
  for (const u of Object.keys(T)) await ok(T[u], '/auth/me', `GET /auth/me as ${u}`);
  await ok(eco, '/refs');
  const flow = await ok(eco, '/flow');
  check('4 seeded exams', flow.length === 4);
  for (const e of flow) await ok(eco, `/flow/${e.id}`);
  await ok(eco, '/exams/2/tabsheet');
  await ok(eco, '/exams/4/tabsheet');
  await ok(eco, '/exams/2/routine');
  await ok(eco, '/committees/2');
  await ok(eco, '/panel-sessions/1/members?faculty_id=1');

  for (const p of ['/dashboard', '/operations', '/operations/1', '/panel', '/panel/1', '/panel/2', '/exams', '/committee/1', '/form-fillup'])
    await ok(T.dept_demet, '/dept' + p);
  for (const p of ['/dashboard', '/panel', '/committees']) await ok(T.dean_f1, '/dean' + p);
  for (const p of ['/dashboard', '/panel', '/committees', '/routines', '/form-fillup', '/students', '/sheets', '/sheets/2?kind=roll', '/sheets/2?kind=attendance', '/results'])
    await ok(eco, '/eco' + p);
  for (const p of ['/dashboard', '/courses', '/chair', '/scripts', '/tabulator', '/invigilation']) await ok(T.t_T2, '/teacher' + p);
  for (const p of ['', '/routine', '/invigilators', '/tabulators', '/examiners', '/templates', '/ie', '/scripts', '/tabsheet']) await ok(T.t_T2, '/chair/2' + p);
  await ok(T.hall_h1, '/hall/applications');
  await ok(T.hall_h1, '/hall/admit-cards');
  await ok(T.s_S401, '/student/dashboard');
  const res = await ok(T.s_S401, '/student/result/4');
  check('published result has a GPA', !!res.gpa, JSON.stringify(res));

  console.log('\nPermissions');
  check('student cannot open ECO pages', (await call(T.s_S102, 'GET', '/eco/dashboard')).status === 403);
  check('other department cannot open DEMET exam committee', (await call(T.dept_ocn, 'GET', '/dept/committee/1')).status === 403);
  check('non-chairman cannot open chairman tasks', (await call(T.t_T1, 'GET', '/chair/2')).status === 403);

  console.log('\nExam 1 – full approval chain');
  const d = T.dept_demet;
  const c = await ok(d, '/dept/committee/1', 'committee page (exam 1)');
  check('committee starts empty with 4 problems', c.members.length === 0 && c.problems.length === 4);
  const r1 = await call(d, 'POST', '/dept/committee/1/forward', {});
  check('cannot forward an incomplete committee', r1.status === 400);
  await act(d, 'POST', '/dept/committee/1/members', { teacher_id: 3, member_type: 1 }, 'add Chairman (T3)');
  const dup = await call(d, 'POST', '/dept/committee/1/members', { teacher_id: 2, member_type: 1 });
  check('second Chairman is rejected', dup.status === 400);
  await act(d, 'POST', '/dept/committee/1/members', { teacher_id: 1, member_type: 2 }, 'add Member (T1)');
  await act(d, 'POST', '/dept/committee/1/members', { teacher_id: 12, member_type: 3 }, 'add External Member (X1)');
  await act(d, 'POST', '/dept/committee/1/members', { teacher_id: 4, member_type: 4 }, 'add Tabulator (T4)');
  await act(d, 'POST', '/dept/committee/1/forward', {}, 'forward to Dean');

  await act(T.dean_f1, 'POST', '/dean/committees/1/recommend', {}, 'Dean recommends');
  await act(T.dean_f1, 'POST', '/dean/committees/1/ac-decision', { meeting: '15/2026', date: plus(0), resolution: '3', decision: 'approve' }, 'Academic Committee approves');
  await act(eco, 'POST', '/eco/committees/1/approve', {}, 'ECO approves committee');
  let s = (await ok(eco, '/flow/1')).exam;
  check('committee status = Approved', s.committee_status === 'Approved');

  const chair = await login('t_T3');
  const me = await ok(chair, '/auth/me');
  check('T3 now has the chairman duty', me.duties && me.duties.chair >= 1);
  const rt = await ok(chair, '/chair/1/routine');
  check('routine lists the 4 theory courses', rt.rows.length === 4, JSON.stringify(rt.rows));
  const rows = rt.rows.map((r, i) => ({ course_id: r.course_id, date: plus(20 + i * 2), time: '10:00', duration: 4 }));
  await act(chair, 'POST', '/chair/1/routine', { rows, forward: true }, 'chairman forwards routine');
  await act(eco, 'POST', '/eco/routines/1', { rows: [], venue: 'Meteorology Building, Room 101', decision: 'approve' }, 'ECO approves routine');
  await act(chair, 'POST', '/chair/1/form-fillup/initiate', {}, 'chairman initiates form fill-up');
  await act(eco, 'POST', '/eco/form-fillup/1', { ff_start: plus(-1), ff_close: plus(10) }, 'ECO opens form fill-up window');

  const st = await ok(T.s_S102, '/student/dashboard', 'student dashboard (S102)');
  check('student can apply', st.can_apply === true, JSON.stringify(st));
  await act(T.s_S102, 'POST', '/student/apply/1', {}, 'student applies');
  const again = await call(T.s_S102, 'POST', '/student/apply/1', {});
  check('second application is rejected', again.status === 400);
  await act(d, 'POST', '/dept/exams/1/accept-all', {}, 'department applies collegiate suggestion');
  const hallTok = (await ok(T.s_S102, '/student/dashboard')).profile.student.hall_id === 2 ? T.hall_h2 : T.hall_h1; // S102 lives in Rokeya Hall (hall_h2)
  await act(hallTok, 'POST', '/hall/exams/1/approve-all', {}, 'hall approves all pending');

  s = (await ok(T.s_S102, '/student/dashboard', 'student dashboard after approvals'));
  if (s.application.fee_status === 'Due') {
    await act(eco, 'POST', `/eco/applications/${s.application.id}/fee`, { date: plus(0), receipt: 'TXN-1' }, 'ECO records fine');
    s = await ok(T.s_S102, '/student/dashboard');
  }
  check('student is eligible', s.eligible === true, JSON.stringify(s.application));
  check('admit card available', s.admit_card === true);
  await ok(T.s_S102, `/applications/${s.application.id}/admit-card`, 'GET admit card');

  console.log('\nExam 1 – chairman tasks');
  await act(chair, 'POST', '/chair/1/invigilators', { course_id: rows[0].course_id, teacher_id: 1 }, 'add invigilator');
  const ex = await ok(chair, '/chair/1/examiners');
  const assignments = ex.courses.flatMap((x) => [
    { course_id: x.course.id, role: 'First', teacher_id: 1 }, { course_id: x.course.id, role: 'Second', teacher_id: 2 }]);
  await act(chair, 'PUT', '/chair/1/examiners', { assignments }, 'assign first/second examiners');
  const tpl = await ok(chair, '/chair/1/templates');
  for (const x of tpl.courses) await act(chair, 'PUT', `/chair/1/templates/${x.course.id}`, { heads: x.heads }, `save template ${x.course.code}`);
  const badTpl = await call(chair, 'PUT', `/chair/1/templates/${tpl.courses[0].course.id}`, { heads: [{ name: 'X', marks: 50, provider: 'Teacher' }] });
  check('template that does not add up to 100 is rejected', badTpl.status === 400);
  s = (await ok(eco, '/flow/1')).exam;
  check('template status = Completed', s.template_status === 'Completed');
  await act(chair, 'POST', '/chair/1/ie', { ie_start: plus(0), ie_end: plus(7), action: 'open' }, 'open internal evaluation window');
  const tc = await ok(T.t_T1, '/teacher/courses');
  check('course teacher T1 can enter marks', tc.some((x) => x.exam_id === 1 && x.can_enter));

  console.log('\nReset');
  await act(eco, 'POST', '/admin/reset', {}, 'reset to seed data');
  s = (await ok(eco, '/flow/1')).exam;
  check('exam 1 is fresh again', s.committee_status === 'Pending');

  console.log(`\n${pass} passed, ${fail} failed`);
  process.exit(fail ? 1 : 0);
}

main().catch((e) => { console.error('\nFAILED:', e.message); process.exit(1); });

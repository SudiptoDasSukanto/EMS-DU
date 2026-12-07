// Sidebar menu per role and the user-switcher groups – same as navFor()/layout() in the prototype.
import type { Me } from './ctx';

export type NavItem = [href: string, label: string, icon: string];

export function navFor(me: Me): NavItem[] {
  const common: NavItem[] = [['/flow', 'Process Tracker', '◎']];
  switch (me.user.role) {
    case 'department':
      return [['/', 'Dashboard', '⌂'], ['/ops', 'Academic Operations', '▤'], ['/panel', 'Examiner Panel', '☷'],
        ['/exams', 'Exams & Committee', '✎'], ['/ff-dept', 'Student Form Fill-up', '☑'], ...common];
    case 'dean':
      return [['/', 'Dashboard', '⌂'], ['/dean/panel', 'Examiner Panel Approval', '☷'], ['/dean/committees', 'Exam Committee Approval', '✎'], ...common];
    case 'eco':
      return [['/', 'Dashboard', '⌂'], ['/eco/panel', 'Examiner Panel', '☷'], ['/eco/committees', 'Exam Committees', '✎'],
        ['/eco/routines', 'Exam Routines', '◷'], ['/eco/ff', 'Form Fill-up', '☑'], ['/eco/students', 'Students & Fees', '☺'],
        ['/eco/sheets', 'Attendance / Roll Sheets', '▦'], ['/eco/results', 'Results', '★'], ...common];
    case 'teacher': {
      const d = me.duties || { chair: 0, tab: 0, scripts: 0, courses: 0, invig: 0 };
      const n: NavItem[] = [['/', 'Dashboard', '⌂']];
      if (d.courses) n.push(['/t/courses', 'My Courses – In-course Marks', '▤']);
      if (d.chair) n.push(['/t/chair', 'Exam Committee Chairman', '✎']);
      if (d.scripts) n.push(['/t/scripts', 'Script Evaluation', '✍']);
      if (d.tab) n.push(['/t/tabulator', 'Tabulation Duties', '▦']);
      if (d.invig) n.push(['/t/invig', 'Invigilation Duties', '◷']);
      return [...n, ...common];
    }
    case 'hall':
      return [['/', 'Form Fill-up Approval', '☑'], ['/hall/admit', 'Admit Cards', '▣']];
    case 'student':
      return [['/', 'My Exams', '⌂']];
    default:
      return common;
  }
}

/** users grouped like the prototype's "Simulate as" select */
export function groupUsers(users: any[]): [string, any[]][] {
  const groups: [string, (u: any) => boolean][] = [
    ['Department Chairman', (u) => u.role === 'department'],
    ['Exam Committee Chairman', (u) => u.role === 'teacher' && u.is_committee_chair],
    ['Teachers', (u) => u.role === 'teacher' && !u.is_committee_chair],
    ['Dean', (u) => u.role === 'dean'],
    ['Exam Controller Office', (u) => u.role === 'eco'],
    ['Hall', (u) => u.role === 'hall'],
    ['Students', (u) => u.role === 'student'],
  ];
  return groups.map(([g, f]) => [g, users.filter(f)] as [string, any[]]).filter(([, l]) => l.length);
}

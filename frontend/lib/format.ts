// Labels, tones and formatting – same tables as the prototype (core.js).

export const LABELS: Record<string, string> = {
  Pending: 'Pending', Not_Created: 'Not Created', Forwarded_to_Dean: 'With Dean', Dean_Approved: 'With Academic Committee',
  AC_Approved: 'With ECO', Approved: 'Approved', Returned: 'Returned', Draft: 'Draft', Approval_Pending: 'Approval Pending (ECO)',
  Initiated: 'Initiated (ECO approval pending)', Completed: 'Completed', Open: 'Open', Closed: 'Closed', Not_Ready: 'Not Ready',
  Tabulated: 'Submitted to ECO', Published: 'Published', Submitted: 'Submitted', Forwarded: 'Forwarded', New: 'New',
  HandedOver: 'Scripts Handed Over', Drafted: 'Drafted', Finalized: 'Finalized', Collegiate: 'Collegiate',
  Non_Collegiate: 'Non-collegiate', Dis_Collegiate: 'Dis-collegiate', Rejected: 'Rejected', Paid: 'Fee Paid',
  Not_Required: 'No fee', Due: 'Fee Due',
};

export const TONE: Record<string, string> = {
  Approved: 'ok', Completed: 'ok', Published: 'ok', Finalized: 'ok', Collegiate: 'ok', Forwarded: 'ok', Paid: 'ok', Not_Required: 'ok', Open: 'ok',
  Returned: 'bad', Rejected: 'bad', Dis_Collegiate: 'bad', Due: 'bad',
  Not_Created: 'mute', Not_Ready: 'mute', Closed: 'mute', New: 'mute',
};

export const label = (s: string | null | undefined) => (s ? LABELS[s] || s : '');

export const MEMBER_TYPES: Record<number, string> = { 1: 'Chairman', 2: 'Member', 3: 'External Member', 4: 'Tabulator' };

export const PROVIDERS: Record<string, string> = {
  Script: 'Script Evaluators (final exam)', Teacher: 'Course Teacher', Tabulator: 'Tabulator(s)', Attendance: 'LMS Class Attendance',
};

const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];

/** "2026-12-06" → "06 Dec 2026" */
export function fmtDate(s?: string | null): string {
  if (!s) return '—';
  const [y, m, d] = s.slice(0, 10).split('-');
  if (!y || !m || !d) return s;
  return `${d} ${MONTHS[Number(m) - 1]} ${y}`;
}

export function weekday(s: string): string {
  return new Date(s + 'T00:00:00').toLocaleDateString('en-GB', { weekday: 'long' });
}

export function todayStr(): string {
  const d = new Date();
  const p = (n: number) => String(n).padStart(2, '0');
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}`;
}

/** tabulation sheet number: 12 → "12", 12.5 → "12.5", null → "" */
export const fx = (n: number | null | undefined) =>
  n === null || n === undefined ? '' : Number.isInteger(n) ? String(n) : n.toFixed(1);

/** Reads a submitted form: plain fields as strings, `name[]` fields as arrays. */
export function formValues(form: HTMLFormElement): Record<string, any> {
  const out: Record<string, any> = {};
  new FormData(form).forEach((v, k) => {
    const val = typeof v === 'string' ? v.trim() : v;
    if (k.endsWith('[]')) (out[k] = out[k] || []).push(val);
    else out[k] = val;
  });
  return out;
}

/** value of the button that submitted the form (e.g. "draft" / "final") */
export function submitter(e: React.FormEvent): string {
  const s = (e.nativeEvent as SubmitEvent).submitter as HTMLButtonElement | null;
  return s?.value || '';
}

# Testing

There are three levels of tests:

1. Unit tests for the business rules, written in Rust.
2. An API smoke test that calls the running backend end to end.
3. A manual click-through in the browser for every role.

## 1. Unit tests (Rust)

```powershell
cd backend
cargo test
```

What they cover:
- `services/rules.rs`
  - attendance mark table
  - collegiate suggestion (≥75 / ≥60 / below)
  - eligibility
  - grade table (A+ … F)
  - 20 % rule for the first and second examiner, and the third examiner taking the closer mark
  - exam fee
- `utils/jwt.rs`: sign and verify round trip, tampered token.

They need no database.

## 2. API smoke test

The backend must be running with `DEMO_MODE=true`, because the test resets the data at the start and at the end. Then, from the `ems-fullstack` folder:

```powershell
node scripts/smoke-test.mjs
```

To use another address: `$env:API="http://127.0.0.1:8080"; node scripts/smoke-test.mjs`.

What it does:

| Part | Checks |
|---|---|
| Health & auth | `/api/health`, `/api/config`, wrong password → 400, no token → 401, login for all 16 demo users, demo user switch |
| Read endpoints | every dashboard and list page of every role, the tabulation sheets of exams 2 and 4, the routine, roll and attendance sheets, the published result of `s_S401` |
| Permissions | student → ECO page = 403, other department → 403, non-chairman → chairman page = 403 |
| Exam 1, full chain | committee validation (needs exactly one Chairman, ≥1 Member, ≥1 External, ≥1 Tabulator) → forward → Dean recommends → Academic Committee approves → ECO approves → T3 becomes chairman → routine forwarded and approved → form fill-up initiated and opened → student applies (a second application is rejected) → department decision → hall approval → student eligible → admit card |
| Chairman tasks | invigilator, first and second examiners, templates (100-mark rule), internal evaluation window → course teacher can enter marks |
| Reset | data is back to the seed |

It ends with `N passed, 0 failed` and exits with code 1 on any failure, so it can run in CI.

## 3. Manual test plan (browser)

Start both servers and open http://localhost:3000. Use **Simulate as** in the top bar to change user, and **Reset data** to start over.

The dummy data contains four exams at different stages:

| Exam | Department | Stage | Good for testing |
|---|---|---|---|
| 1 – BS 3rd Year 1st Sem 2026 | Meteorology | fresh, committee not formed | the whole flow from the start |
| 2 – MS 1st Semester 2025 | Meteorology | committee approved, IE window open, scripts being evaluated, one third-examiner case | marks entry, script evaluation, tabulation |
| 3 – BS 2nd Year 2nd Sem 2026 | Oceanography | committee waiting for the Dean | Dean / Academic Committee / ECO approval |
| 4 – BS 4th Year 2nd Sem 2025 | Meteorology | result published | tabulation sheet, student result |

### A. Exam 1 from the beginning

1. **Dept. Chairman – Meteorology**
   1. Open **Academic Operations** → the operation. Add or remove a course, change a course teacher, edit attendance.
   2. Open **Exams & Committee** → exam 1 → **Form committee**.
   3. Add Dr. Kamrul Hasan as **Chairman**, Dr. Md. Rafiqul Islam as **Member**, Dr. Habibur Rahman as **External Member**, and Farhana Rahman as **Tabulator**. The warning box disappears.
   4. Click **Forward to Dean**.
2. **Dean – Dr. Selina Haque**: **Exam Committee Approval** → Review → **Recommend**. Then record the Academic Committee decision with meeting no., date and resolution, and click **Approved – send to ECO**.
3. **Exam Controller Office**: **Exam Committees** → Review → **Approve committee**.
4. **Dr. Kamrul Hasan** now appears under *Exam Committee Chairman*, and the sidebar shows **Exam Committee Chairman**. Open the exam:
   1. **Exam routine**: pick dates (two exams on the same date are rejected), then **Save & forward to ECO**.
5. **ECO**: **Exam Routines** → Review → set the venue → **Approve routine**.
6. **Chairman**: **Form fill-up initiation** → **Initiate**.
7. **ECO**: **Form Fill-up** → **Approve & set dates** with a window that includes today.
8. **Student – Tasnim Jahan**: **Fill up the form** → **Submit form**. The dashboard shows the exam roll.
9. **Dept. Chairman**: **Student Form Fill-up**. Use **Apply suggestion to all pending**, or set each student by hand.
10. **Provost Office – Rokeya Hall**: **Approve** the application.
    - Students below 75 % attendance get *Fee Due*: **ECO → Students & Fees → Record fine payment**.
11. **Student**: the **Admit card** button appears. **Hall → Admit Cards** and **ECO → Attendance / Roll Sheets** list the student too.
12. **Chairman**:
    1. **Invigilators**: the first one added is chief.
    2. **Tabulators**: at least one must remain.
    3. **Question setters & script examiners**.
    4. **Tabulation template**: the defaults add up to 100. Save each course; the status becomes *Completed*.
    5. **Internal evaluation window**: open it.
13. **Course teachers** (Dr. Md. Rafiqul Islam, …): **My Courses** → **Enter marks**. **Save draft**, then **Save & final submit**. An empty cell blocks the final submit.
14. **Chairman → Script evaluation status**: **Hand over scripts**.
    - **First and second examiners**: **Script Evaluation** → enter marks → **Finalize & return scripts**.
    - If the two marks differ by more than 20 %, the chairman sees a warning and assigns a **third examiner**, who gets only those scripts.
15. **Tabulator** (Farhana Rahman): **Tabulation Duties** → lab final and viva marks → final submit.
16. **Chairman → Tabulation sheet & result**: once the *Not ready* list is empty, click **Submit to ECO for publication**.
17. **ECO → Results** → **Publish**. The student now sees **View result** with grades and GPA.

The **Process Tracker** (`/flow/1`) shows each step turning green and names who has to act next.

### B. Shorter checks with the other exams

- **Exam 2**
  - **Dr. Nasrin Akter** is the chairman. Check **Script evaluation status**: roll 50105 (MET-501) needs a third examiner.
  - **Tabulation sheet** shows *Not ready* reasons.
  - The in-course window is open, so the course teachers of MET-501…503 can still enter marks.
  - The tabulators (Farhana Rahman, Md. Tanvir Ahmed) enter the viva marks under **Tabulation Duties**.
- **Exam 3**
  - **Dean** can **Return to department** with a reason. The **Dept. Chairman – Oceanography** sees the red "Returned" note and can fix the committee and forward it again.
  - The **ECO** can also return it at the ECO stage.
- **Exam 4**
  - **Student – Sakib Al Hasan** → **View result**.
  - **ECO → Results → Tabulation sheet** shows the official layout (instructions box, statistics, signatures). **Print** uses A4 landscape.
- **Examiner panel**
  - **ECO**:
    1. **Examiner Panel** → **+ New panel session**. Status rows for every faculty and department appear.
    2. **Approve** a faculty panel once the Dean has forwarded it.
  - **Dept. Chairman**: add internal, other-department and new external teachers (NID / passport), then **Submit to Dean**.
  - **Dean**:
    1. **Approve**, **Return** with a reason, or **Re-open** a department panel.
    2. **Forward faculty panel to ECO** (possible only when every department is approved).
    3. **Print list**.

### C. Permission checks

- Opening another role's URL shows *Not available*. For example, as a student open `/eco/results`.
- A teacher who is not the chairman gets *Not available* at `/chair/2`.
- With `DEMO_MODE=false` (restart the backend), the switcher and Reset button are hidden. Only username/password login works.

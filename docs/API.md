# API reference

Base URL: `http://127.0.0.1:8080/api`. Everything is JSON.

- **Auth**: `Authorization: Bearer <token>`. You get the token from `/auth/login` (or `/auth/switch` in demo mode).
- **Errors**: `{ "error": "message" }` with one of these codes:
  - 400: validation or business rule (the message is shown to the user)
  - 401: no or invalid token
  - 403: wrong role, or not your data
  - 404: not found
  - 409: duplicate
- **Mutations** return `{ "ok": true, "message": "…" }`. Create calls also return `id`.
- Dates are `YYYY-MM-DD`; times are `HH:MM`.
- An **ExamSummary** (used in every list) contains:
  - `id`, `title`, `department{id,code,name,faculty_id}`, `program`, `year_sem`, `session`
  - every status, plus the `ff_*` / `ie_*` dates, `ff_window_open` and `venue`
  - `chairman{id,name}`
  - the counts `routine_count`, `applied_count`, `eligible_count`
  - `steps[]{title,detail,who,state}` and `next_step`

## Public / any user

| Method | Path | Body / query | Notes |
|---|---|---|---|
| GET | `/health` | | DB ping |
| GET | `/config` | | `{demo_mode}` |
| POST | `/auth/login` | `{username, password}` | → `{token, user}` |
| GET | `/auth/users` | | demo mode: users for the switcher |
| POST | `/auth/switch` | `{user_id}` | demo mode: token for any user |
| GET | `/auth/me` | | user, role tag, teacher duty counts (drive the menu) |
| POST | `/admin/reset` | | demo mode: restore the seed data |
| GET | `/refs` | | faculties, departments, halls, teachers |
| GET | `/flow` | | ExamSummary[] (process tracker) |
| GET | `/flow/{id}` | | `{exam, log, can_view_tabsheet}` |
| GET | `/exams/{id}/tabsheet` | | official tabulation sheet (ECO, own dept, own faculty, committee members) |
| GET | `/exams/{id}/routine` | | routine document |
| GET | `/committees/{id}` | | members + trail (dept / dean / eco) |
| POST | `/committees/{id}/return` | `{note}` | Dean (while Forwarded_to_Dean) or ECO (while AC_Approved) |
| GET | `/panel-sessions/{sid}/members` | `?department_id=` or `?faculty_id=` | panel member list |
| GET | `/applications/{id}/admit-card` | | student (own), hall (own), ECO |

## Department Chairman – `/dept`

| Method | Path | Body |
|---|---|---|
| GET | `/dashboard` | |
| GET / POST | `/operations` | POST `{exam_name, exam_year, program, year_sem, session, start_date, end_date}` |
| GET | `/operations/{id}` | courses, students, department teachers |
| POST | `/operations/{id}/courses` | `{code, title, credit, course_type: Theory\|Lab\|Viva}` |
| POST | `/operations/{id}/students` | `{registration_no, name, hall_id, attendance, gender?: M\|F}` |
| PATCH / DELETE | `/courses/{id}` | PATCH `{teacher_id \| null}` |
| PATCH / DELETE | `/students/{id}` | PATCH `{attendance}` |
| GET | `/panel` · `/panel/{sid}` | |
| POST | `/panel/{sid}/members` | `{teacher_id}` |
| POST | `/panel/{sid}/external` | `{nid, name, designation, organization, mobile?, email?}` |
| POST | `/panel/{sid}/submit` | |
| DELETE | `/panel-members/{id}` | |
| GET / POST | `/exams` | POST `{operation_id}` |
| GET | `/committee/{id}` | members, candidates, problems, editable, trail |
| POST | `/committee/{id}/members` | `{teacher_id, member_type: 1..4}` |
| POST | `/committee/{id}/forward` | |
| DELETE | `/committee-members/{id}` | |
| GET | `/form-fillup` | applications per exam (with `suggested`) |
| POST | `/applications/{id}/decision` | `{status: Collegiate\|Non_Collegiate\|Dis_Collegiate}` |
| POST | `/exams/{id}/accept-all` | apply the suggestion to all pending |

## Dean – `/dean`

| Method | Path | Body |
|---|---|---|
| GET | `/dashboard` · `/panel` · `/committees` | |
| POST | `/panel-departments/{id}/approve` · `/reopen` | |
| POST | `/panel-departments/{id}/return` | `{note}` |
| POST | `/panel-faculty/{id}/forward` | |
| POST | `/committees/{id}/recommend` | |
| POST | `/committees/{id}/ac-decision` | `{meeting, date, resolution, decision: approve\|return}` |

## Exam Controller Office – `/eco`

| Method | Path | Body |
|---|---|---|
| GET | `/dashboard` · `/panel` · `/committees` · `/routines` · `/form-fillup` · `/students` · `/sheets` · `/results` | |
| POST | `/panel-sessions` | `{year, start_date, active}` |
| POST | `/panel-faculty/{id}/approve` | |
| POST | `/committees/{id}/approve` | |
| POST | `/routines/{id}` | `{rows:[{course_id, date, time, duration}], venue, decision: approve\|return}` |
| POST | `/form-fillup/{id}` | `{ff_start, ff_close}` |
| POST | `/applications/{id}/fee` | `{date, receipt}` |
| GET | `/sheets/{id}?kind=roll\|attendance` | |
| POST | `/results/{id}/publish` | |

## Teacher – `/teacher`

| Method | Path | Body |
|---|---|---|
| GET | `/dashboard` · `/courses` · `/chair` · `/scripts` · `/tabulator` · `/invigilation` | |
| GET | `/marks/{exam}/{course}?provider=Teacher\|Tabulator` | heads, students, values, locked |
| POST | `/marks/{exam}/{course}` | `{provider, entries:[{student_id, head_index, value\|null}], final}` |
| GET | `/scripts/{topsheet}` | bundle (exam rolls only) |
| POST | `/scripts/{topsheet}` | `{entries:[{student_id, value\|null}], final}` |

## Exam Committee Chairman – `/chair/{exam_id}`

These need an approved committee with you as Chairman.

| Method | Path | Body |
|---|---|---|
| GET | `` (overview) | task counts |
| GET / POST | `/routine` | POST `{rows:[{course_id, date, time, duration}], forward}` |
| POST | `/routine/change-request` | |
| POST | `/form-fillup/initiate` | |
| GET / POST | `/invigilators` | POST `{course_id, teacher_id}` |
| POST | `/invigilators/{iid}/chief` | |
| DELETE | `/invigilators/{iid}` | |
| GET / POST | `/tabulators` | POST `{teacher_id}` |
| DELETE | `/tabulators/{member_id}` | |
| GET / PUT | `/examiners` | PUT `{assignments:[{course_id, role: QS\|First\|Second\|Third, teacher_id\|null}]}` |
| GET | `/templates` | |
| PUT | `/templates/{course}` | `{heads:[{name, marks, provider: Script\|Teacher\|Tabulator\|Attendance}]}` (total 100) |
| GET / POST | `/ie` | POST `{ie_start, ie_end, action: open\|close}` |
| GET | `/scripts` | top sheets, third-examiner warnings |
| POST | `/topsheets/{tid}/handover` | |
| GET | `/tabsheet` | `{missing, ready, sheet}` |
| POST | `/submit-result` | |

## Hall – `/hall`

| Method | Path | Body |
|---|---|---|
| GET | `/applications` · `/admit-cards` | |
| POST | `/applications/{id}/decision` | `{status: Approved\|Rejected\|Pending}` |
| POST | `/exams/{id}/approve-all` | |

## Student – `/student`

| Method | Path | Body |
|---|---|---|
| GET | `/dashboard` | profile, exam, application, flags |
| GET / POST | `/apply/{exam}` | GET returns the form (courses, fee). POST submits it. |
| GET | `/result/{exam}` | published result: grades and GPA |

### Example (PowerShell)

```powershell
$t = (Invoke-RestMethod -Method Post http://127.0.0.1:8080/api/auth/login -ContentType 'application/json' -Body '{"username":"eco","password":"password"}').token
Invoke-RestMethod http://127.0.0.1:8080/api/eco/dashboard -Headers @{ Authorization = "Bearer $t" }
```

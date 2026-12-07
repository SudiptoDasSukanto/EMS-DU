# End-to-end exam flow

This is the same 15-step flow as the prototype's Process Tracker (`/flow/{id}`). The backend computes it in `services/exam_ctx.rs → flow_steps`.

| # | Step | Who acts | Screen (frontend URL) | Done when |
|---|---|---|---|---|
| 1 | Academic operation set up | Department Chairman | `/ops`, `/op/{id}` | the operation has courses and students |
| 2 | Examiner panel approved | Dept → Dean (→ ECO) | `/panel/{sid}` · `/dean/panel` · `/eco/panel` | the department panel is Approved |
| 3 | Exam created | Department Chairman | `/exams` | always (one exam per operation) |
| 4 | Exam committee formed & forwarded | Department Chairman | `/committee/{id}` | committee ≥ Forwarded_to_Dean |
| 5 | Dean recommendation | Dean | `/dean/committee/{id}` | ≥ Dean_Approved |
| 6 | Academic Committee approval | Dean office | `/dean/committee/{id}` | ≥ AC_Approved |
| 7 | ECO approves committee | ECO | `/eco/committee/{id}` | Approved: the chairman gets the chairman menu |
| 8 | Exam routine | Chairman → ECO | `/chair/{id}/routine` · `/eco/routine/{id}` | routine Approved |
| 9 | Form fill-up | Chairman → ECO → Students → Dept → Hall | `/chair/{id}/ff` · `/eco/ff` · `/s/apply/{id}` · `/ff-dept` · hall `/` · `/eco/students` | window approved and ≥1 eligible student |
| 10 | Invigilators, tabulators, examiners | Chairman | `/chair/{id}/invig` · `/tabulators` · `/examiners` | invigilators exist, a tabulator exists, and every theory course has a first and second examiner |
| 11 | Tabulation template | Chairman | `/chair/{id}/template` | every course has heads that add up to 100 |
| 12 | In-course marks submitted | Course teachers | `/chair/{id}/ie` · `/t/courses` · `/t/internal/{e}/{c}` | every course with a Teacher head has its final submission |
| 13 | Final scripts evaluated | Script examiners | `/chair/{id}/scripts` · `/t/scripts` · `/t/script/{id}` | every top sheet is Finalized and no script still needs a third examiner |
| 14 | Tabulation submitted | Tabulators → Chairman | `/t/tabulator` · `/t/tabulate/{e}/{c}` · `/chair/{id}/tabsheet` | result Tabulated |
| 15 | Result published | ECO | `/eco/results` · `/eco/result/{id}` | Published: students see `/s/result/{id}` |

## Prototype → full-stack mapping

Every hash route of the prototype has a matching page with the same path (`#/eco/ff` became `/eco/ff`). Every `ACT.*` / `FORM.*` handler of the prototype is now an API call:

| Prototype action | API |
|---|---|
| newOp, addCourse, addStudent, courseTeacher, attendance, delCourse, delStudent | `/dept/operations…`, `/dept/courses/{id}`, `/dept/students/{id}` |
| addPanel, newExternal, delPanel, submitPanel | `/dept/panel/{sid}/members`, `/external`, `/submit`, `/dept/panel-members/{id}` |
| newExam, addMember, delMember, forwardCommittee | `/dept/exams`, `/dept/committee/{id}/members`, `/forward`, `/dept/committee-members/{id}` |
| deptDecide, deptAcceptAll | `/dept/applications/{id}/decision`, `/dept/exams/{id}/accept-all` |
| deanPanel (approve / re-open), deanPanelReturn, deanForwardFaculty, viewPanel, printPanel | `/dean/panel-departments/{id}/approve\|reopen\|return`, `/dean/panel-faculty/{id}/forward`, `/panel-sessions/{sid}/members` |
| deanRecommend, acDecision, returnCommittee | `/dean/committees/{id}/recommend`, `/ac-decision`, `/committees/{id}/return` |
| newSession, ecoApproveFaculty, ecoViewFaculty | `/eco/panel-sessions`, `/eco/panel-faculty/{id}/approve` |
| ecoApproveCommittee, printCommittee | `/eco/committees/{id}/approve`, `/committees/{id}` |
| ecoRoutine, ecoOpenFF, ecoFee, sheet, publish | `/eco/routines/{id}`, `/eco/form-fillup/{id}`, `/eco/applications/{id}/fee`, `/eco/sheets/{id}`, `/eco/results/{id}/publish` |
| saveMarks (Teacher / Tabulator) | `/teacher/marks/{e}/{c}` |
| saveRoutine, changeRequest, initFF | `/chair/{id}/routine`, `/routine/change-request`, `/form-fillup/initiate` |
| addInvig, makeChief, delInvig, addTabulator, delTabulator | `/chair/{id}/invigilators…`, `/chair/{id}/tabulators…` |
| saveExaminers, saveTemplate, ieWindow, handOver, submitResult | `/chair/{id}/examiners`, `/templates/{c}`, `/ie`, `/topsheets/{t}/handover`, `/submit-result` |
| saveScripts | `/teacher/scripts/{id}` |
| hallDecide, hallAll, admitCard | `/hall/applications/{id}/decision`, `/hall/exams/{id}/approve-all`, `/applications/{id}/admit-card` |
| apply | `/student/apply/{exam}` |
| switchUser, reset | `/auth/switch`, `/admin/reset` |

Each rule the prototype checked in the browser is now checked in the backend too. Examples:
- exactly one Chairman
- heads must total 100
- routine dates must be different
- the chairman tasks unlock in the same order
- the API returns 400 with the same message the prototype showed

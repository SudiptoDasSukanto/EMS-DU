# EMS – Exam Management System (full stack)

The full-stack version of the clickable EMS UI prototype (`../ui-prototype`).
It has the same screens and the same end-to-end exam flow, but the data now lives in PostgreSQL behind a real API.

| Part | Tech | Folder |
|---|---|---|
| Backend (REST API) | Rust · Actix Web 4 · sqlx 0.8 | [`backend/`](backend) |
| Database | PostgreSQL 14+ (schema + dummy data as SQL migrations) | [`backend/migrations/`](backend/migrations) |
| Frontend | Next.js 14 (App Router) · React 18 · TypeScript | [`frontend/`](frontend) |
| Smoke test | Node 18+ script that walks the API end to end | [`scripts/smoke-test.mjs`](scripts/smoke-test.mjs) |

## Quick start (after installing Rust, PostgreSQL and Node – see [docs/SETUP.md](docs/SETUP.md))

```powershell
# 1. database
psql -U postgres -c "CREATE DATABASE ems;"

# 2. backend  (creates the tables and loads the dummy data on first start)
cd backend
copy .env.example .env        # then edit DATABASE_URL if your postgres password is not "postgres"
cargo run

# 3. frontend  (second terminal)
cd frontend
npm install
npm run dev
```

Open **http://localhost:3000**. Either sign in (every demo account uses the password `password`) or pick a user from the demo list.
Inside the app, use the **Simulate as** box in the top bar to switch roles, and **Reset data** to restore the dummy data.

## Documentation

| Doc | What is in it |
|---|---|
| [docs/SETUP.md](docs/SETUP.md) | What to install (Windows / macOS / Linux), how to create the DB, run the backend and frontend, and fix common problems |
| [docs/TESTING.md](docs/TESTING.md) | Unit tests, the API smoke test, and a click-through test plan for every role |
| [docs/DATABASE.md](docs/DATABASE.md) | Tables, status state machines, migrations, seed data, reset |
| [docs/API.md](docs/API.md) | Every endpoint with its role and request body |
| [docs/FLOW.md](docs/FLOW.md) | The end-to-end exam flow: who does what, in which order, and which screen does it |

## Project layout

```
ems-fullstack/
├── backend/                     Rust (Actix) API
│   ├── Cargo.toml
│   ├── .env.example             copy to .env
│   ├── migrations/              001 schema, 002 dummy data (applied automatically)
│   ├── scripts/gen-seed.js      regenerates 002 from the prototype's data.js
│   └── src/
│       ├── main.rs              server start-up (config → DB → migrations → routes)
│       ├── config/              .env → Config
│       ├── db/                  pool, migrations, demo reset
│       ├── models/              DB rows, request/response DTOs, ExamCtx
│       ├── schema/              all SQL statements (one file per area)
│       ├── repository/          functions that run the SQL
│       ├── services/            business rules (one file per role) + pure rules with unit tests
│       ├── handlers/            HTTP routes (one file per role)
│       ├── middleware/          login token → CurrentUser, role guards, request log
│       └── utils/               errors, JWT, dates
├── frontend/                    Next.js app
│   ├── app/login/               sign-in page
│   ├── app/(app)/…              one folder per screen (same URLs as the prototype, without "#")
│   ├── components/              shell context, UI blocks, printable documents, views per role
│   └── lib/                     API client, labels and formatting
├── scripts/smoke-test.mjs       API end-to-end test
└── docs/
```

## Roles (same as the prototype)

| Role | Demo login | Does |
|---|---|---|
| Department Chairman | `dept_demet`, `dept_ocn` | academic operations, examiner panel, creates exam + forms exam committee, collegiate decision |
| Dean | `dean_f1` | approves department panels, recommends committees, records the Academic Committee decision |
| Exam Controller Office | `eco` | panel sessions, final committee approval, routines, form fill-up window, fines, sheets, publishes results |
| Teacher / Exam Committee Chairman | `t_T1` … `t_T6`, `t_X1` | course marks, script evaluation, tabulation, invigilation; chairman tasks once the ECO approves the committee |
| Hall | `hall_h1`, `hall_h2` | hall clearance of form fill-up, admit cards |
| Student | `s_S101`, `s_S102`, `s_S201`, `s_S401` | form fill-up, admit card, result |

Password for every account: **`password`**.

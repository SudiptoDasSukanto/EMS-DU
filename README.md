# EMS – Exam Management System (full stack)

The full-stack version of the clickable EMS UI prototype (`../ui-prototype`).
It has the same screens and the same end-to-end exam flow, but the data now lives in PostgreSQL behind a real API.

| Part | Tech | Folder |
|---|---|---|
| Backend (REST API) | Rust · Actix Web 4 · sqlx 0.8 | [`backend/`](backend) |
| Database | PostgreSQL 14+ (schema + dummy data as SQL migrations) | [`backend/migrations/`](backend/migrations) |
| Frontend | Next.js 14 (App Router) · React 18 · TypeScript | [`frontend/`](frontend) |
| Smoke test | Node 18+ script that walks the API end to end | [`scripts/smoke-test.mjs`](scripts/smoke-test.mjs) |

## How to run

### 1. Install the requirements (one time)

| Tool | Version | Windows install |
|---|---|---|
| Visual Studio Build Tools | 2022, with the **Desktop development with C++** workload | https://visualstudio.microsoft.com/visual-cpp-build-tools/ |
| Rust | stable, **MSVC** toolchain | https://rustup.rs, then `rustup default stable-x86_64-pc-windows-msvc` |
| PostgreSQL | 14 or newer (16 recommended) | https://www.postgresql.org/download/windows/ |
| Node.js | 18 or newer | https://nodejs.org |

You can also install them with winget:

```powershell
winget install Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
winget install Rustlang.Rustup
winget install PostgreSQL.PostgreSQL.16
winget install OpenJS.NodeJS.LTS
```

Afterwards, open a **new** terminal and check:

```powershell
rustc --version
node --version
psql --version
```

If `psql` is not found, add `C:\Program Files\PostgreSQL\16\bin` to your PATH. macOS and Linux steps are in [docs/SETUP.md](docs/SETUP.md).

### 2. Start PostgreSQL and create the database (one time)

On Windows, PostgreSQL runs as a service (`postgresql-x64-16`) that starts automatically with the PC.

```powershell
Get-Service postgresql-x64-16                 # Status should be "Running"
Start-Service postgresql-x64-16               # only if it is stopped (admin PowerShell)
psql -U postgres -c "CREATE DATABASE ems;"    # asks for the postgres password you chose during install
```

To run PostgreSQL in Docker instead, use `docker compose up -d` in this folder. That creates the `ems` database with user `postgres` and password `postgres`.

### 3. Clone and configure

```powershell
git clone https://github.com/SudiptoDasSukanto/EMS-DU.git
cd EMS-DU
copy backend\.env.example backend\.env
```

Open `backend\.env`. If your postgres password is not `postgres`, change it in `DATABASE_URL`:

```
DATABASE_URL=postgres://postgres:YOUR_PASSWORD@localhost:5432/ems
```

### 4. Run the backend (terminal 1)

```powershell
cd backend
cargo run
```

- The first build takes a few minutes.
- On the first start, the backend creates all tables and loads the dummy data (`backend/migrations/`) by itself.
- It is ready when you see `EMS API listening on http://127.0.0.1:8080`.
- To check it, open http://127.0.0.1:8080/api/health. It should show `{"status":"ok"}`.

### 5. Run the frontend (terminal 2)

```powershell
cd frontend
npm install        # first time only
npm run dev
```

Open **http://localhost:3000**.

- **Sign in:** use a demo account (every one uses the password `password`), or click a user in the demo list.
- **Switch role:** use the **Simulate as** box in the top bar.
- **Start over:** **Reset data** restores the original dummy data.

### 6. Test (optional)

With the backend running:

```powershell
node scripts/smoke-test.mjs     # API end-to-end test, should end with "… passed, 0 failed"
cd backend
cargo test                      # unit tests for the business rules
```

The click-through test plan for every role is in [docs/TESTING.md](docs/TESTING.md).

### Next time

Only steps 4 and 5 are needed: `cargo run` in `backend` and `npm run dev` in `frontend`. PostgreSQL is already running as a service.

### Common problems

| Problem | Fix |
|---|---|
| `linker 'link.exe' not found` | Install the VS Build Tools with the C++ workload, then open a new terminal |
| `dlltool` / `as.exe` errors, or the exe crashes with `0xc0000005` | You are on the GNU toolchain: run `rustup default stable-x86_64-pc-windows-msvc`, then `cargo clean` |
| `password authentication failed` | Wrong password in `DATABASE_URL` in `backend\.env` |
| `database "ems" does not exist` | Run `psql -U postgres -c "CREATE DATABASE ems;"` |
| Login page says "Cannot reach the API" | The backend is not running on port 8080 |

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

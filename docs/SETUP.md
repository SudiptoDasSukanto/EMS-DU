# Setup – install, run, troubleshoot

You need three things: **Rust**, **PostgreSQL** and **Node.js**.

## 1. Install the tools

### Windows

1. **Visual Studio Build Tools (C++ linker, required by Rust)**
   - Download "Build Tools for Visual Studio 2022": https://visualstudio.microsoft.com/visual-cpp-build-tools/
   - In the installer, tick **Desktop development with C++**. Keep the default parts (MSVC v143 and the Windows 11 SDK), then install. It is about 6 GB.
   - Or from a terminal:
     ```powershell
     winget install Microsoft.VisualStudio.2022.BuildTools --override "--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
     ```
2. **Rust**
   - Download and run `rustup-init.exe` from https://rustup.rs. Choose the default option (1). This installs the `x86_64-pc-windows-msvc` toolchain.
   - Or `winget install Rustlang.Rustup`.
   - Open a **new** terminal and check: `rustc --version` and `cargo --version`.
   - If you previously installed the **GNU** toolchain (`stable-x86_64-pc-windows-gnu`), switch to MSVC with
     `rustup default stable-x86_64-pc-windows-msvc`. The GNU toolchain needs a full MinGW installation and is not supported here.
3. **PostgreSQL 16** (14 or newer works)
   - Download the installer from https://www.postgresql.org/download/windows/, or run `winget install PostgreSQL.PostgreSQL.16`.
   - During setup, remember the password you give the `postgres` user. Keep port **5432**. Stack Builder is not needed.
   - Add `C:\Program Files\PostgreSQL\16\bin` to your PATH so that `psql` works in a terminal.
4. **Node.js 18 or newer** (20 LTS recommended)
   - Download from https://nodejs.org, or run `winget install OpenJS.NodeJS.LTS`.
   - Check with `node --version`.

### macOS

```bash
xcode-select --install                       # C linker
curl https://sh.rustup.rs -sSf | sh          # Rust
brew install postgresql@16 node              # PostgreSQL + Node
brew services start postgresql@16
```

### Linux (Debian/Ubuntu)

```bash
sudo apt install build-essential postgresql nodejs npm
curl https://sh.rustup.rs -sSf | sh
sudo -u postgres psql -c "ALTER USER postgres PASSWORD 'postgres';"
```

### PostgreSQL with Docker (alternative to installing it)

```powershell
docker compose up -d        # from the ems-fullstack folder; starts postgres:16 with user/password postgres/postgres and database ems
```

## 2. Create the database

```powershell
psql -U postgres -c "CREATE DATABASE ems;"
```

Docker users can skip this step, because the database already exists.

You do **not** run any SQL by hand. When the backend starts, it applies the migrations:

- `backend/migrations/20260101000001_schema.sql` creates every table.
- `backend/migrations/20260101000002_seed.sql` loads the dummy data (the same data as the prototype).

If you want to load them manually instead (for example in pgAdmin), run the two files in that order and set `RUN_MIGRATIONS=false`.

## 3. Run the backend (port 8080)

```powershell
cd backend
copy .env.example .env      # macOS/Linux: cp .env.example .env
cargo run                   # first build takes a few minutes
```

Edit `.env` if needed:

| Variable | Default | Meaning |
|---|---|---|
| `DATABASE_URL` | `postgres://postgres:postgres@localhost:5432/ems` | change the password part to your postgres password |
| `HOST` / `PORT` | `127.0.0.1` / `8080` | where the API listens |
| `JWT_SECRET` | `change-me…` | secret for login tokens. Use a long random string. |
| `JWT_TTL_HOURS` | `12` | how long a login lasts |
| `DEMO_MODE` | `true` | enables the "Simulate as" switcher, the demo user list on the login page, and **Reset data**. Set it to `false` in production. |
| `CORS_ORIGIN` | `http://localhost:3000` | only needed if the browser calls the API directly (the Next.js proxy does not need it) |
| `RUN_MIGRATIONS` | `true` | apply `migrations/` on start-up |
| `RUST_LOG` | `info,sqlx=warn` | log level |

You should see `EMS API listening on http://127.0.0.1:8080`. Check it in a browser at http://127.0.0.1:8080/api/health, which should return `{"status":"ok"}`.

For a production build, run `cargo build --release` and then start `target/release/ems-backend`.

## 4. Run the frontend (port 3000)

```powershell
cd frontend
npm install
npm run dev
```

Open http://localhost:3000.

The frontend proxies every `/api/*` call to the backend, so both share one origin. If the API is not on `127.0.0.1:8080`, create `frontend/.env.local` with `BACKEND_URL=http://host:port`.

For a production build: `npm run build`, then `npm start`.

## 5. Troubleshooting

| Problem | Fix |
|---|---|
| `linker 'link.exe' not found` | Install the VS Build Tools with **Desktop development with C++** (step 1). Open a new terminal afterwards. |
| `error: error calling dlltool` / `as.exe not found` / built exe crashes with `0xc0000005` | You are on the GNU Rust toolchain. Run `rustup default stable-x86_64-pc-windows-msvc`, then `cargo clean`, then `cargo run`. |
| `password authentication failed for user "postgres"` | Fix the password in `DATABASE_URL` in `backend/.env`. |
| `database "ems" does not exist` | Run `psql -U postgres -c "CREATE DATABASE ems;"`. |
| `function gen_salt(...) does not exist` | The seed uses the `pgcrypto` extension, which ships with PostgreSQL. The schema migration creates it. If your DB user cannot create extensions, run `CREATE EXTENSION pgcrypto;` once as a superuser. |
| `migration … was previously applied but has been modified` | You changed a migration file after it ran. Drop and recreate the database, or restore the file. |
| Login page says "Cannot reach the API" | The backend is not running, or `BACKEND_URL` is wrong. |
| Port 8080 or 3000 already in use | Change `PORT` in `backend/.env`. For the frontend, run `npx next dev -p 3001`. |

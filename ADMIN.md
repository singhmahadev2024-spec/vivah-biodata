# Admin panel & usage statistics

`biodata-server` is a small Rust server with an event collector and a password-protected admin panel at `/admin`.

## Run
```
ADMIN_PASSWORD='a-long-secret' cargo run --release -p biodata-server        # http://localhost:8080/admin
docker build -f Dockerfile.server -t vivah-admin . && docker run -p 8080:8080 -e ADMIN_PASSWORD=... -v vivah:/data vivah-admin
```
| Variable | Default | Meaning |
|---|---|---|
| `ADMIN_PASSWORD` | required, ≥10 chars | admin login |
| `PORT` | 8080 | listen port |
| `DATABASE_PATH` | vivah-admin.db | SQLite file (use a persistent disk) |
| `RETENTION_DAYS` | 7 | everything older is deleted automatically (checked every 10 min) |
| `COOKIE_SECURE` | on | set `0` only for plain-http local testing |
| `MAX_EVENTS` | 500000 | hard cap |

Serve it over HTTPS in production.

## Admin panel
Overview (totals, top templates/exports/languages/platforms, daily chart), live events with filter and CSV export, sessions (view / delete one), and data tools (delete older than N hours, delete everything).

## Connecting the apps
Build with the server URL: `VIVAH_ANALYTICS_URL=https://your-server cargo build ...` (CI reads the repository variable `VIVAH_ANALYTICS_URL`). Without it, tracking code is inert.

## Privacy
Only activity events are stored (template chosen, language, export kind, undo, …) under a random anonymous id. **Biodata content is never sent.** Users are asked first (opt-in banner) and can switch it off in the editor; declining deletes the id.

## Live visitors & earnings
- **Live visitors** = opted-in app instances seen in the last 5 minutes (apps ping once a minute while open and visible; the ping is not stored as an event). Shown as a counter in the header and on the Overview.
- **Earnings** tab: record income manually (amount in ₹, source, note); totals for today / 7 days / 30 days / all time, by source and per day, CSV export. Earnings are business records and are **not** deleted by the 7-day cleanup or by "Delete ALL data". The app does not collect payments itself – automatic revenue (ads, UPI/Razorpay payments) would need an integration with that provider.

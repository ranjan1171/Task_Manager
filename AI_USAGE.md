# AI Usage Disclosure

AI assistance was used to scaffold the project structure, refactor the Axum/SQLx backend into modules, add SQLx migrations and integration tests, modularize the React + TypeScript frontend components, and draft setup documentation.

Manual review and updates applied:

- Added `backend/migrations/20261201000001_init.sql` and enabled per-connection SQLite `foreign_keys = ON`.
- Modularized `backend/src/` into `config.rs`, `error.rs`, `models.rs`, `auth.rs`, `db.rs`, `handlers.rs`, `lib.rs`, and `main.rs`.
- Added `created_at`/`updated_at` fields to `Task`, transactional assignment + multi-assignee cache invalidation in `POST /tasks/assign`, `GET /tasks`, `PATCH /tasks/:id`, and `FRONTEND_ORIGIN` CORS wiring.
- Added unit and integration tests in `backend/src/auth.rs` and `backend/tests/integration_test.rs`.
- Added `frontend/src/vite-env.d.ts`, `frontend/src/types.ts`, typed `api.ts`, separated components under `frontend/src/components/`, backend-driven user role state, clean logout reset, and distinct error/loading/success banners.

Manual validation required once Rust is installed locally:

- Run `cargo fmt`, `cargo clippy`, and `cargo test` in `backend/`.
- Run both `backend/` and `frontend/` locally and execute every validation step in `README.md`.
- Paste the actual `GET /tasks/view-my-tasks` response into `README.md`.
- Add 2–3 screenshots from the actual running application.

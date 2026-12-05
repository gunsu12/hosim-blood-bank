# HOSIM Blood Bank

A blood bank project to test the brand new [Laravel for Rust](https://laravel.com/rust/docs) framework.

> [!WARNING]
> This project is **not intended for production use**. It is an experimental project built for testing and exploring Laravel for Rust, which is still in beta.

## Tech Stack

- **Backend**: Rust (`laravel-rust`), PostgreSQL, Redis
- **Frontend**: Inertia v3, Vue 3, TypeScript, Tailwind CSS, Vite

## Getting Started

1. Copy `.env.example` to `.env` and configure your database connection.
2. Install frontend dependencies:
   ```bash
   npm install
   ```
3. Run database migrations:
   ```bash
   cargo run -- migrate
   ```
4. Start the development servers (backend, queue worker, and Vite):
   ```bash
   npm run dev
   ```

## Useful Commands

- **Run tests**: `cargo test`
- **Lint & format Rust**: `cargo clippy --all-targets` / `cargo fmt`
- **Typecheck frontend**: `npm run types:check`
- **Lint & format frontend**: `npm run check` / `npm run check:fix`
- **Build frontend assets**: `npm run build`

## License

Open-sourced under the [MIT license](LICENSE.md).

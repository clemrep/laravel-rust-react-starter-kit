# Laravel for Rust React Starter Kit

A port of Laravel's [React starter kit](https://github.com/laravel/react-starter-kit) to [Laravel for Rust](https://laravel.com/rust/docs).

It gives a new application everything the PHP starter kit gives it: login, registration, password reset, email verification, password confirmation, two-factor authentication, and profile, security and appearance settings. The frontend is the same React 19, TypeScript, Tailwind 4 and [shadcn/ui](https://ui.shadcn.com) code, served through Inertia 3. The backend is plain Laravel for Rust handlers, so every line of authentication code lives in your application and is yours to change.

## Creating an application

You need Rust, Node.js and PostgreSQL. Create your application from this template, then install it:

```shell
git clone https://github.com/clemrep/laravel-rust-react-starter-kit my-app
cd my-app

laravel key:generate
npm install
laravel migrate
npm run dev
```

`laravel key:generate` creates `.env` from `.env.example` and writes a fresh `APP_KEY`. Set `DATABASE_URL` in `.env` before running `laravel migrate`. If the `laravel` CLI isn't installed, use `cargo run -- <command>` instead, such as `cargo run -- migrate`.

`npm run dev` starts the Rust server, a queue worker and Vite together. Your application is then at [http://localhost:8000](http://localhost:8000). The queue worker matters: verification and password reset emails are queued. With the default `MAIL_MAILER=log`, they are written to the server's output, so you can click their links while developing.

## What's included

| Feature | Routes | Handlers |
| --- | --- | --- |
| Login, "remember me", logout | `/login`, `/logout` | `src/http/handlers/auth/session.rs` |
| Registration | `/register` | `src/http/handlers/auth/registration.rs` |
| Password reset | `/forgot-password`, `/reset-password/{token}` | `src/http/handlers/auth/password_reset_link.rs`, `new_password.rs` |
| Email verification | `/email/verify`, `/email/verify/{id}/{hash}`, `/email/verification-notification` | `src/http/handlers/auth/email_verification.rs`, `verified_email.rs` |
| Password confirmation | `/user/confirm-password` | `src/http/handlers/auth/confirmed_password.rs`, `src/http/middleware/password_confirmation.rs` |
| Two-factor login challenge | `/two-factor-challenge` | `src/http/handlers/auth/two_factor_challenge.rs` |
| Two-factor management (enable, confirm, QR code, recovery codes, disable) | `/user/two-factor-*`, `/user/confirmed-two-factor-authentication` | `src/http/handlers/two_factor/` |
| Profile settings and account deletion | `/settings/profile` | `src/http/handlers/settings/profile.rs` |
| Security settings (password, two-factor) | `/settings/security`, `/settings/password` | `src/http/handlers/settings/security.rs`, `password.rs` |
| Appearance (light, dark, system) | `/settings/appearance` | `src/http/handlers/settings/appearance.rs`, `src/http/middleware/mod.rs` |

The routes match the paths Laravel Fortify registers in the PHP starter kit, and are all declared in `src/routes/web.rs`.

Two-factor authentication uses time-based codes (TOTP) that any authenticator app understands. The secret and the recovery codes are encrypted in the `users` table, each authenticator code is accepted only once, and each recovery code is replaced as soon as it is used. Enabling, viewing and disabling two-factor authentication requires the user to have confirmed their password in the last three hours, as in the PHP starter kit.

## Customizing the frontend

The frontend lives in `resources/js` and is organized exactly as in the PHP starter kit:

```
resources/js/
├── components/    # Reusable React components (shadcn/ui components in components/ui)
├── hooks/         # React hooks
├── layouts/       # Application layouts
├── lib/           # Utility functions and configuration
├── pages/         # Page components
├── routes/        # The server routes the pages link and submit to
└── types/         # TypeScript definitions
```

To add a shadcn/ui component, run `npx shadcn@latest add switch`. It lands in `resources/js/components/ui`.

The application layout comes as a sidebar (the default) or a header layout, and the authentication pages as a "simple", "card" or "split" layout. Switch them in `resources/js/layouts/app-layout.tsx` and `resources/js/layouts/auth-layout.tsx`, as the [PHP starter kit documentation](https://laravel.com/php/docs/starter-kits#react) describes.

### Routes in the frontend

The PHP starter kit generates `resources/js/routes` from your PHP routes with Wayfinder. Laravel for Rust has no Wayfinder yet, so this starter kit declares those modules by hand, with the same API:

```tsx
import { Form, Link } from '@inertiajs/react';
import { dashboard } from '@/routes';
import { update } from '@/routes/profile';

<Link href={dashboard()}>Dashboard</Link>
<Form {...update.form()}>...</Form>
```

When you add or change a route in `src/routes/web.rs` that a page uses, declare it in `resources/js/routes` too, using `route` from `resources/js/lib/routes.ts`.

## Testing

```shell
cargo test
cargo clippy --all-targets
npm run types:check
npm run check
```

The feature tests in `tests/` cover every page and form listed above. They need PostgreSQL, as the [testing guide](https://laravel.com/rust/docs/testing) explains.

## Differences from the PHP starter kit

- **Passkeys** are not included yet. The PHP starter kit's passkey screens rely on Fortify's WebAuthn endpoints, which have no Laravel for Rust equivalent.
- **Teams** and the **WorkOS** variant are not available.
- **Feature selection**: the PHP starter kit's installer can remove registration, email verification or two-factor authentication. Here, remove the routes, handlers, pages and tests you don't want by hand.
- **Wayfinder** is replaced by the hand-written route modules described above.

## Credits

The frontend, page designs and feature set come from Laravel's [React starter kit](https://github.com/laravel/react-starter-kit). The application skeleton comes from [Laravel for Rust](https://laravel.com/rust/docs). Both are open-source software licensed under the [MIT license](LICENSE.md), and so is this starter kit.

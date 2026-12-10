<p align="center"><a href="https://laravel.com" target="_blank"><img src="https://raw.githubusercontent.com/laravel/art/master/logo-lockup/5%20SVG/2%20CMYK/1%20Full%20Color/laravel-logolockup-cmyk-red.svg" width="400" alt="Laravel Logo"></a></p>

## About Laravel

Laravel for Rust is a full-stack web framework built for ambitious applications. We believe building software should be a productive, rewarding experience from day one. Laravel gives you everything you need out of the box by handling the foundational pieces of modern web development, such as:

- [Simple, fast routing engine](https://laravel.com/rust/docs/routing).
- Modern frontends in React or Vue with [Inertia](https://laravel.com/rust/docs/inertia).
- Expressive [request validation](https://laravel.com/rust/docs/validation).
- Multiple back-ends for [session](https://laravel.com/rust/docs/session) and [cache](https://laravel.com/rust/docs/cache) storage.
- Expressive, intuitive [database ORM](https://laravel.com/rust/docs/models).
- Database agnostic [schema migrations](https://laravel.com/rust/docs/migrations).
- [Robust background job processing](https://laravel.com/rust/docs/queues).
- [Concurrent task management](https://laravel.com/rust/docs/tasks).
- [Durable, fault-tolerant workflows](https://laravel.com/rust/docs/workflows).
- [Real-time event broadcasting](https://laravel.com/rust/docs/broadcasting).

Laravel is accessible, powerful, and provides tools required for large, robust applications.

## Learning Laravel

Laravel for Rust has extensive and thorough [documentation](https://laravel.com/rust/docs), making it a breeze to get started with the framework. If you're new to Laravel for Rust, start with the [installation guide](https://laravel.com/rust/docs/installation).

## Deployment

This application is deployed on [Vercel](https://vercel.com) using the container
runtime. The root [`Dockerfile`](Dockerfile) is a multi-stage build: it builds the
frontend assets with Node, compiles the release binary with Rust, and ships a
slim runtime image that runs migrations and then serves the application.

- **Production URL:** https://coredump-theta.vercel.app
- **GitHub:** https://github.com/vernonthedev/coredump (every push to `main` deploys)

The application reads `PORT` (Vercel sets it to `8080` in project settings) and
binds to `0.0.0.0`. Pending migrations run on container start
(`coredump migrate --force`), so a freshly provisioned database is ready before
the first request. Production environment variables live in the Vercel project
settings: `APP_ENV=production`, `APP_DEBUG=false`, `APP_KEY`, `APP_URL`,
`PORT`, `SESSION_DRIVER`/`CACHE_STORE`/`QUEUE_CONNECTION` (`database`), and
`DATABASE_URL` (a Neon Postgres database provisioned from the Vercel
marketplace). To deploy manually from a linked checkout, run `vercel deploy`.

## Code of Conduct

In order to ensure that the Laravel community is welcoming to all, please review and abide by the [Code of Conduct](https://laravel.com/docs/contributions#code-of-conduct).

## Security Vulnerabilities

Please review [our security policy](https://github.com/laravel/rust/security/policy) on how to report security vulnerabilities.

## License

Laravel for Rust is open-sourced software licensed under the [MIT license](https://opensource.org/licenses/MIT).

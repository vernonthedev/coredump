use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::http::middleware::{HandleInertiaRequests, example_middleware};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        .with_middleware(|middleware, config| {
            middleware
                .trust_proxies(["*"])
                .trust_hosts(trusted_hosts(&config.app.url))
                .web(|web| {
                    web.append(inertia::middleware(HandleInertiaRequests))
                        .append(example_middleware);
                });
        })
}

pub fn create() -> Application {
    configure().create()
}

fn trusted_hosts(app_url: &str) -> Vec<String> {
    let mut hosts = vec!["*.vercel.app".to_owned()];

    let authority = app_url.split_once("://").map_or(app_url, |(_, rest)| rest);
    let authority = authority.split(['/', '?', '#']).next().unwrap_or_default();
    let host = authority.split(':').next().unwrap_or_default();
    if !host.is_empty() {
        hosts.push(host.to_owned());
        hosts.push(format!("*.{host}"));
    }

    hosts
}

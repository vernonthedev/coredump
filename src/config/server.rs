use std::num::NonZeroU16;

use laravel::config::server::Server;
use laravel::config::{self, Env};

#[config::section]
fn server(env: &Env) -> Server {
    let mut server = Server::from_env(env);

    if env.get::<String>("SERVER_HOST").is_none()
        && (env.get::<String>("VERCEL").is_some() || env.get::<String>("PORT").is_some())
    {
        server.host = "0.0.0.0".to_owned();
    }

    if env.get::<String>("SERVER_PORT").is_none()
        && let Some(port) = env
            .get::<String>("PORT")
            .and_then(|value| value.parse::<NonZeroU16>().ok())
    {
        server.port = port.get();
    }

    server
}

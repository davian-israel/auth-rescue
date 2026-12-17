mod domain;
mod web;

use domain::booking::BookingChannels;

#[tokio::main]
async fn main() {
    let port = std::env::var("PORT").unwrap_or_else(|_| "8080".into());
    let channels = BookingChannels::from_env();
    println!(
        "Auth Rescue on :{port} (payment link {}, calendly {})",
        if channels.payment.url.is_some() { "set" } else { "not set" },
        if channels.scheduling.url.is_some() { "set" } else { "not set" },
    );
    let listener = tokio::net::TcpListener::bind(format!("0.0.0.0:{port}"))
        .await
        .expect("bind port");
    axum::serve(listener, web::router(channels)).await.expect("server");
}

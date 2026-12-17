//! Booking channels. Payment and scheduling happen on external services;
//! this context only knows whether each channel is configured and where it is.

use std::env;

#[derive(Clone, Debug)]
pub struct Channel {
    pub url: Option<String>,
}

impl Channel {
    fn from_env(key: &str) -> Self {
        let url = env::var(key)
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| v.starts_with("https://"));
        Channel { url }
    }
}

#[derive(Clone, Debug)]
pub struct BookingChannels {
    /// Stripe Payment Link, e.g. https://buy.stripe.com/...
    pub payment: Channel,
    /// Calendly event link, e.g. https://calendly.com/you/auth-fix
    pub scheduling: Channel,
}

impl BookingChannels {
    pub fn from_env() -> Self {
        BookingChannels {
            payment: Channel::from_env("STRIPE_PAYMENT_LINK"),
            scheduling: Channel::from_env("CALENDLY_URL"),
        }
    }
}

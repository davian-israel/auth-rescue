//! HTTP layer: routes and HTMX views. All content comes from the domain.

use axum::{Router, extract::{Path, State}, routing::get};
use maud::{DOCTYPE, Markup, PreEscaped, html};

use crate::domain::{
    booking::BookingChannels,
    offer::{ENGINEER, FIX_SESSION},
    ontology::{PROBLEMS, slide_index},
};

const HTMX_JS: &str = include_str!("../../static/htmx.min.js");
const CSS: &str = include_str!("style.css");

pub fn router(channels: BookingChannels) -> Router {
    Router::new()
        .route("/", get(home))
        .route("/slides/{i}", get(slide))
        .route("/book", get(book))
        .route("/htmx.min.js", get(htmx_js))
        .route("/health", get(|| async { "ok" }))
        .with_state(channels)
}

async fn home() -> Markup {
    let o = &FIX_SESSION;
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                title { "Auth Rescue: your app's login, fixed in one call" }
                meta name="description" content="Fixed-price live fix for broken login, sign-up and permissions in apps built with Lovable, Bolt, Cursor, Replit, Supabase and Clerk.";
                script src="/htmx.min.js" defer {}
                style { (PreEscaped(CSS)) }
            }
            body {
                header.hero {
                    p.eyebrow { "For apps built with Lovable, Bolt, Cursor, Replit & Supabase" }
                    h1 { "Your app's login is broken. " span.accent { "Let's fix it in one call." } }
                    p.lede {
                        "A " (o.duration_minutes) "-minute live screen-share with a senior auth engineer. "
                        "Fixed price: $" (o.price_usd) ". " (o.guarantee)
                    }
                    a.btn.primary href="#book" { "Book your fix: $" (o.price_usd) }
                }

                section.problems aria-label="Problems I fix" {
                    h2 { "Sound familiar?" }
                    (carousel(0))
                }

                section.offer {
                    h2 { "What you get" }
                    ul.ticks { @for d in o.deliverables { li { (d) } } }
                    p.guarantee { strong { "No fix, no fee. " } (o.guarantee) }
                }

                section.about {
                    h2 { "Who's fixing it" }
                    p.name { strong { (ENGINEER.name) } " · " (ENGINEER.title) }
                    ul.ticks { @for c in ENGINEER.credentials { li { (c) } } }
                }

                section #book .book {
                    h2 { "Book your fix" }
                    p { "Two quick steps: pay, then pick a time that suits you." }
                    div #book-panel {
                        button.btn.primary hx-get="/book" hx-target="#book-panel" hx-swap="innerHTML" {
                            "Start booking: $" (o.price_usd)
                        }
                    }
                }

                footer { p { "© 2026 " (ENGINEER.name) " · Auth Rescue" } }
            }
        }
    }
}

async fn htmx_js() -> impl axum::response::IntoResponse {
    (
        [
            (axum::http::header::CONTENT_TYPE, "application/javascript"),
            (axum::http::header::CACHE_CONTROL, "public, max-age=86400"),
        ],
        HTMX_JS,
    )
}

async fn slide(Path(i): Path<i64>) -> Markup {
    carousel(slide_index(i))
}

/// The whole carousel is one HTMX fragment: it swaps itself for the next
/// slide every few seconds (paused while hovered) and on button presses.
fn carousel(i: usize) -> Markup {
    let p = &PROBLEMS[i];
    let next = slide_index(i as i64 + 1);
    let prev = slide_index(i as i64 - 1);
    html! {
        div #carousel .carousel
            hx-get={ "/slides/" (next) }
            hx-trigger="every 7s [!this.matches(':hover')]"
            hx-swap="outerHTML"
            aria-live="polite" {
            article.slide {
                p.tag { (p.class.label()) }
                h3 { (p.title) }
                p.symptom { (p.symptom) }
                p.fix { strong { "The fix: " } (p.fix) }
                p.platforms { @for pl in p.platforms { span.chip { (pl.label()) } } }
            }
            div.controls {
                button.nav hx-get={ "/slides/" (prev) } hx-target="#carousel" hx-swap="outerHTML" aria-label="Previous" { "‹" }
                div.dots {
                    @for (j, _) in PROBLEMS.iter().enumerate() {
                        button.dot.active[j == i]
                            hx-get={ "/slides/" (j) } hx-target="#carousel" hx-swap="outerHTML"
                            aria-label={ "Show problem " (j + 1) } {}
                    }
                }
                button.nav hx-get={ "/slides/" (next) } hx-target="#carousel" hx-swap="outerHTML" aria-label="Next" { "›" }
            }
        }
    }
}

async fn book(State(ch): State<BookingChannels>) -> Markup {
    let o = &FIX_SESSION;
    html! {
        ol.steps {
            li {
                h3 { "1. Pay $" (o.price_usd) }
                p { (o.name) ", secure checkout with Stripe. " (o.guarantee) }
                @match &ch.payment.url {
                    Some(url) => a.btn.primary href=(url) target="_blank" rel="noopener" { "Pay with Stripe" },
                    None => p.pending { "Online payment is opening soon." },
                }
            }
            li {
                h3 { "2. Pick your time" }
                p { "Choose a 60-minute slot. Have your app and code open, ready to share your screen." }
                @match &ch.scheduling.url {
                    Some(url) => a.btn.secondary href=(url) target="_blank" rel="noopener" { "Book on Calendly" },
                    None => p.pending { "Online booking is opening soon." },
                }
            }
        }
    }
}

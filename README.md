# Auth Rescue

Landing page for a fixed-price ($99, 60-minute) live fix for broken login, sign-up and
permissions in apps built with Lovable, Bolt, Cursor, Replit, Supabase and Clerk.

Rust (Axum + Maud) with HTMX, which the app serves itself. No database.

## Domain
- `domain/offer.rs`: the Offer (Fix Session) and the Engineer.
- `domain/ontology.rs`: problem ontology (ProblemClass, Platform, Problem). The carousel walks it.
- `domain/booking.rs`: booking channels (Stripe Payment Link, Calendly), read from env.

## Settings (Railway variables)
| Variable | Example |
| --- | --- |
| `STRIPE_PAYMENT_LINK` | `https://buy.stripe.com/...` |
| `CALENDLY_URL` | `https://calendly.com/you/auth-fix` |

Until a variable is set, the page shows "opening soon" for that step.
Tip: in Stripe, set the Payment Link's after-payment redirect to your Calendly link, so
buyers go straight to booking.

## Run
    cargo run            # http://localhost:8080

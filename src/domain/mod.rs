//! Domain model for the Auth Rescue offer.
//!
//! The ubiquitous language: an **Offer** is a fixed-price **Fix Session**
//! that resolves one **Problem** from the **problem ontology**. A **Booking**
//! needs a payment step and a scheduling step, each reached through an
//! external **Channel** (Stripe Payment Link, Calendly).

pub mod booking;
pub mod offer;
pub mod ontology;

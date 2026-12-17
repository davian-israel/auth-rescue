//! Problem ontology: the auth problems the Fix Session resolves.
//!
//! Each `Problem` is an instance of exactly one `ProblemClass`, is observed
//! through a `symptom`, and occurs on one or more `Platform`s. The carousel
//! on the landing page is a walk through these instances.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ProblemClass {
    Authentication,
    Authorisation,
    Session,
    Billing,
}

impl ProblemClass {
    pub fn label(self) -> &'static str {
        match self {
            ProblemClass::Authentication => "Authentication",
            ProblemClass::Authorisation => "Authorisation",
            ProblemClass::Session => "Sessions",
            ProblemClass::Billing => "Billing & access",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Platform {
    Lovable,
    Bolt,
    Cursor,
    Replit,
    Supabase,
    Clerk,
    NextJs,
    Stripe,
}

impl Platform {
    pub fn label(self) -> &'static str {
        match self {
            Platform::Lovable => "Lovable",
            Platform::Bolt => "Bolt",
            Platform::Cursor => "Cursor",
            Platform::Replit => "Replit",
            Platform::Supabase => "Supabase",
            Platform::Clerk => "Clerk",
            Platform::NextJs => "Next.js",
            Platform::Stripe => "Stripe",
        }
    }
}

pub struct Problem {
    pub class: ProblemClass,
    pub title: &'static str,
    pub symptom: &'static str,
    pub fix: &'static str,
    pub platforms: &'static [Platform],
}

pub const PROBLEMS: &[Problem] = &[
    Problem {
        class: ProblemClass::Authentication,
        title: "Login works locally, breaks when deployed",
        symptom: "\"Invalid redirect URL\" or users land back on the login page after Google or GitHub sign-in.",
        fix: "Callback and site URLs set correctly for every environment, OAuth provider settings matched.",
        platforms: &[Platform::Supabase, Platform::Clerk, Platform::Lovable, Platform::Bolt],
    },
    Problem {
        class: ProblemClass::Authorisation,
        title: "Users can see each other's data",
        symptom: "A new account opens the app and sees someone else's records.",
        fix: "Row-level security policies written and tested so each user sees only their own rows.",
        platforms: &[Platform::Supabase, Platform::Lovable, Platform::Cursor],
    },
    Problem {
        class: ProblemClass::Session,
        title: "Logged out on every refresh",
        symptom: "Sign-in succeeds, then a page reload or new tab shows the user as logged out.",
        fix: "Session and cookie handling fixed on the server and client, including middleware.",
        platforms: &[Platform::NextJs, Platform::Supabase, Platform::Clerk],
    },
    Problem {
        class: ProblemClass::Authentication,
        title: "The AI keeps making it worse",
        symptom: "Every prompt to fix auth adds another layer of code and a new error.",
        fix: "The tangle removed and replaced with one clear, working sign-in flow.",
        platforms: &[Platform::Lovable, Platform::Bolt, Platform::Cursor, Platform::Replit],
    },
    Problem {
        class: ProblemClass::Billing,
        title: "Paid users still locked out",
        symptom: "Customers pay, but their account never moves to the paid plan.",
        fix: "Stripe webhook verified and wired to update the user's plan and access.",
        platforms: &[Platform::Stripe, Platform::Supabase, Platform::NextJs],
    },
];

/// Wraps any index (including negatives from "previous") onto the slide list.
pub fn slide_index(i: i64) -> usize {
    let n = PROBLEMS.len() as i64;
    (((i % n) + n) % n) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_wraps_both_ways() {
        let n = PROBLEMS.len() as i64;
        assert_eq!(slide_index(0), 0);
        assert_eq!(slide_index(n), 0);
        assert_eq!(slide_index(-1), (n - 1) as usize);
    }
}

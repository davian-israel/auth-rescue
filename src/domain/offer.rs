/// The single product being sold: a fixed-price, live fix session.
pub struct Offer {
    pub name: &'static str,
    pub price_usd: u32,
    pub duration_minutes: u32,
    pub guarantee: &'static str,
    pub deliverables: &'static [&'static str],
}

pub const FIX_SESSION: Offer = Offer {
    name: "Auth Fix Session",
    price_usd: 99,
    duration_minutes: 60,
    guarantee: "If I can't fix it, you get a full refund.",
    deliverables: &[
        "60-minute live screen-share with a senior auth engineer",
        "Your sign-in, sign-up or permissions issue fixed in your own code",
        "A short written note afterwards: what broke and how to keep it fixed",
    ],
};

/// The engineer delivering the session. Facts only, taken from the CV.
pub struct Engineer {
    pub name: &'static str,
    pub title: &'static str,
    pub credentials: &'static [&'static str],
}

pub const ENGINEER: Engineer = Engineer {
    name: "Davian Robinson",
    title: "Senior Software Engineer & Architect",
    credentials: &[
        "15+ years building cloud platforms in fintech and healthtech",
        "Built SSO with MFA on AWS Cognito, then migrated to Auth0 with no downtime",
        "Role-based access control across APIs and front ends",
        "Node.js, NestJS, TypeScript, React, Python, Go, C#, .NET Core, Rust, Elixir",
    ],
};

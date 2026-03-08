//! A program to store metadata information for programs.

pub mod entrypoint;
pub mod error;
pub mod instruction;
pub mod processor;
pub mod state;

pinocchio_pubkey::declare_id!("ProgM6JCCvbYkfKqJYHePx4xxSUSqJp7rh8Lyv7nk7S");

trezoa_security_txt::security_txt! {
    // Required fields
    name: "TPL Program Metadata",
    trezoa_url: "https://github.com/trezoa-program/program-metadata",
    contacts: "link:https://github.com/trezoa-program/program-metadata/security/advisories/new,email:security@trezoa.xyz,link:https://trezoa.com/discord",
    policy: "https://github.com/trezoa-program/program-metadata/blob/master/SECURITY.md",

    // Optional Fields
    preferred_languages: "en",
    source_code: "https://github.com/trezoa-program/program-metadata/tree/master/program"
}

//!
//! Test cases taken from the `validator` crate (v0.16.0, `src/validation/email.rs`), which in
//! turn took many of them from Django. See GitHub issue #16.
//!
//! Where `validator` and this crate agree an address is invalid, the tests here also assert the
//! specific `Error` variant returned. Where the two crates disagree, the current behavior of
//! this crate is pinned in the `differs_from_validator_*` tests along with the reason.
//!

use email_address::{EmailAddress, Error, Options};

fn assert_valid(cases: &[&str]) {
    for address in cases {
        assert!(
            EmailAddress::parse_with_options(address, Options::default()).is_ok(),
            "expected valid: {:?}",
            address
        );
    }
}

fn assert_invalid(cases: &[(&str, Error)]) {
    for (address, error) in cases {
        assert_eq!(
            EmailAddress::parse_with_options(address, Options::default()),
            Err(error.clone()),
            "expected {:?} for: {:?}",
            error,
            address
        );
    }
}

// ------------------------------------------------------------------------------------------------
// Cases where `validator` and this crate agree
// ------------------------------------------------------------------------------------------------

#[test]
fn validator_valid_addresses() {
    let label_63 = "a".repeat(63);
    assert_valid(&[
        "email@here.com",
        "weirder-email@here.and.there.com",
        "!def!xyz%abc@example.com",
        "email@[127.0.0.1]",
        "email@[2001:dB8::1]",
        "email@[2001:dB8:0:0:0:0:0:1]",
        "email@[::fffF:127.0.0.1]",
        "example@valid-----hyphens.com",
        "example@valid-with-hyphens.com",
        "test@domain.with.idn.tld.उदाहरण.परीक्षा",
        // Max length for domain name labels is 63 characters per RFC 1034.
        &format!("a@atm.{label_63}"),
        &format!("a@{label_63}.atm"),
        &format!("a@{label_63}.bbbbbbbbbb.atm"),
        "abc@bar",
        "email@127.0.0.1",
    ]);
}

#[test]
fn validator_invalid_addresses() {
    assert_invalid(&[
        ("", Error::MissingSeparator),
        ("abc", Error::MissingSeparator),
        ("abc@", Error::DomainEmpty),
        ("a @x.cz", Error::InvalidCharacter),
        ("abc@.com", Error::SubDomainEmpty),
        ("something@@somewhere.com", Error::InvalidCharacter),
        ("example@invalid-.com", Error::InvalidCharacter),
        ("example@-invalid.com", Error::InvalidCharacter),
        ("example@invalid.com-", Error::InvalidCharacter),
        ("example@inv-.alid-.com", Error::InvalidCharacter),
        ("example@inv-.-alid.com", Error::InvalidCharacter),
        (
            "test@example.com\n\n<script src=\"x.js\">",
            Error::InvalidCharacter,
        ),
        ("trailingdot@shouldfail.com.", Error::SubDomainEmpty),
    ]);
}

#[test]
fn validator_invalid_newlines() {
    // Trailing or embedded newlines in the local part or domain are not allowed.
    assert_invalid(&[
        ("a@b.com\n", Error::InvalidCharacter),
        ("a\n@b.com", Error::InvalidCharacter),
        ("\"test@test\"\n@example.com", Error::InvalidCharacter),
        ("a@[127.0.0.1]\n", Error::InvalidCharacter),
    ]);
}

#[test]
fn validator_invalid_lengths() {
    // 64 characters is one more than the RFC 1034 label limit.
    let label_64 = format!("a@atm.{}", "a".repeat(64));
    // RFC 5321 §4.5.3.1.1: local part is at most 64 octets.
    let local_65 = format!("{}@mail.com", "a".repeat(65));
    // 256 character domain part.
    let domain_256 = format!("a@{}.com", "a".repeat(252));
    assert_invalid(&[
        (&label_64, Error::SubDomainTooLong),
        (&local_65, Error::LocalPartTooLong),
        (&domain_256, Error::DomainTooLong),
    ]);
}

// ------------------------------------------------------------------------------------------------
// Cases where `validator` rejects the address but this crate accepts it
// ------------------------------------------------------------------------------------------------

#[test]
fn differs_from_validator_quoted_local_part() {
    // `validator` uses the WHATWG HTML local-part rule, which has no quoted strings. RFC 5322
    // allows a quoted-string local part, which may contain '@' and quoted-pairs.
    assert_valid(&[
        "\"test@test\"@example.com",
        r#""\\\011"@here.com"#,
        r#""\\\012"@here.com"#,
    ]);
}

#[test]
fn differs_from_validator_domain_literal_ip() {
    // `validator` checks that a domain literal holds a valid IP address. This crate only
    // checks that the literal contains `dtext` characters.
    assert_valid(&[
        "email@[127.0.0.256]",
        "email@[2001:db8::12345]",
        "email@[2001:db8:0:0:0:0:1]",
        "email@[::ffff:127.0.0.256]",
    ]);
}

#[test]
fn differs_from_validator_underscore_in_domain() {
    // `validator` restricts domain labels to letters, digits and '-'. This crate allows any
    // `atext` character inside a label.
    assert_valid(&["John.Doe@exam_ple.com"]);
}
